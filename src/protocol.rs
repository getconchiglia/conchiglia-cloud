//! What devices and server have to agree on.
//!
//! The other half is `conchiglia_core::cloud`, in the repository of Conchiglia. It is not a
//! dependency, so that this project can be built alone. A change here has to be made
//! there too: the tests of both check the same signatures.

use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// DS saves are at most 8 MB.
pub const MAX_SAVE: usize = 16 * 1024 * 1024;
/// A save that cannot be compressed, and what is said about it.
pub const MAX_BODY: usize = MAX_SAVE + 64 * 1024;

pub const USER_HEADER: &str = "x-conchiglia-user";
/// Different for every request, and signed with the response.
pub const NONCE_HEADER: &str = "x-conchiglia-nonce";
pub const SIGNATURE_HEADER: &str = "x-conchiglia-signature";

/// The versions that this server understands. They are at [`VERSIONS_PATH`].
#[derive(Serialize)]
pub struct Versions {
    pub server: &'static str,
    pub oldest: u32,
    pub newest: u32,
}

pub const VERSIONS: Versions = Versions {
    server: "conchiglia-cloud",
    oldest: 1,
    newest: 3,
};

/// The same in every version, so that those that do not understand each other find out.
pub const VERSIONS_PATH: &str = "/protocol";
/// The paths are in `PROTOCOL.md`.
pub const CHANGES_PATH: &str = "/v2/changes";
pub const SAVES_PATH: &str = "/v2/saves";
pub const NAMES_PATH: &str = "/v2/names";
pub const CHEATS_PATH: &str = "/v3/cheats";
/// `GET` lists the saves. `/KEY/REVISION` after it is one of them, or in a `PUT` the
/// revision that the new one is based on.
pub const OLD_PATH: &str = "/v1/saves";

/// What has changed since the mark in the request.
#[derive(Serialize)]
pub struct News<S> {
    pub now: u64,
    pub mark: String,
    pub all: bool,
    pub saves: Vec<S>,
}

#[derive(Serialize)]
pub struct OldListing<S> {
    pub now: u64,
    pub saves: Vec<S>,
}

/// The last revision of a save, for devices.
#[derive(Serialize)]
pub struct Brief {
    pub key: String,
    pub revision: u64,
    pub modified: u64,
    pub hash: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
}

/// Comes before the data in an upload, on a line of its own.
#[derive(Deserialize)]
pub struct Upload {
    pub modified: u64,
    pub hash: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub name: Option<String>,
    /// The data is a patch for this revision, or the whole save if it is 0.
    #[serde(default)]
    pub from: u64,
}

/// Comes before the data in a download, on a line of its own.
#[derive(Serialize)]
pub struct Download {
    pub from: u64,
}

/// Keys are part of a path.
pub fn is_valid_key(key: &str) -> bool {
    let Some((console, game)) = key.split_once(':') else {
        return false;
    };
    let allowed = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    let is_console = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    (1..=8).contains(&console.len())
        && console.chars().all(is_console)
        && (1..=64).contains(&game.len())
        && game.chars().all(allowed)
        && !game.starts_with('.')
}

/// The erased memory at the end of a save does not count.
pub fn hash(save: &[u8]) -> String {
    let len = save.iter().rposition(|b| *b != 0xFF).map_or(0, |at| at + 1);
    to_hex(&Sha256::digest(&save[..len]))
}

/// Whether nothing was ever saved in it.
pub fn is_blank(save: &[u8]) -> bool {
    save.iter().all(|b| matches!(b, 0 | 0xFF))
}

/// Made once and read by every device, so it is worth some effort.
pub fn compress(data: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(data, 8)
}

pub fn decompress(data: &[u8]) -> Option<Vec<u8>> {
    miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(data, MAX_SAVE).ok()
}

/// What a device needs to connect, to be scanned or pasted.
pub fn connection_code(server: &str, user: &str, token: &str) -> String {
    format!("conchiglia:{server}#{user}:{token}")
}

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    let digit = |c: u8| char::from(c).to_digit(16);
    if !text.len().is_multiple_of(2) {
        return None;
    }
    text.as_bytes()
        .chunks(2)
        .map(|pair| Some((digit(pair[0])? * 16 + digit(pair[1])?) as u8))
        .collect()
}

/// The token of a device, as a key.
pub struct Secret(Hmac<Sha256>);

impl Secret {
    /// Ignores capitals, spaces and hyphens, which only help reading the token.
    pub fn new(token: &str) -> Self {
        let token: String = token
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        Self(Hmac::new_from_slice(token.as_bytes()).expect("any length will do"))
    }

    fn message(&self, head: &str, body: &[u8]) -> Hmac<Sha256> {
        let mut mac = self.0.clone();
        mac.update(head.as_bytes());
        mac.update(&Sha256::digest(body));
        mac
    }

    pub fn is_request(
        &self,
        signature: &str,
        method: &str,
        path: &str,
        nonce: &str,
        body: &[u8],
    ) -> bool {
        let message = self.message(&format!("request\n{method}\n{path}\n{nonce}\n"), body);
        from_hex(signature).is_some_and(|s| message.verify_slice(&s).is_ok())
    }

    pub fn sign_response(&self, nonce: &str, status: u16, body: &[u8]) -> String {
        let message = self.message(&format!("response\n{nonce}\n{status}\n"), body);
        to_hex(&message.finalize().into_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Conchiglia has the same test.
    #[test]
    fn signs_like_conchiglia() {
        let secret = Secret::new("abcd-efgh");
        let request = "e0b61df9b6e814bdd8bee55d322bb7920e3c689d7ab6af799f0ea147bf3fea40";
        let is = |path, body| secret.is_request(request, "PUT", path, "n", body);
        assert!(is("/v1/saves/nds:A/0", b"body"));
        assert!(!is("/v1/saves/nds:A/1", b"body") && !is("/v1/saves/nds:A/0", b"bodi"));
        assert_eq!(
            secret.sign_response("n", 200, b"body"),
            "4246568e82f3da53540d2f3c24797f48c3568011f6e6f7a26d2f93091fbb0398"
        );
        assert_eq!(
            hash(b"save\xFF\xFF"),
            "157dca92e4250458339d4b835250d44c238f3355e1b7986195188ee434e9baff"
        );
        // As read by `Account::from_code`.
        assert_eq!(
            connection_code("http://192.168.1.5:8766", "ada", "ab-cd"),
            "conchiglia:http://192.168.1.5:8766#ada:ab-cd"
        );
    }

    #[test]
    fn keys_cannot_leave_their_place() {
        assert!(is_valid_key("nds:AMCE-1A2B.3"));
        let long = format!("nds:{}", "a".repeat(65));
        for key in [
            "",
            "AMCE-1A2B",
            ":a",
            "nds:",
            "NDS:a",
            "nds:..",
            "nds:a/b",
            "nds:a b",
            "nds:è",
            "nds:a:b",
            &long,
        ] {
            assert!(!is_valid_key(key), "{key}");
        }
    }
}

//! The cheats of DS games, out of a database in the format most flash cards use,
//! `usrcheat.dat`: the one that the user has sent, or else one that is online.
//!
//! The database begins with an index of the games, each with the position of its section.
//! Devices only get the section of their game. Of the database online, only the index and
//! the sections that someone has asked for are downloaded, and then kept.

use std::fs::{self, File};
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use anyhow::{Context as _, Result, ensure};
use miniz_oxide::inflate::{TINFLStatus, decompress_to_vec_zlib_with_limit};
use serde::Serialize;
use sha2::{Digest, Sha256};
use ureq::Agent;

use crate::online;
use crate::protocol::to_hex;
use crate::sync::clean;

/// Always the same file, since the address has the version in it.
pub const SITE: &str = "https://raw.githubusercontent.com/szTheory/NDS-Cheat-Databases/\
                        0173af14d33e2c045e7c5e30c71d369624a33020/Cheat%20Databases/usrcheat.dat";
/// A console waits for 15 seconds, and it may take two requests.
const TIMEOUT: Duration = Duration::from_secs(6);
/// The one online has 43 MB.
pub const MAX_DATABASE: usize = 64 * 1024 * 1024;
/// The most for a game is 248 KB there.
const MAX_GAME: u64 = 1024 * 1024;
/// What the index has to fit in: enough for 16,000 games, four times as many as there.
const HEAD: Range<u64> = 0..256 * 1024;

const MAGIC: &[u8] = b"R4 CheatCode";
const NAME: Range<usize> = 0x10..0x4C;
const INDEX: usize = 0x100;
/// Code of the game, checksum of its header, position of its section.
const INDEX_ENTRY: usize = 16;

/// Code and checksum, as in the index.
type Key = [u8; 8];

pub enum Found {
    /// The section of the game.
    Cheats(Vec<u8>),
    /// The database has none for that game.
    None,
    NoDatabase,
}

/// Why a database is refused.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    TooLarge,
    NotOne,
}

/// The database of a user.
#[derive(Serialize)]
pub struct About {
    /// Sent by the user, and not the one for everybody.
    pub own: bool,
    /// Empty if it is not known yet, as the number of games.
    pub name: String,
    pub games: usize,
}

pub struct Cheats {
    data: PathBuf,
    site: Option<String>,
    /// What was downloaded from the site.
    folder: PathBuf,
    agent: Agent,
    downloading: Mutex<()>,
}

impl Cheats {
    /// Without a `site`, only those who have sent a database have cheats.
    pub fn new(data: &Path, site: Option<String>) -> Self {
        let version = to_hex(&Sha256::digest(site.as_deref().unwrap_or_default())[..4]);
        Self {
            data: data.to_owned(),
            site,
            // The other folders are the users, whose names have no dots.
            folder: data.join(".cheats").join(version),
            agent: online::agent(TIMEOUT),
            downloading: Mutex::default(),
        }
    }

    fn own(&self, user: &str) -> PathBuf {
        self.data.join(user).join("usrcheat.dat")
    }

    /// The cheats of a game, by its code and checksum: `ABCE-1A2B3C4D`.
    pub fn find(&self, user: &str, game: &str) -> Result<Found> {
        let Some(key) = key(game) else {
            return Ok(Found::None);
        };
        if let Some(mut file) = open(&self.own(user))? {
            let found = place(&read(&mut file, HEAD)?, key);
            return Ok(match found {
                Some(place) => Found::Cheats(read(&mut file, place)?),
                None => Found::None,
            });
        }
        let Some(site) = &self.site else {
            return Ok(Found::NoDatabase);
        };
        // The key is valid, so it can be the name of a file.
        let kept = self.folder.join(game);
        if let Some(section) = online::read(&kept)? {
            return Ok(Found::Cheats(section));
        }
        // Also keeps two from writing the same file.
        let downloading = self.downloading.lock();
        let _downloading = downloading.unwrap_or_else(PoisonError::into_inner);
        let Some(head) = self.index(site)? else {
            return Ok(Found::NoDatabase);
        };
        let Some(place) = place(&head, key) else {
            return Ok(Found::None);
        };
        let Some(section) = self.download(site, place) else {
            return Ok(Found::NoDatabase);
        };
        online::keep(&kept, &section)?;
        Ok(Found::Cheats(section))
    }

    /// The beginning of the database online. `None` if it cannot be downloaded.
    fn index(&self, site: &str) -> Result<Option<Vec<u8>>> {
        let file = self.folder.join("index");
        if let Some(head) = online::read(&file)? {
            return Ok(Some(head));
        }
        let head = self.download(site, HEAD);
        let Some(head) = head.filter(|head| !games(head).is_empty()) else {
            return Ok(None);
        };
        fs::create_dir_all(&self.folder)?;
        online::keep(&file, &head)?;
        Ok(Some(head))
    }

    /// A part of the database online, up to its end.
    fn download(&self, site: &str, part: Range<u64>) -> Option<Vec<u8>> {
        let download = || {
            let bytes = format!("bytes={}-{}", part.start, part.end - 1);
            let mut response = self.agent.get(site).header("range", bytes).call()?;
            // Otherwise it is the whole file.
            ensure!(response.status() == 206, "the site does not send parts");
            let body = response.body_mut().with_config();
            Ok(body.limit(part.end - part.start + 1).read_to_vec()?)
        };
        let part = download().context("cannot download the cheats");
        part.inspect_err(|error| eprintln!("{error:#}")).ok()
    }

    /// `None` if the user has no database at all.
    pub fn about(&self, user: &str) -> Result<Option<About>> {
        let about = |own, head: &[u8]| About {
            own,
            name: name(head),
            games: games(head).len(),
        };
        if let Some(mut file) = open(&self.own(user))? {
            return Ok(Some(about(true, &read(&mut file, HEAD)?)));
        }
        if self.site.is_none() {
            return Ok(None);
        }
        let head = online::read(&self.folder.join("index"))?;
        Ok(Some(about(false, &head.unwrap_or_default())))
    }

    /// Takes the database of a user, compressed with zlib, instead of the one there was.
    /// Not for two at once.
    pub fn put(&self, user: &str, compressed: &[u8]) -> Result<Result<(), Refusal>> {
        let database = match decompress_to_vec_zlib_with_limit(compressed, MAX_DATABASE) {
            Ok(database) => database,
            Err(error) if error.status == TINFLStatus::HasMoreOutput => {
                return Ok(Err(Refusal::TooLarge));
            }
            Err(_) => return Ok(Err(Refusal::NotOne)),
        };
        if games(&database[..database.len().min(HEAD.end as usize)]).is_empty() {
            return Ok(Err(Refusal::NotOne));
        }
        online::keep(&self.own(user), &database)?;
        Ok(Ok(()))
    }

    /// Goes back to the database for everybody.
    pub fn remove(&self, user: &str) -> Result<()> {
        match fs::remove_file(self.own(user)) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }
}

fn open(file: &Path) -> Result<Option<File>> {
    match File::open(file) {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| file.display().to_string()),
    }
}

fn read(file: &mut File, part: Range<u64>) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.seek(SeekFrom::Start(part.start))?;
    file.take(part.end - part.start).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn key(game: &str) -> Option<Key> {
    let (code, checksum) = game.split_once('-')?;
    let is_code = |c: u8| c.is_ascii_uppercase() || c.is_ascii_digit();
    let is_hex = |c: u8| c.is_ascii_digit() || (b'A'..=b'F').contains(&c);
    if code.len() != 4 || checksum.len() != 8 {
        return None;
    }
    if !code.bytes().all(is_code) || !checksum.bytes().all(is_hex) {
        return None;
    }
    let mut key = [0; 8];
    key[..4].copy_from_slice(code.as_bytes());
    let checksum = u32::from_str_radix(checksum, 16).ok()?;
    key[4..].copy_from_slice(&checksum.to_le_bytes());
    Some(key)
}

/// The games in the index and where their sections begin. Empty if it is not a database.
fn games(head: &[u8]) -> Vec<(Key, u64)> {
    let index = head.get(INDEX..).filter(|_| head.starts_with(MAGIC));
    let entries = index.unwrap_or_default().as_chunks::<INDEX_ENTRY>().0;
    let games = entries.iter().map(|entry| {
        let [a, b, c, d, e, f, g, h, position @ ..] = *entry;
        ([a, b, c, d, e, f, g, h], u64::from_le_bytes(position))
    });
    games.take_while(|(_, start)| *start != 0).collect()
}

/// Where the section of a game is. It ends where another one begins.
fn place(head: &[u8], key: Key) -> Option<Range<u64>> {
    let games = games(head);
    let (_, start) = *games.iter().find(|(found, _)| *found == key)?;
    // Seeking takes a signed number.
    let most = start
        .checked_add(MAX_GAME)
        .filter(|end| i64::try_from(*end).is_ok())?;
    let later = games.iter().map(|(_, start)| *start).filter(|s| *s > start);
    Some(start..later.min().map_or(most, |end| end.min(most)))
}

/// What the author calls the database.
fn name(head: &[u8]) -> String {
    let name = head.get(NAME).unwrap_or_default();
    let name = name.split(|b| *b == 0).next().unwrap_or_default();
    clean(&String::from_utf8_lossy(name), NAME.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_place_of_a_game() {
        let mut head = MAGIC.to_vec();
        head.resize(INDEX, 0);
        // The sections do not have to be in the same order as the index.
        let far = 2 * MAX_GAME;
        for (code, start) in [
            ("ABCE", 500),
            ("ABCD", 300),
            ("ABCF", far),
            ("ABCJ", u64::MAX),
        ] {
            head.extend(code.as_bytes());
            head.extend(0x1A2B_3C4D_u32.to_le_bytes());
            head.extend(u64::to_le_bytes(start));
        }
        head.extend([0; INDEX_ENTRY]);
        let find = |game| place(&head, key(game).unwrap());
        assert_eq!(find("ABCD-1A2B3C4D"), Some(300..500));
        assert_eq!(find("ABCE-1A2B3C4D"), Some(500..500 + MAX_GAME));
        assert_eq!(find("ABCF-1A2B3C4D"), Some(far..far + MAX_GAME));
        assert_eq!(find("ABCJ-1A2B3C4D"), None);
        assert_eq!(find("ABCD-1A2B3C4E"), None);
        head[0] = b'r';
        assert!(games(&head).is_empty() && games(b"R4 CheatCode").is_empty());
    }

    #[test]
    fn keys_cannot_leave_their_place() {
        assert_eq!(key("ABC1-0A00000F"), Some(*b"ABC1\x0F\0\0\x0A"));
        for game in [
            "",
            "ABCD",
            "ABCD-",
            "ABCD-1A2B",
            "abcd-1A2B3C4D",
            "ABCD-1a2b3c4d",
            "../D-1A2B3C4D",
            "ABCD-+A2B3C4D",
            "ABCD-1A2B3C4D5",
        ] {
            assert_eq!(key(game), None, "{game}");
        }
    }
}

//! Answers the devices. No network in here: see [`crate::web`].

use anyhow::Result;
use serde::Serialize;

use crate::accounts::{Accounts, Device};
use crate::cheats::{Cheats, Found};
use crate::now;
use crate::patch::{apply, diff};
use crate::protocol::{
    Brief, CHANGES_PATH, CHEATS_PATH, Download, NAMES_PATH, News, OLD_PATH, OldListing, SAVES_PATH,
    Secret, Upload, compress, decompress, hash, is_blank, is_valid_key,
};
use crate::store::{Limits, Marks, Put, Save, Store, Stores};

const MAX_TITLE: usize = 120;
/// In characters.
pub const MAX_NAME: usize = 40;

pub struct Call<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub user: &'a str,
    pub nonce: &'a str,
    pub signature: &'a str,
    pub body: &'a [u8],
}

pub struct Reply {
    pub status: u16,
    /// `None` for those who have not proved who they are.
    pub signature: Option<String>,
    pub body: Vec<u8>,
}

/// Where everything is kept.
pub struct Kept<'a> {
    pub accounts: &'a Accounts,
    pub stores: &'a Stores,
    pub cheats: &'a Cheats,
}

pub fn respond(kept: &Kept, limits: Limits, call: &Call) -> Reply {
    let accounts = kept.accounts;
    let unsigned = |status| Reply {
        status,
        signature: None,
        body: Vec::new(),
    };
    let account = match accounts.get(call.user) {
        Ok(Some(account)) => account,
        Ok(None) => return unsigned(401),
        Err(error) => {
            eprintln!("{}: {error:#}", call.user);
            return unsigned(500);
        }
    };
    let Call {
        method,
        path,
        nonce,
        body,
        ..
    } = *call;
    // Which device it is only shows from the signature.
    let known = account.devices.iter().find_map(|device| {
        let secret = Secret::new(&device.token);
        secret
            .is_request(call.signature, method, path, nonce, body)
            .then_some((device, secret))
    });
    let Some((device, secret)) = known else {
        return unsigned(401);
    };
    if let Err(error) = accounts.saw(call.user, device) {
        eprintln!("{}: {error:#}", call.user);
    }
    let answer = answer(kept, limits, call, device);
    let (status, body) = answer.unwrap_or_else(|error| {
        eprintln!("{} {method} {path}: {error:#}", call.user);
        (500, Vec::new())
    });
    Reply {
        status,
        signature: Some(secret.sign_response(nonce, status, &body)),
        body,
    }
}

fn answer(kept: &Kept, limits: Limits, call: &Call, device: &Device) -> Result<(u16, Vec<u8>)> {
    if let Some(game) = call.path.strip_prefix(CHEATS_PATH) {
        let game = game.trim_start_matches('/');
        return Ok(match kept.cheats.find(call.user, game)? {
            Found::Cheats(section) => (200, compress(&section)),
            Found::None => (404, Vec::new()),
            Found::NoDatabase => (503, Vec::new()),
        });
    }
    let store = &*kept.stores.of(call.user)?;
    if let Some(place) = call.path.strip_prefix(OLD_PATH) {
        return answer_old(store, limits, call, device, place);
    }
    if let Some(name) = call.path.strip_prefix(CHANGES_PATH) {
        let news = store.changes(name.trim_start_matches('/'))?;
        let news = News {
            now: now(),
            mark: news.mark,
            all: news.all,
            saves: news.saves.into_iter().map(brief).collect(),
        };
        return Ok((200, compress(&serde_json::to_vec(&news)?)));
    }
    if let Some(key) = call.path.strip_prefix(NAMES_PATH) {
        let key = key.trim_start_matches('/');
        let Ok(name) = std::str::from_utf8(call.body) else {
            return Ok((400, Vec::new()));
        };
        return Ok(match store.rename(key, &clean(name, MAX_NAME))? {
            Some(marks) => (200, serde_json::to_vec(&marks)?),
            None => (404, Vec::new()),
        });
    }
    let place = call.path.strip_prefix(SAVES_PATH);
    let Some((key, revision, from)) = place.and_then(read_place) else {
        return Ok((404, Vec::new()));
    };
    let put = match call.method {
        "GET" => return download(store, key, revision, from),
        "PUT" => match read_upload(call.body, |r| whole(store, key, r))? {
            Read::Good(upload, save) => {
                let about = describe(key, &upload, &save, device);
                store.put(revision, about, &compress(&save), limits)?
            }
            Read::Bad => return Ok((400, Vec::new())),
            Read::NoBase => return Ok((410, Vec::new())),
        },
        "DELETE" => {
            let about = Save {
                key: key.to_owned(),
                modified: now(),
                device: device.name.clone(),
                ..Default::default()
            };
            store.erase(revision, about, limits)?
        }
        _ => return Ok((405, Vec::new())),
    };
    Ok(match put {
        Put::Done(save, marks) => {
            let done = Done {
                revision: save.revision,
                modified: save.modified,
                marks,
            };
            (200, serde_json::to_vec(&done)?)
        }
        Put::Outdated(None) if call.method == "DELETE" => (404, Vec::new()),
        Put::Outdated(last) => (409, serde_json::to_vec(&last.map(brief))?),
        Put::Full => (507, Vec::new()),
    })
}

/// What became of an upload or a deletion.
#[derive(Serialize)]
struct Done {
    revision: u64,
    modified: u64,
    #[serde(flatten)]
    marks: Marks,
}

/// Version 1, for devices that were not updated yet.
fn answer_old(
    store: &Store,
    limits: Limits,
    call: &Call,
    device: &Device,
    place: &str,
) -> Result<(u16, Vec<u8>)> {
    if (call.method, place) == ("GET", "") {
        let mut saves = store.list()?;
        saves.retain(|s| !s.is_deletion());
        let listing = OldListing { now: now(), saves };
        return Ok((200, serde_json::to_vec(&listing)?));
    }
    let Some((key, revision, 0)) = read_place(place) else {
        return Ok((404, Vec::new()));
    };
    match call.method {
        "GET" => Ok(match store.get(key, revision)? {
            Some(data) => (200, data),
            None => (404, Vec::new()),
        }),
        "PUT" => {
            let Read::Good(upload, save) = read_upload(call.body, |_| Ok(None))? else {
                return Ok((400, Vec::new()));
            };
            let about = describe(key, &upload, &save, device);
            Ok(
                match store.put(revision, about, &compress(&save), limits)? {
                    Put::Done(save, _) => (200, serde_json::to_vec(&save)?),
                    Put::Outdated(last) => {
                        let last = last.filter(|s| !s.is_deletion());
                        (409, serde_json::to_vec(&last)?)
                    }
                    Put::Full => (507, Vec::new()),
                },
            )
        }
        _ => Ok((405, Vec::new())),
    }
}

/// Reads `/KEY/REVISION/FROM`, where the last part may be missing.
fn read_place(place: &str) -> Option<(&str, u64, u64)> {
    let mut parts = place.strip_prefix('/')?.split('/');
    let key = parts.next().filter(|k| is_valid_key(k))?;
    let revision = parts.next()?.parse().ok()?;
    let from = parts.next().map_or(Ok(0), str::parse).ok()?;
    parts.next().is_none().then_some((key, revision, from))
}

fn whole(store: &Store, key: &str, revision: u64) -> Result<Option<Vec<u8>>> {
    Ok(store.get(key, revision)?.and_then(|d| decompress(&d)))
}

/// A revision as a patch for another, if that is here and makes it shorter.
fn download(store: &Store, key: &str, revision: u64, from: u64) -> Result<(u16, Vec<u8>)> {
    let Some(data) = store.get(key, revision)? else {
        return Ok((404, Vec::new()));
    };
    let old = if from > 0 {
        whole(store, key, from)?
    } else {
        None
    };
    let patch = old.zip(decompress(&data));
    let patch = patch.map(|(old, new)| compress(&diff(&old, &new)));
    let (from, data) = match patch.filter(|p| p.len() < data.len()) {
        Some(patch) => (from, patch),
        None => (0, data),
    };
    let mut body = serde_json::to_vec(&Download { from })?;
    body.push(b'\n');
    body.extend(data);
    Ok((200, body))
}

enum Read {
    /// What is said about a save, and the save.
    Good(Upload, Vec<u8>),
    /// It is empty, or not the one it should be.
    Bad,
    /// The revision that it is a patch for is not here.
    NoBase,
}

/// `old` gets the revision that a patch is for.
fn read_upload(body: &[u8], old: impl Fn(u64) -> Result<Option<Vec<u8>>>) -> Result<Read> {
    let read = || {
        let end = body.iter().position(|b| *b == b'\n')?;
        let upload: Upload = serde_json::from_slice(&body[..end]).ok()?;
        Some((upload, decompress(&body[end + 1..])?))
    };
    let Some((upload, mut save)) = read() else {
        return Ok(Read::Bad);
    };
    if upload.from > 0 {
        let Some(old) = old(upload.from)? else {
            return Ok(Read::NoBase);
        };
        let Some(patched) = apply(&old, &save) else {
            return Ok(Read::Bad);
        };
        save = patched;
    }
    let good = !is_blank(&save) && hash(&save) == upload.hash;
    Ok(if good {
        Read::Good(upload, save)
    } else {
        Read::Bad
    })
}

fn describe(key: &str, upload: &Upload, save: &[u8], device: &Device) -> Save {
    Save {
        key: key.to_owned(),
        revision: 0,
        // Nobody can be ahead of everyone else until some future day.
        modified: upload.modified.min(now()),
        hash: upload.hash.clone(),
        title: upload.title.chars().take(MAX_TITLE).collect(),
        device: device.name.clone(),
        size: save.len() as u64,
        name: clean(upload.name.as_deref().unwrap_or_default(), MAX_NAME),
    }
}

fn brief(save: Save) -> Brief {
    Brief {
        key: save.key,
        revision: save.revision,
        modified: save.modified,
        hash: save.hash,
        name: save.name,
    }
}

/// A text on a single line, not too long.
pub fn clean(text: &str, max: usize) -> String {
    let text = text.trim().chars().filter(|c| !c.is_control());
    text.take(max).collect()
}

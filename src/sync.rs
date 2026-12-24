//! Answers the devices. No network in here: see [`crate::web`].

use anyhow::Result;

use crate::accounts::{Accounts, Device};
use crate::now;
use crate::protocol::{
    LIST_PATH, Listing, Secret, Upload, decompress, hash, is_blank, is_valid_key,
};
use crate::store::{Limits, Put, Save, Stores};

const MAX_TITLE: usize = 120;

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

pub fn respond(accounts: &Accounts, stores: &Stores, limits: Limits, call: &Call) -> Reply {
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
    let answer = answer(stores, limits, call, device);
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

fn answer(stores: &Stores, limits: Limits, call: &Call, device: &Device) -> Result<(u16, Vec<u8>)> {
    let store = stores.of(call.user)?;
    let now = now();
    if (call.method, call.path) == ("GET", LIST_PATH) {
        let saves = store.list()?;
        return Ok((200, serde_json::to_vec(&Listing { now, saves })?));
    }
    let place = call.path.strip_prefix(LIST_PATH);
    let place = place.and_then(|p| p.strip_prefix('/')?.split_once('/'));
    let place = place.and_then(|(key, revision)| Some((key, revision.parse().ok()?)));
    let Some((key, revision)) = place.filter(|(key, _)| is_valid_key(key)) else {
        return Ok((404, Vec::new()));
    };
    match call.method {
        "GET" => Ok(match store.get(key, revision)? {
            Some(data) => (200, data),
            None => (404, Vec::new()),
        }),
        "PUT" => {
            let Some((upload, data, size)) = read_upload(call.body) else {
                return Ok((400, Vec::new()));
            };
            let save = Save {
                key: key.to_owned(),
                revision: 0,
                // Nobody can be ahead of everyone else until some future day.
                modified: upload.modified.min(now),
                hash: upload.hash,
                title: upload.title.chars().take(MAX_TITLE).collect(),
                device: device.name.clone(),
                size,
            };
            Ok(match store.put(revision, save, data, limits)? {
                Put::Done(save) => (200, serde_json::to_vec(&save)?),
                Put::Outdated(last) => (409, serde_json::to_vec(&last)?),
                Put::Full => (507, Vec::new()),
            })
        }
        _ => Ok((405, Vec::new())),
    }
}

/// What is said about it, the save as it was sent, and its size. `None` unless it is a
/// whole save that is not empty.
fn read_upload(body: &[u8]) -> Option<(Upload, &[u8], u64)> {
    let end = body.iter().position(|b| *b == b'\n')?;
    let upload: Upload = serde_json::from_slice(&body[..end]).ok()?;
    let data = &body[end + 1..];
    let save = decompress(data)?;
    let good = !is_blank(&save) && hash(&save) == upload.hash;
    good.then_some((upload, data, save.len() as u64))
}

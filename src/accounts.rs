//! Users, with their password, their devices and where they are signed in.
//!
//! Each user has a folder with `account.json` and the saves. The file is read at every
//! request, so the commands work while the server is running.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use anyhow::{Context as _, Result, anyhow, ensure};
use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::now;
use crate::protocol::to_hex;

/// Easy to tell apart when typed on a console. There are 32, so that each byte
/// picks one evenly.
const LETTERS: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";
pub const MAX_DEVICES: usize = 10;
const MAX_SESSIONS: usize = 10;
pub const SESSION_SECONDS: u64 = 30 * 24 * 3600;
pub const MIN_PASSWORD: usize = 8;
const MAX_PASSWORD: usize = 200;
/// How precisely the last use of a device is remembered, to write less.
const SEEN_SECONDS: u64 = 300;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Account {
    /// Hashed.
    password: String,
    pub created: u64,
    pub devices: Vec<Device>,
    sessions: Vec<Session>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    /// Readable, since checking a signature takes it.
    pub token: String,
    pub created: u64,
    pub seen: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Session {
    /// Of what the browser has.
    hash: String,
    expires: u64,
}

pub struct Accounts {
    data: PathBuf,
    /// Held while a file is changed.
    changing: Mutex<()>,
}

pub fn is_valid_name(name: &str) -> bool {
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_".contains(c);
    (1..=32).contains(&name.len()) && name.chars().all(allowed)
}

pub fn is_valid_password(password: &str) -> bool {
    password.chars().count() >= MIN_PASSWORD && password.len() <= MAX_PASSWORD
}

/// Random letters in groups of four.
pub fn random_code(groups: usize) -> Result<String> {
    let mut random = vec![0; groups * 4];
    getrandom::fill(&mut random).map_err(|e| anyhow!("no random numbers: {e}"))?;
    let letter = |b: &u8| char::from(LETTERS[usize::from(b % 32)]);
    let groups: Vec<String> = random
        .chunks(4)
        .map(|group| group.iter().map(letter).collect())
        .collect();
    Ok(groups.join("-"))
}

fn hash_password(password: &str) -> Result<String> {
    let hash = Argon2::default().hash_password(password.as_bytes());
    Ok(hash.map_err(|e| anyhow!("password: {e}"))?.to_string())
}

fn hash_session(session: &str) -> String {
    to_hex(&Sha256::digest(session.as_bytes()))
}

impl Accounts {
    pub fn new(data: PathBuf) -> Self {
        Self {
            data,
            changing: Mutex::default(),
        }
    }

    fn file(&self, user: &str) -> PathBuf {
        self.data.join(user).join("account.json")
    }

    /// `None` if there is no such user.
    pub fn get(&self, user: &str) -> Result<Option<Account>> {
        if !is_valid_name(user) {
            return Ok(None);
        }
        let file = self.file(user);
        match fs::read(&file) {
            Ok(text) => {
                let account = serde_json::from_slice(&text);
                account
                    .map(Some)
                    .with_context(|| file.display().to_string())
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error).with_context(|| file.display().to_string()),
        }
    }

    pub fn list(&self) -> Result<Vec<String>> {
        let mut users = Vec::new();
        for entry in fs::read_dir(&self.data).with_context(|| self.data.display().to_string())? {
            let name = entry?.file_name().to_string_lossy().into_owned();
            if self.file(&name).exists() {
                users.push(name);
            }
        }
        users.sort();
        Ok(users)
    }

    /// Returns false if the name is taken. A folder without an account may hold the
    /// saves of someone else: only `adopt` takes it over.
    pub fn add(&self, user: &str, password: &str, adopt: bool) -> Result<bool> {
        ensure!(is_valid_name(user), "the name is not valid");
        // Slow, so before anyone has to wait.
        let account = Account {
            password: hash_password(password)?,
            created: now(),
            devices: Vec::new(),
            sessions: Vec::new(),
        };
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let folder = self.data.join(user);
        if self.file(user).exists() || (folder.exists() && !adopt) {
            return Ok(false);
        }
        fs::create_dir_all(&folder)?;
        restrict(&folder, 0o700)?;
        self.write(user, &account)?;
        Ok(true)
    }

    /// Deletes a user with everything in the folder.
    pub fn remove(&self, user: &str) -> Result<()> {
        ensure!(self.get(user)?.is_some(), "there is no user {user}");
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        // First, so that nobody gets in if the rest fails.
        fs::remove_file(self.file(user))?;
        fs::remove_dir_all(self.data.join(user))?;
        Ok(())
    }

    pub fn is_password(&self, user: &str, password: &str) -> Result<bool> {
        let Some(account) = self.get(user)? else {
            // As slow as for a real user, which would tell the names otherwise.
            hash_password(password)?;
            return Ok(false);
        };
        let hash = PasswordHash::new(&account.password).map_err(|e| anyhow!("password: {e}"))?;
        let password = password.as_bytes();
        Ok(Argon2::default().verify_password(password, &hash).is_ok())
    }

    /// Changes the password, and signs out every browser.
    pub fn set_password(&self, user: &str, password: &str) -> Result<()> {
        let hash = hash_password(password)?;
        self.change(user, |account| {
            account.password = hash;
            account.sessions.clear();
        })
    }

    /// Signs in, and returns what the browser has to show from then on.
    pub fn open_session(&self, user: &str) -> Result<String> {
        let session = random_code(8)?;
        self.change(user, |account| {
            account.sessions.retain(|s| s.expires > now());
            let excess = (account.sessions.len() + 1).saturating_sub(MAX_SESSIONS);
            account.sessions.drain(..excess);
            account.sessions.push(Session {
                hash: hash_session(&session),
                expires: now() + SESSION_SECONDS,
            });
        })?;
        Ok(format!("{user}.{session}"))
    }

    /// The user a browser is signed in as.
    pub fn session(&self, shown: &str) -> Result<Option<(String, Account)>> {
        let Some((user, session)) = shown.split_once('.') else {
            return Ok(None);
        };
        let hash = hash_session(session);
        let is_open = |a: &Account| {
            let mut sessions = a.sessions.iter();
            sessions.any(|s| s.hash == hash && s.expires > now())
        };
        let account = self.get(user)?.filter(is_open);
        Ok(account.map(|a| (user.to_owned(), a)))
    }

    pub fn close_session(&self, shown: &str) -> Result<()> {
        let Some((user, session)) = shown.split_once('.') else {
            return Ok(());
        };
        let hash = hash_session(session);
        self.change(user, |a| a.sessions.retain(|s| s.hash != hash))
    }

    /// Adds a device with a new token. `None` if there are too many.
    pub fn add_device(&self, user: &str, name: &str) -> Result<Option<Device>> {
        let device = Device {
            id: random_code(2)?,
            name: name.to_owned(),
            token: random_code(5)?,
            created: now(),
            seen: None,
        };
        self.change(user, |account| {
            let free = account.devices.len() < MAX_DEVICES;
            free.then(|| {
                account.devices.push(device.clone());
                device
            })
        })
    }

    /// Its token stops working at once.
    pub fn remove_device(&self, user: &str, id: &str) -> Result<()> {
        self.change(user, |a| a.devices.retain(|d| d.id != id))
    }

    /// Remembers that a device has just been used.
    pub fn saw(&self, user: &str, device: &Device) -> Result<()> {
        let now = now();
        if device.seen.is_some_and(|s| s + SEEN_SECONDS > now) {
            return Ok(());
        }
        self.change(user, |account| {
            if let Some(found) = account.devices.iter_mut().find(|d| d.id == device.id) {
                found.seen = Some(now);
            }
        })
    }

    fn change<T>(&self, user: &str, edit: impl FnOnce(&mut Account) -> T) -> Result<T> {
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let account = self.get(user)?;
        let mut account = account.with_context(|| format!("there is no user {user}"))?;
        let result = edit(&mut account);
        self.write(user, &account)?;
        Ok(result)
    }

    /// All of it or nothing.
    fn write(&self, user: &str, account: &Account) -> Result<()> {
        let file = self.file(user);
        let new = file.with_extension("new");
        fs::write(&new, "")?;
        restrict(&new, 0o600)?;
        fs::write(&new, serde_json::to_vec_pretty(account)?)?;
        fs::rename(new, file)?;
        Ok(())
    }
}

/// Nobody else on this computer may read it.
#[cfg(unix)]
fn restrict(path: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn restrict(_path: &Path, _mode: u32) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_come_and_go() {
        let data = tempfile::tempdir().unwrap();
        let accounts = Accounts::new(data.path().to_owned());
        assert!(accounts.add("ada", "password", false).unwrap());
        assert!(!accounts.add("ada", "other", true).unwrap());
        for name in ["", "..", "a/b", "Ada", "../ada"] {
            assert!(accounts.add(name, "password", true).is_err(), "{name}");
            assert!(accounts.get(name).unwrap().is_none(), "{name}");
        }
        // Someone's saves without an account.
        fs::create_dir(data.path().join("bob")).unwrap();
        assert!(!accounts.add("bob", "password", false).unwrap());
        assert!(accounts.add("bob", "password", true).unwrap());
        assert_eq!(accounts.list().unwrap(), ["ada", "bob"]);
        accounts.remove("bob").unwrap();
        assert!(accounts.remove("bob").is_err());
        assert_eq!(accounts.list().unwrap(), ["ada"]);

        assert!(accounts.is_password("ada", "password").unwrap());
        assert!(!accounts.is_password("ada", "Password").unwrap());
        assert!(!accounts.is_password("eve", "password").unwrap());
        let stored = fs::read_to_string(data.path().join("ada/account.json")).unwrap();
        assert!(!stored.contains("\"password\": \"password\"") && stored.contains("$argon2id$"));
    }

    #[test]
    fn sessions_end() {
        let data = tempfile::tempdir().unwrap();
        let accounts = Accounts::new(data.path().to_owned());
        accounts.add("ada", "password", false).unwrap();
        let first = accounts.open_session("ada").unwrap();
        let second = accounts.open_session("ada").unwrap();
        let is_open = |s: &str| accounts.session(s).unwrap().is_some();
        assert!(is_open(&first) && is_open(&second));
        assert!(!is_open("ada.") && !is_open("ada") && !is_open("eve.x"));
        accounts.close_session(&first).unwrap();
        assert!(!is_open(&first) && is_open(&second));
        accounts.set_password("ada", "another one").unwrap();
        assert!(!is_open(&second));
        let sessions: Vec<_> = (0..12)
            .map(|_| accounts.open_session("ada").unwrap())
            .collect();
        assert!(!is_open(&sessions[1]) && is_open(&sessions[2]));
    }

    #[test]
    fn devices_have_tokens_of_their_own() {
        let data = tempfile::tempdir().unwrap();
        let accounts = Accounts::new(data.path().to_owned());
        accounts.add("ada", "password", false).unwrap();
        let mut all: Vec<_> = (0..MAX_DEVICES)
            .map(|_| accounts.add_device("ada", "3DS").unwrap().unwrap())
            .collect();
        assert!(accounts.add_device("ada", "3DS").unwrap().is_none());
        assert_eq!(all[0].token.len(), 24);
        accounts.saw("ada", &all[1]).unwrap();
        accounts.remove_device("ada", &all[0].id).unwrap();
        let left = accounts.get("ada").unwrap().unwrap().devices;
        assert_eq!(left.len(), MAX_DEVICES - 1);
        assert!(left[0].seen.is_some() && left[1].seen.is_none());
        all.sort_by(|a, b| a.token.cmp(&b.token));
        all.dedup_by(|a, b| a.token == b.token);
        assert_eq!(all.len(), MAX_DEVICES);
    }
}

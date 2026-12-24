//! The covers of the games, from an online database. Each is downloaded once and then
//! kept, so browsers only talk to this server.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use rustls::crypto::ring;
use ureq::Agent;
use ureq::tls::TlsConfig;

pub const SITE: &str = "https://art.gametdb.com";
const TIMEOUT: Duration = Duration::from_secs(10);
/// They are some twenty times smaller.
const MAX_BYTES: u64 = 1024 * 1024;
/// When to ask again for one that the site did not have.
const RETRY_MISSING: Duration = Duration::from_secs(7 * 24 * 3600);
/// When to ask anything again after the site did not answer.
const RETRY_SITE: Duration = Duration::from_secs(300);

pub struct Covers {
    folder: PathBuf,
    site: Option<String>,
    agent: Agent,
    /// When the site did not answer, if that was the last time.
    failed: Mutex<Option<Instant>>,
}

impl Covers {
    /// Without a `site` there are none.
    pub fn new(data: &Path, site: Option<String>) -> Self {
        let config = Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .tls_config(tls());
        Self {
            // The other folders are the users, whose names have no dots.
            folder: data.join(".covers"),
            site,
            agent: config.build().into(),
            failed: Mutex::default(),
        }
    }

    pub fn is_on(&self) -> bool {
        self.site.is_some()
    }

    /// What is already known about a cover: the picture, or that there is none.
    pub fn kept(&self, code: &str) -> Result<Option<Option<Vec<u8>>>> {
        match fs::read(self.file(code)) {
            Ok(picture) => return Ok(Some(Some(picture))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error).context("cannot read a cover"),
        }
        let noted = fs::metadata(self.note(code)).and_then(|m| m.modified());
        let is_recent = noted.is_ok_and(|t| t.elapsed().is_ok_and(|age| age < RETRY_MISSING));
        Ok(is_recent.then_some(None))
    }

    /// Downloads a cover, unless that has just been done. `None` if there is none, or if
    /// the site did not answer a moment ago.
    pub fn download(&self, code: &str) -> Result<Option<Vec<u8>>> {
        if let Some(kept) = self.kept(code)? {
            return Ok(kept);
        }
        let failed = || self.failed.lock().unwrap_or_else(PoisonError::into_inner);
        let is_resting = failed().is_some_and(|since| since.elapsed() < RETRY_SITE);
        let Some(site) = self.site.as_ref().filter(|_| !is_resting) else {
            return Ok(None);
        };
        let found = self.find(site, code);
        // Also keeps two from writing the same file.
        let mut failed = failed();
        *failed = found.is_err().then(Instant::now);
        let found = found.context("cannot download the covers")?;
        fs::create_dir_all(&self.folder)?;
        match &found {
            Some(picture) => {
                // Nobody must find half of it.
                let part = self.folder.join(format!("{code}.part"));
                fs::write(&part, picture)?;
                fs::rename(&part, self.file(code))?;
            }
            None => fs::write(self.note(code), "")?,
        }
        Ok(found)
    }

    fn find(&self, site: &str, code: &str) -> Result<Option<Vec<u8>>> {
        for region in regions(code) {
            let url = format!("{site}/ds/coverM/{region}/{code}.jpg");
            let mut response = match self.agent.get(&url).call() {
                Ok(response) => response,
                Err(ureq::Error::StatusCode(404)) => continue,
                Err(error) => return Err(error.into()),
            };
            let body = response.body_mut().with_config().limit(MAX_BYTES);
            let picture = body.read_to_vec()?;
            if picture.starts_with(&[0xFF, 0xD8, 0xFF]) {
                return Ok(Some(picture));
            }
        }
        Ok(None)
    }

    /// `code` never comes from outside as it is: see [`code`].
    fn file(&self, code: &str) -> PathBuf {
        self.folder.join(format!("{code}.jpg"))
    }

    /// Says that the site does not have it.
    fn note(&self, code: &str) -> PathBuf {
        self.folder.join(format!("{code}.missing"))
    }
}

#[expect(
    deprecated,
    reason = "it has no post-quantum algorithms, which pictures that anybody can see do not need"
)]
fn tls() -> TlsConfig {
    let provider = Arc::new(ring::default_provider());
    let config = TlsConfig::builder().unversioned_rustls_crypto_provider(provider);
    config.build()
}

/// The code of a game, by the key of one of its saves. Only the games that were sold have
/// one, which is all that the site needs to know.
pub fn code(key: &str) -> Option<&str> {
    let (code, _) = key.strip_prefix("nds:")?.split_once('-')?;
    let allowed = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit();
    (code.len() == 4 && code.chars().all(allowed)).then_some(code)
}

/// The site has a folder for each language. The likeliest ones for a game, by the last
/// letter of its code.
fn regions(code: &str) -> &'static [&'static str] {
    match code.as_bytes().last() {
        Some(b'E') => &["US", "EN"],
        Some(b'J') => &["JA"],
        Some(b'K') => &["KO"],
        Some(b'I') => &["IT", "EN"],
        Some(b'F') => &["FR", "EN"],
        Some(b'D') => &["DE", "EN"],
        Some(b'S') => &["ES", "EN"],
        Some(b'H') => &["NL", "EN"],
        Some(b'U') => &["AU", "EN"],
        _ => &["EN", "US", "FR", "DE", "ES", "IT"],
    }
}

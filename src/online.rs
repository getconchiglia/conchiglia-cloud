//! What the server downloads by itself, and how that is kept.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context as _, Result};
use rustls::crypto::ring;
use ureq::Agent;
use ureq::tls::TlsConfig;

/// Gives up on a request after `timeout`.
pub fn agent(timeout: Duration) -> Agent {
    let config = Agent::config_builder()
        .timeout_global(Some(timeout))
        .tls_config(tls());
    config.build().into()
}

#[expect(
    deprecated,
    reason = "it has no post-quantum algorithms, which files that anybody can see do not need"
)]
fn tls() -> TlsConfig {
    let provider = Arc::new(ring::default_provider());
    let config = TlsConfig::builder().unversioned_rustls_crypto_provider(provider);
    config.build()
}

/// `None` if there is no such file.
pub fn read(file: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(file) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| file.display().to_string()),
    }
}

/// Writes a file so that nobody finds half of it. Not for two at once.
pub fn keep(file: &Path, bytes: &[u8]) -> Result<()> {
    let part = file.with_extension("part");
    fs::write(&part, bytes)?;
    fs::rename(&part, file)?;
    Ok(())
}

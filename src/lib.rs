//! Shares the saves of Conchiglia and Conchiglia 3DS, and has a web page where users manage
//! their profile.
//!
//! - [`sync`] answers the devices, which sign their requests with a token.
//! - [`web`] answers browsers, where users sign in with a password.
//! - [`covers`] finds the pictures of the games for that page, and [`cheats`] the cheats
//!   for the devices.
//! - [`accounts`] and [`store`] keep what both need, in a folder for each user.

pub mod accounts;
pub mod cheats;
pub mod covers;
mod online;
pub mod patch;
pub mod protocol;
pub mod store;
pub mod sync;
pub mod web;

use std::time::{SystemTime, UNIX_EPOCH};

/// Unix seconds.
pub fn now() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(0, |d| d.as_secs())
}

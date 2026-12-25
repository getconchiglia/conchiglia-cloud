//! The network: the web page, what it asks for, and the requests of the devices.
//!
//! Browsers are known by a cookie that other sites cannot use. Besides, every request
//! that changes something has a header that other sites are not allowed to send.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{Json, Path, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, Response, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post, put};
use qrcodegen::{QrCode, QrCodeEcc};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use crate::accounts::{
    Account, Accounts, MAX_DEVICES, SESSION_SECONDS, is_valid_name, is_valid_password,
};
use crate::cheats::{Cheats, MAX_DATABASE, Refusal};
use crate::covers::{self, Covers};
use crate::now;
use crate::protocol::{
    CHANGES_PATH, CHEATS_PATH, MAX_BODY, NAMES_PATH, NONCE_HEADER, OLD_PATH, SAVES_PATH,
    SIGNATURE_HEADER, USER_HEADER, VERSIONS, VERSIONS_PATH, connection_code, decompress,
    is_valid_key,
};
use crate::store::{Limits, Save, Stores};
use crate::sync::{self, Call, Kept};

/// Enough for a large save over a slow connection.
const TIMEOUT: Duration = Duration::from_secs(120);
/// Each may take [`MAX_BODY`] of memory.
const SYNCS_AT_ONCE: usize = 32;
/// Checking a password takes 19 MB and a whole processor.
const PASSWORDS_AT_ONCE: usize = 2;
/// Not to weigh on a site that is not ours.
const DOWNLOADS_AT_ONCE: usize = 4;
/// Each takes [`MAX_DATABASE`] of memory.
const DATABASES_AT_ONCE: usize = 1;
const MAX_FAILURES: u32 = 10;
const FORGET_FAILURES: Duration = Duration::from_secs(600);
const MAX_DEVICE_NAME: usize = 40;
const COOKIE: &str = "conchiglia_cloud";
/// Sent by our page with every change.
const PAGE_HEADER: &str = "x-conchiglia-page";

pub struct Config {
    pub data: PathBuf,
    /// For each user.
    pub limits: Limits,
    /// Who knows it may sign up. `None` for nobody.
    pub invite: Option<String>,
    /// The address for computers, if it is not that of the page.
    pub url: Option<String>,
    /// The address for consoles, if it is not that for computers.
    pub console_url: Option<String>,
    /// Where the covers come from: [`covers::SITE`], or `None` to do without.
    pub covers: Option<String>,
    /// Where the cheats come from: [`crate::cheats::SITE`], or `None` for only those that
    /// users send.
    pub cheats: Option<String>,
}

struct Shared {
    config: Config,
    accounts: Accounts,
    stores: Stores,
    covers: Covers,
    cheats: Cheats,
    syncs: Semaphore,
    passwords: Semaphore,
    downloads: Semaphore,
    databases: Semaphore,
    failures: Mutex<HashMap<String, (u32, Instant)>>,
}

type App = Arc<Shared>;

/// An answer the page translates.
struct Problem(StatusCode, &'static str);

const SIGNED_OUT: Problem = Problem(StatusCode::UNAUTHORIZED, "signed_out");
const NOT_FOUND: Problem = Problem(StatusCode::NOT_FOUND, "not_found");

impl IntoResponse for Problem {
    fn into_response(self) -> Response<Body> {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

impl From<anyhow::Error> for Problem {
    fn from(error: anyhow::Error) -> Self {
        eprintln!("{error:#}");
        Self(StatusCode::INTERNAL_SERVER_ERROR, "failed")
    }
}

type Answer<T = Json<Value>> = Result<T, Problem>;

pub fn router(config: Config) -> Router {
    let shared = Arc::new(Shared {
        accounts: Accounts::new(config.data.clone()),
        stores: Stores::new(config.data.clone()),
        covers: Covers::new(&config.data, config.covers.clone()),
        cheats: Cheats::new(&config.data, config.cheats.clone()),
        config,
        syncs: Semaphore::new(SYNCS_AT_ONCE),
        passwords: Semaphore::new(PASSWORDS_AT_ONCE),
        downloads: Semaphore::new(DOWNLOADS_AT_ONCE),
        databases: Semaphore::new(DATABASES_AT_ONCE),
        failures: Mutex::default(),
    });
    let api = Router::new()
        .route("/profile", get(profile))
        .route("/signup", post(sign_up))
        .route("/login", post(log_in))
        .route("/logout", post(log_out))
        .route("/password", post(change_password))
        .route("/delete", post(delete_account))
        .route("/devices", post(add_device))
        .route("/devices/{id}", delete(remove_device))
        .route("/covers/{code}", get(cover))
        .route("/cheats", put(add_cheats).delete(remove_cheats))
        .route("/saves/{key}", delete(delete_save).put(rename_save))
        .route("/saves/{key}/{revision}", get(download).post(restore))
        .layer(middleware::from_fn(only_from_our_page));
    let page = |kind: &'static str, content: &'static [u8]| {
        get(move || async move { ([(header::CONTENT_TYPE, kind)], content) })
    };
    let html = page(
        "text/html; charset=utf-8",
        include_bytes!("../web/index.html"),
    );
    let css = page(
        "text/css; charset=utf-8",
        include_bytes!("../web/style.css"),
    );
    let js = page(
        "text/javascript; charset=utf-8",
        include_bytes!("../web/app.js"),
    );
    let icon = page("image/svg+xml", include_bytes!("../web/icon.svg"));
    let font = page("font/ttf", include_bytes!("../web/ConsoleSans.ttf"));
    Router::new()
        .route("/", html)
        .route("/style.css", css)
        .route("/app.js", js)
        .route("/icon.svg", icon)
        .route("/ConsoleSans.ttf", font)
        .route("/health", get(|| async { "ok" }))
        .route(VERSIONS_PATH, get(|| async { Json(VERSIONS) }))
        .nest("/api", api)
        .layer(middleware::map_response(protect))
        // Without all those headers, which would be longer than most of the answers.
        .merge(devices())
        .with_state(shared)
}

/// The paths in `PROTOCOL.md`.
fn devices() -> Router<App> {
    Router::new()
        .route(&format!("{CHANGES_PATH}/{{mark}}"), get(device))
        .route(&format!("{NAMES_PATH}/{{key}}"), put(device))
        .route(
            &format!("{SAVES_PATH}/{{key}}/{{base}}"),
            put(device).delete(device),
        )
        .route(
            &format!("{SAVES_PATH}/{{key}}/{{revision}}/{{from}}"),
            get(device),
        )
        .route(&format!("{CHEATS_PATH}/{{game}}"), get(device))
        .route(OLD_PATH, get(device))
        .route(
            &format!("{OLD_PATH}/{{key}}/{{revision}}"),
            get(device).put(device),
        )
}

/// Runs until the program is told to stop.
pub async fn serve(config: Config, address: SocketAddr) -> Result<()> {
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .with_context(|| format!("cannot listen on {address}"))?;
    println!("listening on {}", listener.local_addr()?);
    axum::serve(listener, router(config))
        .with_graceful_shutdown(stopped())
        .await?;
    Ok(())
}

async fn stopped() {
    let interrupted = tokio::signal::ctrl_c();
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        // What containers send.
        if let Ok(mut terminated) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = interrupted => {}
                _ = terminated.recv() => {}
            }
            return;
        }
    }
    let _ = interrupted.await;
}

/// The page only needs its own files, and must not be shown inside others.
async fn protect(mut response: Response<Body>) -> Response<Body> {
    let headers = response.headers_mut();
    for (name, value) in [
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; \
             img-src 'self'; connect-src 'self'; form-action 'self'; base-uri 'none'; \
             frame-ancestors 'none'",
        ),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    // Profiles are private, and the files change with the program.
    headers
        .entry(header::CACHE_CONTROL)
        .or_insert(HeaderValue::from_static("no-store"));
    response
}

async fn only_from_our_page(request: Request, next: Next) -> Response<Body> {
    let reads = request.method() == Method::GET;
    if !reads && !request.headers().contains_key(PAGE_HEADER) {
        return Problem(StatusCode::FORBIDDEN, "failed").into_response();
    }
    next.run(request).await
}

/// Runs what waits for the disk or takes long.
async fn work<T: Send + 'static>(
    app: &App,
    work: impl FnOnce(&Shared) -> Answer<T> + Send + 'static,
) -> Answer<T> {
    let app = app.clone();
    tokio::task::spawn_blocking(move || work(&app))
        .await
        .unwrap_or(Err(Problem(StatusCode::INTERNAL_SERVER_ERROR, "failed")))
}

impl Shared {
    /// Refuses to go on after too many wrong attempts.
    fn check_failures(&self, who: &str) -> Answer<()> {
        let mut failures = self.failures.lock().unwrap_or_else(PoisonError::into_inner);
        failures.retain(|_, (_, since)| since.elapsed() < FORGET_FAILURES);
        match failures.get(who) {
            Some((count, _)) if *count >= MAX_FAILURES => {
                Err(Problem(StatusCode::TOO_MANY_REQUESTS, "slow"))
            }
            _ => Ok(()),
        }
    }

    fn failed(&self, who: &str) {
        let mut failures = self.failures.lock().unwrap_or_else(PoisonError::into_inner);
        failures
            .entry(who.to_owned())
            .or_insert((0, Instant::now()))
            .0 += 1;
    }

    fn signed_in(&self, headers: &HeaderMap) -> Answer<(String, Account)> {
        let session = cookie(headers).ok_or(SIGNED_OUT)?;
        self.accounts.session(session)?.ok_or(SIGNED_OUT)
    }

    /// Where computers and consoles find this server, seen from the browser.
    fn addresses(&self, headers: &HeaderMap) -> (Option<String>, Option<String>) {
        let clean = |url: &String| url.trim_end_matches('/').to_owned();
        let url = self
            .config
            .url
            .as_ref()
            .map(clean)
            .or_else(|| own_url(headers));
        let console = self.config.console_url.as_ref().map(clean).or_else(|| {
            let url = url.as_ref()?;
            let (_, host) = url.split_once("://")?;
            // That would be the console itself.
            let local = ["localhost", "127.", "[::1]"];
            (!local.iter().any(|l| host.starts_with(l))).then(|| url.clone())
        });
        (url, console)
    }
}

fn own_url(headers: &HeaderMap) -> Option<String> {
    let text = |name: &str| headers.get(name)?.to_str().ok();
    let host = text("host")?;
    let allowed = |c: char| c.is_ascii_alphanumeric() || ".-:[]".contains(c);
    if host.is_empty() || !host.chars().all(allowed) {
        return None;
    }
    let scheme = if is_secure(headers) { "https" } else { "http" };
    Some(format!("{scheme}://{host}"))
}

/// Whether the browser uses HTTPS, which ends in a proxy.
fn is_secure(headers: &HeaderMap) -> bool {
    let forwarded = headers.get("x-forwarded-proto");
    let forwarded = forwarded.and_then(|v| v.to_str().ok()).unwrap_or_default();
    forwarded
        .split(',')
        .next()
        .is_some_and(|p| p.trim() == "https")
}

fn cookie(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|c| c.trim().strip_prefix(COOKIE)?.strip_prefix('='))
}

/// An answer that signs a browser in, or out if `session` is empty.
fn with_session(headers: &HeaderMap, session: &str) -> impl IntoResponse + use<> {
    let age = if session.is_empty() {
        0
    } else {
        SESSION_SECONDS
    };
    let secure = if is_secure(headers) { "; Secure" } else { "" };
    let cookie =
        format!("{COOKIE}={session}; Path=/; HttpOnly; SameSite=Strict; Max-Age={age}{secure}");
    ([(header::SET_COOKIE, cookie)], Json(json!({})))
}

async fn profile(State(app): State<App>, headers: HeaderMap) -> Answer {
    work(&app, move |app| {
        let (user, account) = match app.signed_in(&headers) {
            Err(Problem(StatusCode::UNAUTHORIZED, _)) => {
                return Ok(Json(
                    json!({ "user": null, "signup": app.config.invite.is_some() }),
                ));
            }
            signed_in => signed_in?,
        };
        let mut games: Vec<(String, Vec<Save>)> = Vec::new();
        for save in app.stores.of(&user)?.all()? {
            match games.last_mut().filter(|(key, _)| *key == save.key) {
                Some((_, revisions)) => revisions.insert(0, save),
                None => games.push((save.key.clone(), vec![save])),
            }
        }
        let games: Vec<_> = games
            .iter()
            .map(|(key, revisions)| {
                let about = |s: &Save| {
                    json!({
                        "revision": s.revision, "modified": s.modified,
                        "size": s.size, "device": s.device, "deleted": s.is_deletion(),
                    })
                };
                let revisions_json: Vec<_> = revisions.iter().map(about).collect();
                json!({
                    "key": key, "title": revisions[0].title, "name": revisions[0].name,
                    "revisions": revisions_json,
                })
            })
            .collect();
        // The tokens are only shown once.
        let devices: Vec<_> = account
            .devices
            .iter()
            .map(|d| json!({ "id": d.id, "name": d.name, "created": d.created, "seen": d.seen }))
            .collect();
        let (address, console) = app.addresses(&headers);
        Ok(Json(json!({
            "user": user,
            "now": now(),
            "created": account.created,
            "devices": devices,
            "max_devices": MAX_DEVICES,
            "games": games,
            "max_games": app.config.limits.games,
            "covers": app.covers.is_on(),
            "cheats": app.cheats.about(&user)?,
            "max_cheats": MAX_DATABASE,
            "address": address,
            "console": console,
        })))
    })
    .await
}

#[derive(Deserialize)]
struct SignUp {
    user: String,
    password: String,
    invite: String,
}

async fn sign_up(
    State(app): State<App>,
    headers: HeaderMap,
    Json(form): Json<SignUp>,
) -> Answer<impl IntoResponse> {
    let _permit = app.passwords.acquire().await.expect("never closed");
    work(&app, move |app| {
        // Not a valid user name, so nobody else has it.
        const INVITES: &str = "*invites";
        let invite = app.config.invite.as_deref();
        let invite = invite.ok_or(Problem(StatusCode::FORBIDDEN, "closed"))?;
        app.check_failures(INVITES)?;
        if !same(form.invite.trim(), invite) {
            app.failed(INVITES);
            return Err(Problem(StatusCode::FORBIDDEN, "invite"));
        }
        let user = form.user.trim().to_lowercase();
        if !is_valid_name(&user) {
            return Err(Problem(StatusCode::BAD_REQUEST, "name"));
        }
        if !is_valid_password(&form.password) {
            return Err(Problem(StatusCode::BAD_REQUEST, "password"));
        }
        if !app.accounts.add(&user, &form.password, false)? {
            return Err(Problem(StatusCode::CONFLICT, "taken"));
        }
        println!("{user} has signed up");
        Ok(with_session(&headers, &app.accounts.open_session(&user)?))
    })
    .await
}

/// Takes as long wherever the first difference is.
fn same(a: &str, b: &str) -> bool {
    use sha2::{Digest, Sha256};
    Sha256::digest(a) == Sha256::digest(b)
}

#[derive(Deserialize)]
struct LogIn {
    user: String,
    password: String,
}

async fn log_in(
    State(app): State<App>,
    headers: HeaderMap,
    Json(form): Json<LogIn>,
) -> Answer<impl IntoResponse> {
    let _permit = app.passwords.acquire().await.expect("never closed");
    work(&app, move |app| {
        let user = form.user.trim().to_lowercase();
        app.check_password(&user, &form.password)?;
        Ok(with_session(&headers, &app.accounts.open_session(&user)?))
    })
    .await
}

impl Shared {
    fn check_password(&self, user: &str, password: &str) -> Answer<()> {
        let wrong = Problem(StatusCode::FORBIDDEN, "credentials");
        // Also keeps nonsense out of the list of failures.
        if !is_valid_name(user) || password.len() > 1000 {
            return Err(wrong);
        }
        self.check_failures(user)?;
        if !self.accounts.is_password(user, password)? {
            self.failed(user);
            return Err(wrong);
        }
        Ok(())
    }
}

async fn log_out(State(app): State<App>, headers: HeaderMap) -> Answer<impl IntoResponse> {
    work(&app, move |app| {
        app.signed_in(&headers)?;
        app.accounts
            .close_session(cookie(&headers).unwrap_or_default())?;
        Ok(with_session(&headers, ""))
    })
    .await
}

#[derive(Deserialize)]
struct NewPassword {
    current: String,
    new: String,
}

async fn change_password(
    State(app): State<App>,
    headers: HeaderMap,
    Json(form): Json<NewPassword>,
) -> Answer<impl IntoResponse> {
    let _permit = app.passwords.acquire().await.expect("never closed");
    work(&app, move |app| {
        let (user, _) = app.signed_in(&headers)?;
        app.check_password(&user, &form.current)?;
        if !is_valid_password(&form.new) {
            return Err(Problem(StatusCode::BAD_REQUEST, "password"));
        }
        app.accounts.set_password(&user, &form.new)?;
        // Only this browser stays signed in.
        Ok(with_session(&headers, &app.accounts.open_session(&user)?))
    })
    .await
}

#[derive(Deserialize)]
struct Confirm {
    password: String,
}

async fn delete_account(
    State(app): State<App>,
    headers: HeaderMap,
    Json(form): Json<Confirm>,
) -> Answer<impl IntoResponse> {
    let _permit = app.passwords.acquire().await.expect("never closed");
    work(&app, move |app| {
        let (user, _) = app.signed_in(&headers)?;
        app.check_password(&user, &form.password)?;
        app.stores.remove(&app.accounts, &user)?;
        println!("{user} has left");
        Ok(with_session(&headers, ""))
    })
    .await
}

#[derive(Deserialize)]
struct NewDevice {
    name: String,
    console: bool,
}

async fn add_device(
    State(app): State<App>,
    headers: HeaderMap,
    Json(form): Json<NewDevice>,
) -> Answer {
    work(&app, move |app| {
        let (user, _) = app.signed_in(&headers)?;
        let name: String = form.name.trim().chars().take(MAX_DEVICE_NAME).collect();
        if name.is_empty() {
            return Err(Problem(StatusCode::BAD_REQUEST, "device_name"));
        }
        let (computer, console) = app.addresses(&headers);
        let address = if form.console { console } else { computer };
        let address = address.ok_or(Problem(StatusCode::CONFLICT, "address"))?;
        let device = app.accounts.add_device(&user, &name)?;
        let device = device.ok_or(Problem(StatusCode::CONFLICT, "devices"))?;
        let code = connection_code(&address, &user, &device.token);
        Ok(Json(json!({
            "name": device.name,
            "server": address,
            "user": user,
            "token": device.token,
            "code": code,
            "qr": qr(&code),
        })))
    })
    .await
}

/// A row of 0 and 1 for each line. `None` if the address is far too long.
fn qr(text: &str) -> Option<Vec<String>> {
    // The fewer dots, the better for the camera of the console.
    let code = QrCode::encode_text(text, QrCodeEcc::Low).ok()?;
    let line = |y| {
        (0..code.size())
            .map(|x| if code.get_module(x, y) { '1' } else { '0' })
            .collect()
    };
    Some((0..code.size()).map(line).collect())
}

async fn remove_device(
    State(app): State<App>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Answer {
    work(&app, move |app| {
        let (user, _) = app.signed_in(&headers)?;
        app.accounts.remove_device(&user, &id)?;
        Ok(Json(json!({})))
    })
    .await
}

async fn delete_save(
    State(app): State<App>,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Answer {
    work(&app, move |app| {
        let (user, _) = app.signed_in(&headers)?;
        let found = app.stores.of(&user)?.remove(&key)?;
        found.then(|| Json(json!({}))).ok_or(NOT_FOUND)
    })
    .await
}

#[derive(Deserialize)]
struct NewName {
    name: String,
}

async fn rename_save(
    State(app): State<App>,
    headers: HeaderMap,
    Path(key): Path<String>,
    Json(form): Json<NewName>,
) -> Answer {
    work(&app, move |app| {
        let (user, _) = app.signed_in(&headers)?;
        let name = sync::clean(&form.name, sync::MAX_NAME);
        let renamed = app.stores.of(&user)?.rename(&key, &name)?;
        renamed.map(|_| Json(json!({}))).ok_or(NOT_FOUND)
    })
    .await
}

async fn restore(
    State(app): State<App>,
    headers: HeaderMap,
    Path((key, revision)): Path<(String, u64)>,
) -> Answer {
    work(&app, move |app| {
        let (user, _) = app.signed_in(&headers)?;
        let restored = app.stores.of(&user)?.restore(&key, revision, now())?;
        restored.map(|_| Json(json!({}))).ok_or(NOT_FOUND)
    })
    .await
}

async fn download(
    State(app): State<App>,
    headers: HeaderMap,
    Path((key, revision)): Path<(String, u64)>,
) -> Answer<impl IntoResponse> {
    work(&app, move |app| {
        let (user, _) = app.signed_in(&headers)?;
        // It becomes the name of a file.
        if !is_valid_key(&key) {
            return Err(NOT_FOUND);
        }
        let data = app.stores.of(&user)?.get(&key, revision)?;
        let save = data.and_then(|d| decompress(&d)).ok_or(NOT_FOUND)?;
        // Windows does not allow the colon after the console.
        let game = key.split_once(':').map_or("", |(_, game)| game);
        let name = format!("attachment; filename=\"{game}.sav\"");
        let kind = "application/octet-stream".to_owned();
        let headers = [
            (header::CONTENT_TYPE, kind),
            (header::CONTENT_DISPOSITION, name),
        ];
        Ok((headers, save))
    })
    .await
}

/// The cover of one of the user's games: others would make this fetch anything.
async fn cover(
    State(app): State<App>,
    headers: HeaderMap,
    Path(code): Path<String>,
) -> Answer<impl IntoResponse> {
    let wanted = code.clone();
    let kept = work(&app, move |app| {
        let (user, _) = app.signed_in(&headers)?;
        let saves = app.stores.of(&user)?.list()?;
        let is_theirs = saves.iter().any(|s| covers::code(&s.key) == Some(&*wanted));
        if !app.covers.is_on() || !is_theirs {
            return Err(NOT_FOUND);
        }
        Ok(app.covers.kept(&wanted)?)
    });
    let cover = if let Some(kept) = kept.await? {
        kept
    } else {
        let _permit = app.downloads.acquire().await.expect("never closed");
        work(&app, move |app| Ok(app.covers.download(&code)?)).await?
    };
    let headers = [
        (header::CONTENT_TYPE, "image/jpeg"),
        (header::CACHE_CONTROL, "private, max-age=604800"),
    ];
    Ok((headers, cover.ok_or(NOT_FOUND)?))
}

/// Takes a database of cheats for the devices of the user, compressed with zlib.
async fn add_cheats(State(app): State<App>, request: Request) -> Answer {
    const TOO_LARGE: Problem = Problem(StatusCode::PAYLOAD_TOO_LARGE, "cheats_large");
    let (head, body) = request.into_parts();
    let user = work(&app, move |app| Ok(app.signed_in(&head.headers)?.0)).await?;
    let _permit = app.databases.acquire().await.expect("never closed");
    let body = tokio::time::timeout(TIMEOUT, to_bytes(body, MAX_BODY)).await;
    let body = body.map_err(|_| Problem(StatusCode::REQUEST_TIMEOUT, "failed"))?;
    let body = body.map_err(|_| TOO_LARGE)?;
    work(&app, move |app| match app.cheats.put(&user, &body)? {
        Ok(()) => Ok(Json(json!({}))),
        Err(Refusal::TooLarge) => Err(TOO_LARGE),
        Err(Refusal::NotOne) => Err(Problem(StatusCode::BAD_REQUEST, "cheats")),
    })
    .await
}

async fn remove_cheats(State(app): State<App>, headers: HeaderMap) -> Answer {
    work(&app, move |app| {
        let (user, _) = app.signed_in(&headers)?;
        app.cheats.remove(&user)?;
        Ok(Json(json!({})))
    })
    .await
}

/// A request of a device.
async fn device(State(app): State<App>, request: Request) -> Response<Body> {
    let answer = async {
        let _permit = app.syncs.acquire().await.expect("never closed");
        let (head, body) = request.into_parts();
        let Ok(body) = to_bytes(body, MAX_BODY).await else {
            return StatusCode::PAYLOAD_TOO_LARGE.into_response();
        };
        let reply = work(&app, move |app| {
            let text = |name: &str| {
                let value = head.headers.get(name).and_then(|v| v.to_str().ok());
                value.unwrap_or_default()
            };
            let call = Call {
                method: head.method.as_str(),
                path: head.uri.path(),
                user: text(USER_HEADER),
                nonce: text(NONCE_HEADER),
                signature: text(SIGNATURE_HEADER),
                body: &body,
            };
            let kept = Kept {
                accounts: &app.accounts,
                stores: &app.stores,
                cheats: &app.cheats,
            };
            Ok(sync::respond(&kept, app.config.limits, &call))
        });
        let reply = match reply.await {
            Ok(reply) => reply,
            Err(problem) => return problem.into_response(),
        };
        let status = StatusCode::from_u16(reply.status).expect("one of ours");
        // Never to be answered from a copy. The rest is of no use to a device.
        let headers = [(header::CACHE_CONTROL, "no-store")];
        let mut response = (status, headers, reply.body).into_response();
        response.headers_mut().remove(header::CONTENT_TYPE);
        if let Some(signature) = reply.signature.and_then(|s| s.parse().ok()) {
            response.headers_mut().insert(SIGNATURE_HEADER, signature);
        }
        response
    };
    tokio::time::timeout(TIMEOUT, answer)
        .await
        .unwrap_or_else(|_| StatusCode::REQUEST_TIMEOUT.into_response())
}

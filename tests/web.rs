//! The page and the devices, as seen from outside.

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Request, StatusCode, Uri};
use conchiglia_cloud::patch::{apply, diff};
use conchiglia_cloud::protocol::{decompress, hash, to_hex};
use conchiglia_cloud::store::Limits;
use conchiglia_cloud::web::{Config, router};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use tower::ServiceExt;

struct Site {
    router: Router,
    _data: TempDir,
}

struct Answer {
    status: u16,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }

    fn error(&self) -> (u16, String) {
        (self.status, self.json()["error"].as_str().unwrap().into())
    }

    /// What the browser sends back.
    fn cookie(&self) -> String {
        let cookie = self.headers["set-cookie"].to_str().unwrap();
        assert!(cookie.contains("HttpOnly; SameSite=Strict"));
        cookie.split(';').next().unwrap().to_owned()
    }
}

impl Site {
    fn new() -> Self {
        Self::with(|_| {})
    }

    fn with(edit: impl FnOnce(&mut Config)) -> Self {
        let data = tempfile::tempdir().unwrap();
        let mut config = Config {
            data: data.path().to_owned(),
            limits: Limits {
                games: 2,
                revisions: 3,
            },
            invite: Some("friends".into()),
            url: None,
            console_url: None,
            covers: None,
            cheats: None,
        };
        edit(&mut config);
        Self {
            router: router(config),
            _data: data,
        }
    }

    async fn send(&self, request: Request<Body>) -> Answer {
        let response = self.router.clone().oneshot(request).await.unwrap();
        Answer {
            status: response.status().as_u16(),
            headers: response.headers().clone(),
            body: to_bytes(response.into_body(), 1 << 25)
                .await
                .unwrap()
                .into(),
        }
    }

    async fn ask(&self, method: &str, path: &str, cookie: &str, body: Value) -> Answer {
        let request = Request::builder()
            .method(method)
            .uri(format!("/api/{path}"))
            .header("host", "192.168.1.5:8766")
            .header("x-conchiglia-page", "1")
            .header("cookie", format!("other=1; {cookie}"))
            .header("content-type", "application/json");
        self.send(request.body(body.to_string().into()).unwrap())
            .await
    }

    /// Returns the cookie.
    async fn sign_up(&self, user: &str) -> String {
        let form = json!({ "user": user, "password": "password", "invite": "friends" });
        let answer = self.ask("POST", "signup", "", form).await;
        assert_eq!(answer.status, 200);
        answer.cookie()
    }

    /// Returns the token.
    async fn add_device(&self, cookie: &str) -> String {
        let form = json!({ "name": "3DS", "console": true });
        let answer = self.ask("POST", "devices", cookie, form).await;
        assert_eq!(answer.status, 200);
        answer.json()["token"].as_str().unwrap().to_owned()
    }

    /// A signed request, as Conchiglia makes them.
    async fn device(&self, token: &str, method: &str, path: &str, body: &[u8]) -> Answer {
        let sign = |head: String, body: &[u8]| {
            let token = token.replace('-', "");
            let mut mac = Hmac::<Sha256>::new_from_slice(token.as_bytes()).unwrap();
            mac.update(head.as_bytes());
            mac.update(&Sha256::digest(body));
            to_hex(&mac.finalize().into_bytes())
        };
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header("x-conchiglia-user", "ada")
            .header("x-conchiglia-nonce", "n1")
            .header(
                "x-conchiglia-signature",
                sign(format!("request\n{method}\n{path}\nn1\n"), body),
            );
        let answer = self.send(request.body(body.to_vec().into()).unwrap()).await;
        if let Some(signature) = answer.headers.get("x-conchiglia-signature") {
            let head = format!("response\nn1\n{}\n", answer.status);
            assert_eq!(signature.to_str().unwrap(), sign(head, &answer.body));
        } else {
            assert!(answer.status >= 400);
        }
        answer
    }
}

fn upload(save: &[u8]) -> Vec<u8> {
    let about = json!({ "modified": 5, "hash": hash(save), "title": "Mario" });
    let mut body = format!("{about}\n").into_bytes();
    body.extend(miniz_oxide::deflate::compress_to_vec_zlib(save, 6));
    body
}

#[tokio::test]
async fn signs_up_and_in() {
    let site = Site::new();
    let nobody = site.ask("GET", "profile", "", json!({})).await.json();
    assert_eq!(nobody, json!({ "user": null, "signup": true }));
    for (user, password, invite, error) in [
        ("ada", "password", "guess", (403, "invite")),
        ("a b", "password", "friends", (400, "name")),
        ("ada", "short", "friends", (400, "password")),
    ] {
        let form = json!({ "user": user, "password": password, "invite": invite });
        let answer = site.ask("POST", "signup", "", form).await;
        assert_eq!(answer.error(), (error.0, error.1.to_owned()));
    }
    let first = site.sign_up(" Ada ").await;
    let form = json!({ "user": "ada", "password": "password", "invite": "friends" });
    let taken = site.ask("POST", "signup", "", form).await;
    assert_eq!(taken.error().1, "taken");

    let log_in = |password| json!({ "user": "ada", "password": password });
    let answer = site.ask("POST", "login", "", log_in("password")).await;
    let second = answer.cookie();
    let user = async |cookie: &str| {
        let answer = site.ask("GET", "profile", cookie, json!({})).await;
        answer.json()["user"].clone()
    };
    assert_eq!(
        (user(&first).await, user(&second).await),
        ("ada".into(), "ada".into())
    );

    let form = json!({ "current": "password", "new": "password 2" });
    let third = site.ask("POST", "password", &first, form).await.cookie();
    assert!(user(&first).await.is_null() && user(&second).await.is_null());
    assert_eq!(user(&third).await, "ada");
    site.ask("POST", "logout", &third, json!({})).await;
    assert!(user(&third).await.is_null());

    // Guessing stops working soon, even with the right one in the end.
    for _ in 0..10 {
        let answer = site.ask("POST", "login", "", log_in("wrong")).await;
        assert_eq!(answer.error().1, "credentials");
    }
    let answer = site.ask("POST", "login", "", log_in("password 2")).await;
    assert_eq!(answer.error(), (429, "slow".into()));
}

#[tokio::test]
async fn nobody_signs_up_without_an_invitation() {
    let site = Site::with(|c| c.invite = None);
    let form = json!({ "user": "ada", "password": "password", "invite": "" });
    let answer = site.ask("POST", "signup", "", form).await;
    assert_eq!(answer.error(), (403, "closed".into()));
}

#[tokio::test]
async fn other_sites_can_do_nothing() {
    let site = Site::new();
    let cookie = site.sign_up("ada").await;
    let request = Request::post("/api/logout").header("cookie", &cookie);
    let answer = site.send(request.body(Body::empty()).unwrap()).await;
    assert_eq!(answer.status, 403);
    for (method, path) in [
        ("POST", "devices"),
        ("DELETE", "devices/x"),
        ("DELETE", "saves/nds:A"),
        ("PUT", "saves/nds:A"),
        ("POST", "saves/nds:A/1"),
        ("GET", "saves/nds:A/1"),
        ("POST", "logout"),
        ("POST", "password"),
        ("POST", "delete"),
    ] {
        let form =
            json!({ "name": "x", "console": false, "current": "", "new": "", "password": "" });
        let answer = site.ask(method, path, "conchiglia_cloud=ada.x", form).await;
        assert_eq!(answer.status, 401, "{method} {path}");
    }
    let page = Request::get("/").body(Body::empty()).unwrap();
    let page = site.send(page).await;
    assert_eq!(page.status, 200);
    let policy = page.headers["content-security-policy"].to_str().unwrap();
    assert!(policy.starts_with("default-src 'none'"));
}

#[tokio::test]
async fn devices_share_saves_until_they_are_removed() {
    let site = Site::new();
    let cookie = site.sign_up("ada").await;
    let token = site.add_device(&cookie).await;
    let other = site.add_device(&cookie).await;

    let put = async |token: &str, key: &str, base: u64, save: &[u8]| {
        let path = format!("/v1/saves/{key}/{base}");
        site.device(token, "PUT", &path, &upload(save)).await.status
    };
    assert_eq!(put(&token, "nds:AMCE-1", 0, b"one").await, 200);
    assert_eq!(put(&token, "nds:AMCE-1", 0, b"two").await, 409);
    assert_eq!(put(&other, "nds:AMCE-1", 1, b"two").await, 200);
    assert_eq!(put(&token, "nds:AAAE-1", 0, b"a").await, 200);
    assert_eq!(put(&token, "nds:BBBE-1", 0, b"b").await, 507);
    assert_eq!(put(&token, "nds:AMCE-1", 2, &[0xFF; 9]).await, 400);
    assert_eq!(put("wrong", "nds:AMCE-1", 2, b"x").await, 401);
    let list = site.device(&token, "GET", "/v1/saves", b"").await.json();
    assert_eq!(list["saves"][1]["revision"], 2);

    let profile = site.ask("GET", "profile", &cookie, json!({})).await;
    assert!(!String::from_utf8_lossy(&profile.body).contains(&token));
    let profile = profile.json();
    let game = &profile["games"][1];
    assert_eq!(
        (&game["key"], &game["title"]),
        (&json!("nds:AMCE-1"), &json!("Mario"))
    );
    assert_eq!(game["revisions"][0]["revision"], 2);
    assert_eq!(game["revisions"][0]["device"], "3DS");
    assert!(profile["devices"][0]["seen"].is_u64());

    // Back to the first one, for every device.
    let answer = site
        .ask("POST", "saves/nds:AMCE-1/1", &cookie, json!({}))
        .await;
    assert_eq!(answer.status, 200);
    let save = site
        .ask("GET", "saves/nds:AMCE-1/3", &cookie, json!({}))
        .await;
    assert_eq!(save.body, b"one");
    let name = save.headers["content-disposition"].to_str().unwrap();
    assert_eq!(name, "attachment; filename=\"AMCE-1.sav\"");
    let answer = site
        .ask("DELETE", "saves/nds:AMCE-1", &cookie, json!({}))
        .await;
    assert_eq!(answer.status, 200);
    let answer = site
        .ask("DELETE", "saves/nds:AMCE-1", &cookie, json!({}))
        .await;
    assert_eq!(answer.status, 404);

    let id = profile["devices"][0]["id"].as_str().unwrap();
    let path = format!("devices/{id}");
    site.ask("DELETE", &path, &cookie, json!({})).await;
    let status = async |token| site.device(token, "GET", "/v1/saves", b"").await.status;
    assert_eq!((status(&token).await, status(&other).await), (401, 200));

    let form = |password| json!({ "password": password });
    let answer = site.ask("POST", "delete", &cookie, form("wrong")).await;
    assert_eq!(answer.status, 403);
    let answer = site.ask("POST", "delete", &cookie, form("password")).await;
    assert_eq!(answer.status, 200);
    assert_eq!(status(&other).await, 401);
    // Whoever takes the name next starts from nothing.
    let cookie = site.sign_up("ada").await;
    let profile = site.ask("GET", "profile", &cookie, json!({})).await;
    assert_eq!(profile.json()["games"], json!([]));
}

/// What a device sends and gets with version 2.
#[tokio::test]
async fn only_what_has_changed_travels() {
    let site = Site::new();
    let cookie = site.sign_up("ada").await;
    let token = site.add_device(&cookie).await;
    let ask =
        async |method: &str, path: &str, body: &[u8]| site.device(&token, method, path, body).await;
    let news = async |mark: &str| {
        let answer = ask("GET", &format!("/v2/changes/{mark}"), b"").await;
        assert_eq!(answer.status, 200);
        serde_json::from_slice::<Value>(&decompress(&answer.body).unwrap()).unwrap()
    };
    let send = |about: Value, data: &[u8]| {
        let mut body = format!("{about}\n").into_bytes();
        body.extend(miniz_oxide::deflate::compress_to_vec_zlib(data, 6));
        body
    };
    // Without a signature: those that cannot sign have to understand it too.
    let versions = Request::get("/protocol").body(Body::empty()).unwrap();
    let versions = site.send(versions).await.json();
    let expected = json!({ "server": "conchiglia-cloud", "oldest": 1, "newest": 3 });
    assert_eq!(versions, expected);
    let nothing = news("0").await;
    assert_eq!(
        (&nothing["all"], &nothing["saves"]),
        (&json!(true), &json!([]))
    );

    // Hard to compress, as the worst of saves.
    let first: Vec<u8> = (0..60_000_u32)
        .flat_map(|i| Sha256::digest(i.to_le_bytes())[..2].to_vec())
        .collect();
    let mut second = first.clone();
    second[70_000..70_100].fill(7);
    let about = json!({ "modified": 5, "hash": hash(&first), "title": "Mario", "name": "One\n" });
    let done = ask("PUT", "/v2/saves/nds:A.1/0", &send(about, &first)).await;
    assert_eq!(done.json()["before"], nothing["mark"]);
    let mark = done.json()["mark"].as_str().unwrap().to_owned();

    let about = |from: u64| json!({ "modified": 6, "hash": hash(&second), "from": from });
    let patch = send(about(1), &diff(&first, &second));
    assert!(patch.len() < 200, "{}", patch.len());
    let lost = send(about(9), &diff(&first, &second));
    assert_eq!(ask("PUT", "/v2/saves/nds:A.1/1", &lost).await.status, 410);
    let wrong = send(about(1), &diff(&second, &first));
    assert_eq!(ask("PUT", "/v2/saves/nds:A.1/1", &wrong).await.status, 400);
    let done = ask("PUT", "/v2/saves/nds:A.1/1", &patch).await;
    assert_eq!((done.status, &done.json()["revision"]), (200, &json!(2)));
    let late = ask("PUT", "/v2/saves/nds:A.1/1", &patch).await;
    assert_eq!((late.status, &late.json()["revision"]), (409, &json!(2)));

    let expected = json!([{
        "key": "nds:A.1", "revision": 2, "modified": 6, "hash": hash(&second), "name": "One",
    }]);
    let seen = news(&mark).await;
    assert_eq!((&seen["all"], &seen["saves"]), (&json!(false), &expected));
    let same = ask(
        "GET",
        &format!("/v2/changes/{}", seen["mark"].as_str().unwrap()),
        b"",
    )
    .await;
    assert!(same.body.len() < 100, "{}", same.body.len());
    let headers = same
        .headers
        .iter()
        .map(|(n, v)| n.as_str().len() + v.len() + 4);
    assert!(headers.sum::<usize>() < 200, "{:?}", same.headers);

    for (from, used, longest) in [(1, 1, 200), (0, 0, 130_000), (7, 0, 130_000)] {
        let path = format!("/v2/saves/nds:A.1/2/{from}");
        let got = ask("GET", &path, b"").await;
        assert!(got.body.len() < longest, "{}", got.body.len());
        let end = got.body.iter().position(|b| *b == b'\n').unwrap();
        assert_eq!(got.body[..end], *format!("{{\"from\":{used}}}").as_bytes());
        let data = decompress(&got.body[end + 1..]).unwrap();
        let save = if used > 0 {
            apply(&first, &data).unwrap()
        } else {
            data
        };
        assert!(save == second);
    }

    let renamed = ask("PUT", "/v2/names/nds:A.1", "Città ".as_bytes()).await;
    assert_eq!(renamed.json()["before"], seen["mark"]);
    assert_eq!(ask("PUT", "/v2/names/nds:B", b"x").await.status, 404);
    let game = site.ask("GET", "profile", &cookie, json!({})).await.json()["games"][0].clone();
    assert_eq!(
        (&game["name"], &game["title"]),
        (&json!("Città"), &json!("Mario"))
    );
    let form = json!({ "name": "Page" });
    let path = "saves/nds:A.1";
    assert_eq!(site.ask("PUT", path, &cookie, form).await.status, 200);
    assert_eq!(news("0").await["saves"][0]["name"], "Page");

    // Deleted for all, also for those that only know version 1.
    assert_eq!(ask("DELETE", "/v2/saves/nds:A.1/1", b"").await.status, 409);
    assert_eq!(ask("DELETE", "/v2/saves/nds:B/0", b"").await.status, 404);
    let deleted = ask("DELETE", "/v2/saves/nds:A.1/2", b"").await;
    assert_eq!(deleted.json()["revision"], 3);
    assert_eq!(news("0").await["saves"][0]["hash"], "");
    assert_eq!(ask("GET", "/v2/saves/nds:A.1/3/0", b"").await.status, 404);
    let old = ask("GET", "/v1/saves", b"").await.json();
    assert_eq!(old["saves"], json!([]));
    // The page brings it back.
    let path = "saves/nds:A.1/2";
    let answer = site.ask("POST", path, &cookie, json!({})).await;
    assert_eq!(answer.status, 200);
    let back = news("0").await["saves"][0].clone();
    assert_eq!(
        (&back["revision"], &back["name"]),
        (&json!(4), &json!("Page"))
    );
}

#[tokio::test]
async fn tells_each_device_an_address_it_can_use() {
    let addresses = async |site: &Site, host: &str, proto: &str| {
        let form = json!({ "user": "ada", "password": "password" });
        let cookie = match site.ask("POST", "login", "", form).await {
            answer if answer.status == 200 => answer.cookie(),
            _ => site.sign_up("ada").await,
        };
        let request = Request::get("/api/profile")
            .header("host", host)
            .header("x-forwarded-proto", proto)
            .header("cookie", cookie);
        let answer = site.send(request.body(Body::empty()).unwrap()).await;
        let answer = answer.json();
        (answer["address"].clone(), answer["console"].clone())
    };
    let site = Site::new();
    let lan = json!("http://10.0.0.2:8766");
    assert_eq!(
        addresses(&site, "10.0.0.2:8766", "").await,
        (lan.clone(), lan.clone())
    );
    let site_url = json!("https://me.example");
    assert_eq!(
        addresses(&site, "me.example", "https").await,
        (site_url.clone(), site_url)
    );
    assert!(addresses(&site, "localhost:8766", "").await.1.is_null());
    assert!(addresses(&site, "localhost", "https").await.1.is_null());
    assert!(addresses(&site, "evil/#", "").await.0.is_null());

    let site = Site::with(|c| c.console_url = Some("http://10.0.0.2:8766/".into()));
    assert_eq!(addresses(&site, "me.example", "https").await.1, lan);

    let cookie = json!({ "user": "ada", "password": "password" });
    let cookie = site.ask("POST", "login", "", cookie).await.cookie();
    let form = json!({ "name": "3DS", "console": true });
    let device = site.ask("POST", "devices", &cookie, form).await.json();
    let code = device["code"].as_str().unwrap();
    assert!(code.starts_with("conchiglia:http://10.0.0.2:8766#ada:"));
    let qr = device["qr"].as_array().unwrap();
    // Small enough for the camera of the console.
    assert!(qr.len() <= 37, "{}", qr.len());

    // Computers have a webcam, and an address of their own.
    let form = json!({ "name": "Laptop", "console": false });
    let device = site.ask("POST", "devices", &cookie, form).await.json();
    let code = device["code"].as_str().unwrap();
    assert!(
        !code.starts_with("conchiglia:http://10.0.0.2:8766#"),
        "{code}"
    );
    assert!(!device["qr"].as_array().unwrap().is_empty());
}

/// A site with one cover, at an address of this computer, and the paths it was asked for.
async fn cover_site() -> (String, Arc<Mutex<Vec<String>>>) {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    let answer = move |uri: Uri| async move {
        seen.lock().unwrap().push(uri.path().to_owned());
        match uri.path() {
            "/ds/coverM/EN/AMCE.jpg" => (StatusCode::OK, COVER),
            // Not a picture, whatever it says.
            "/ds/coverM/US/FAKE.jpg" => (StatusCode::OK, &b"<html>"[..]),
            "/ds/coverM/US/DOWE.jpg" => (StatusCode::BAD_GATEWAY, &b""[..]),
            _ => (StatusCode::NOT_FOUND, &b""[..]),
        }
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, Router::new().fallback(answer)).await });
    (format!("http://{address}"), asked)
}

const COVER: &[u8] = b"\xFF\xD8\xFFcover";

#[tokio::test]
async fn shows_the_covers_of_the_games_of_the_user() {
    let (address, asked) = cover_site().await;
    let asked = || std::mem::take(&mut *asked.lock().unwrap());
    let site = Site::with(|c| {
        c.covers = Some(address);
        c.limits.games = 9;
    });
    let ada = site.sign_up("ada").await;
    let token = site.add_device(&ada).await;
    for key in ["AMCE-1", "AMCE-1.2", "FAKE-2", "DOWE-3", "tool-4"] {
        let path = format!("/v2/saves/nds:{key}/0");
        let sent = site.device(&token, "PUT", &path, &upload(b"save")).await;
        assert_eq!(sent.status, 200, "{key}");
    }
    let cover = async |code: &str, cookie: &str| {
        let path = format!("covers/{code}");
        site.ask("GET", &path, cookie, json!({})).await
    };
    let profile = site.ask("GET", "profile", &ada, json!({})).await.json();
    assert_eq!(profile["covers"], true);

    // Once it is here, nobody has to ask for it again.
    for _ in 0..2 {
        let found = cover("AMCE", &ada).await;
        assert_eq!((found.status, &*found.body), (200, COVER));
        assert_eq!(found.headers["content-type"], "image/jpeg");
        assert_eq!(found.headers["cache-control"], "private, max-age=604800");
        assert_eq!(found.headers["x-content-type-options"], "nosniff");
    }
    let paths = ["/ds/coverM/US/AMCE.jpg", "/ds/coverM/EN/AMCE.jpg"];
    assert_eq!(asked(), paths);
    for _ in 0..2 {
        assert_eq!(cover("FAKE", &ada).await.error().0, 404);
    }
    assert_eq!(asked().len(), 2, "it remembers that there is none");

    // Only for those who have the game.
    let bob = site.sign_up("bob").await;
    assert_eq!(cover("AMCE", &bob).await.error().0, 404);
    assert_eq!(cover("AMCE", "").await.error().0, 401);
    for code in ["ADAE", "tool", "..%2Fada"] {
        assert_eq!(cover(code, &ada).await.error().0, 404, "{code}");
    }
    assert!(asked().is_empty());

    // A site in trouble is left alone for a while. What is here still works.
    assert_eq!(cover("DOWE", &ada).await.error().0, 500);
    assert_eq!(cover("DOWE", &ada).await.error().0, 404);
    assert_eq!(asked().len(), 1);
    assert_eq!(cover("AMCE", &ada).await.status, 200);

    let without = Site::new();
    let ada = without.sign_up("ada").await;
    let token = without.add_device(&ada).await;
    let path = "/v2/saves/nds:AMCE-1/0";
    without.device(&token, "PUT", path, &upload(b"save")).await;
    let profile = without.ask("GET", "profile", &ada, json!({})).await;
    assert_eq!(profile.json()["covers"], false);
    let answer = without.ask("GET", "covers/AMCE", &ada, json!({})).await;
    assert_eq!(answer.error().0, 404);
}

/// A database of cheats: its name, and the code and the section of each game. All have the
/// same checksum.
fn database(name: &str, games: &[(&str, &[u8])]) -> Vec<u8> {
    let mut bytes = b"R4 CheatCode".to_vec();
    bytes.resize(0x10, 0);
    bytes.extend(name.as_bytes());
    bytes.resize(0x100, 0);
    let mut start = 0x100 + 16 * (games.len() + 1);
    for (code, section) in games {
        bytes.extend(code.as_bytes());
        bytes.extend(0x1A2B_3C4D_u32.to_le_bytes());
        bytes.extend((start as u64).to_le_bytes());
        start += section.len();
    }
    bytes.extend([0; 16]);
    games.iter().for_each(|(_, section)| bytes.extend(*section));
    bytes
}

/// A site with a file, at an address of this computer, and the parts it was asked for.
async fn file_site(file: Vec<u8>) -> (String, Arc<Mutex<Vec<String>>>) {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    let answer = move |headers: HeaderMap| async move {
        let range = headers["range"].to_str().unwrap().to_owned();
        let (start, end) = range[6..].split_once('-').unwrap();
        let (start, end): (usize, usize) = (start.parse().unwrap(), end.parse().unwrap());
        seen.lock().unwrap().push(range);
        let part = file[start..file.len().min(end + 1)].to_vec();
        (StatusCode::PARTIAL_CONTENT, part)
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, Router::new().fallback(answer)).await });
    (format!("http://{address}/usrcheat.dat"), asked)
}

impl Site {
    /// The status of an answer about cheats, and the section in it.
    async fn cheats(&self, token: &str, game: &str) -> (u16, Vec<u8>) {
        let path = format!("/v3/cheats/{game}");
        let answer = self.device(token, "GET", &path, b"").await;
        let section = match answer.status {
            200 => decompress(&answer.body).unwrap(),
            _ => answer.body,
        };
        (answer.status, section)
    }

    async fn send_database(&self, cookie: &str, file: &[u8]) -> Answer {
        let request = Request::builder()
            .method("PUT")
            .uri("/api/cheats")
            .header("x-conchiglia-page", "1")
            .header("cookie", cookie);
        let file = miniz_oxide::deflate::compress_to_vec_zlib(file, 1);
        self.send(request.body(file.into()).unwrap()).await
    }
}

const GAME: &str = "ABCE-1A2B3C4D";

#[tokio::test]
async fn gives_devices_the_cheats_of_their_games() {
    let file = database("Online (2021)", &[("ABCD", b"first"), ("ABCE", b"second")]);
    let (address, asked) = file_site(file).await;
    let asked = || std::mem::take(&mut *asked.lock().unwrap());
    let site = Site::with(|c| c.cheats = Some(address));
    let ada = site.sign_up("ada").await;
    let token = site.add_device(&ada).await;
    let about = async || {
        let profile = site.ask("GET", "profile", &ada, json!({})).await;
        profile.json()["cheats"].clone()
    };
    let unknown = json!({ "own": false, "name": "", "games": 0 });
    assert_eq!(about().await, unknown, "nothing is downloaded for this");

    // Only the parts that are needed, and only once.
    for _ in 0..2 {
        assert_eq!(site.cheats(&token, GAME).await, (200, b"second".into()));
    }
    assert_eq!(asked(), ["bytes=0-262143", "bytes=309-1048884"]);
    assert_eq!(site.cheats(&token, "ABCD-1A2B3C4D").await.1, b"first");
    assert_eq!(asked(), ["bytes=304-308"]);
    for none in ["ABCD-1A2B3C4E", "ABCF-1A2B3C4D", "abcd-1A2B3C4D", "index"] {
        assert_eq!(site.cheats(&token, none).await.0, 404, "{none}");
    }
    assert!(asked().is_empty());
    let known = json!({ "own": false, "name": "Online (2021)", "games": 2 });
    assert_eq!(about().await, known);
    assert_eq!(
        site.device("other", "GET", "/v3/cheats/A", b"")
            .await
            .status,
        401
    );
}

#[tokio::test]
async fn takes_the_cheats_of_a_user() {
    let (address, _) = file_site(database("Online", &[("ABCE", b"online")])).await;
    let site = Site::with(|c| c.cheats = Some(address));
    let ada = site.sign_up("ada").await;
    let bob = site.sign_up("bob").await;
    let token = site.add_device(&ada).await;
    let own = async |cookie: &str| {
        let profile = site.ask("GET", "profile", cookie, json!({})).await;
        profile.json()["cheats"]["own"].clone()
    };

    let mine = database("Mine\u{1}", &[("ABCE", b"mine")]);
    assert_eq!(site.send_database(&ada, &mine).await.status, 200);
    assert_eq!(site.cheats(&token, GAME).await, (200, b"mine".into()));
    assert_eq!(site.cheats(&token, "ABCD-1A2B3C4D").await.0, 404);
    assert_eq!(
        (own(&ada).await, own(&bob).await),
        (true.into(), false.into())
    );
    let profile = site.ask("GET", "profile", &ada, json!({})).await.json();
    assert_eq!(profile["cheats"]["name"], "Mine");

    // What is wrong leaves the one that was there.
    let mut large = mine.clone();
    large.resize(64 * 1024 * 1024 + 1, 0);
    for (file, error) in [
        (&large[..], (413, "cheats_large")),
        (&database("Empty", &[]), (400, "cheats")),
        (b"nonsense", (400, "cheats")),
        (b"", (400, "cheats")),
    ] {
        let refused = site.send_database(&ada, file).await.error();
        assert_eq!(refused, (error.0, error.1.to_owned()));
    }
    assert_eq!(site.send_database("", &mine).await.error().0, 401);
    assert_eq!(site.cheats(&token, GAME).await.1, b"mine");
    large.pop();
    assert_eq!(
        site.send_database(&ada, &large).await.status,
        200,
        "the most"
    );

    for _ in 0..2 {
        let removed = site.ask("DELETE", "cheats", &ada, json!({})).await;
        assert_eq!(removed.status, 200);
    }
    assert_eq!(site.cheats(&token, GAME).await, (200, b"online".into()));
}

#[tokio::test]
async fn says_when_there_is_no_database() {
    // One that is off, one that cannot be reached, and one that is something else.
    let (other, _) = file_site(b"<html>".to_vec()).await;
    for address in [None, Some("http://127.0.0.1:9/".to_owned()), Some(other)] {
        let is_off = address.is_none();
        let site = Site::with(|c| c.cheats = address);
        let ada = site.sign_up("ada").await;
        let token = site.add_device(&ada).await;
        assert_eq!(site.cheats(&token, GAME).await, (503, Vec::new()));
        let profile = site.ask("GET", "profile", &ada, json!({})).await.json();
        assert_eq!(profile["cheats"].is_null(), is_off);
    }
}

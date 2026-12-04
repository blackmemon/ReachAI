//! Test harness: a real server on a free port, a real PostgreSQL database and a mock provider API.
//! Set REACHAI_TEST_DATABASE_URL (a non-superuser, so row level security applies).

#![allow(clippy::type_complexity)] // the mock provider log is one tuple per request

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use backend::{App, ProviderUrls};
use bytes::Bytes;
use http_body_util::Full;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use serde_json::{json, Value};

pub struct Harness {
    pub app: App,
    pub base: String,
    pub mock_base: String,
    /// when true the mock provider rejects every key (simulates a revoked key)
    pub revoke: Arc<AtomicBool>,
    pub http: reqwest::Client,
    /// every request the mock provider received: (method, path, authorization header, body)
    pub log: Arc<std::sync::Mutex<Vec<(String, String, String, String)>>>,
    /// the mock payment provider reports "paid" when true
    pub paid: Arc<AtomicBool>,
    /// when true the mock rejects the first access token (to test renewing it)
    pub stale: Arc<AtomicBool>,
    /// TXT records the fake DNS returns, by name
    pub dns: Arc<std::sync::Mutex<std::collections::HashMap<String, Vec<String>>>>,
}

pub const MASTER_KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

pub fn unique_email(tag: &str) -> String {
    format!("{tag}-{}@example.com", uuid::Uuid::new_v4().simple())
}

async fn start_mock(
    revoke: Arc<AtomicBool>,
    log: Arc<std::sync::Mutex<Vec<(String, String, String, String)>>>,
    paid: Arc<AtomicBool>,
    stale: Arc<AtomicBool>,
) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((s, _)) = l.accept().await else {
                continue;
            };
            let (revoke, log, paid, stale) =
                (revoke.clone(), log.clone(), paid.clone(), stale.clone());
            tokio::spawn(async move {
                let svc = hyper::service::service_fn(move |req: Request<hyper::body::Incoming>| {
                    let (revoke, log, paid, stale) =
                        (revoke.clone(), log.clone(), paid.clone(), stale.clone());
                    async move {
                        use http_body_util::BodyExt;
                        let method = req.method().to_string();
                        let (parts, inbody) = req.into_parts();
                        let bytes = inbody
                            .collect()
                            .await
                            .map(|b| b.to_bytes())
                            .unwrap_or_default();
                        let body_text = String::from_utf8_lossy(&bytes).to_string();
                        let req = Request::from_parts(parts, ());
                        let auth = req
                            .headers()
                            .get("authorization")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("")
                            .to_string();
                        let xkey = req
                            .headers()
                            .get("x-api-key")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("")
                            .to_string();
                        let path = req.uri().path().to_string();
                        let good = !revoke.load(Ordering::SeqCst)
                            && (auth.contains("good") || xkey.contains("good") || basic_ok(&auth));
                        log.lock().unwrap().push((
                            method.clone(),
                            path.clone(),
                            auth.clone(),
                            body_text.clone(),
                        ));
                        let stale_token = stale.load(Ordering::SeqCst) && auth.contains("tok-good");
                        let mut extra_header: Option<(&str, &str)> = None;
                        let (st, body) = if path.ends_with("/token") {
                            if body_text.contains("grant_type=refresh_token") {
                                stale.store(false, Ordering::SeqCst);
                                (
                                    200,
                                    json!({"access_token": "tok-fresh-good", "expires_in": 3600}),
                                )
                            } else {
                                (
                                    200,
                                    json!({"access_token": "tok-good", "refresh_token": "ref", "expires_in": 3600}),
                                )
                            }
                        } else if method == "POST"
                            && good
                            && !stale_token
                            && path == "/v3/mail/send"
                        {
                            extra_header = Some(("x-message-id", "sg-1"));
                            (202, json!({}))
                        } else if method == "POST" && good && !stale_token && path == "/emails" {
                            (200, json!({"id": "re_1"}))
                        } else if method == "POST"
                            && good
                            && !stale_token
                            && path.starts_with("/v3/")
                            && path.ends_with("/messages")
                        {
                            (200, json!({"id": "<mg-1@test>", "message": "Queued"}))
                        } else if method == "POST"
                            && good
                            && !stale_token
                            && path == "/gmail/v1/users/me/messages/send"
                        {
                            (200, json!({"id": "gm_1"}))
                        } else if method == "POST"
                            && good
                            && !stale_token
                            && path == "/v1.0/me/sendMail"
                        {
                            (202, json!({}))
                        } else if method == "POST" && good && path == "/v1/messages" {
                            (
                                200,
                                json!({"content": [{"type": "text", "text": "Hello from the model"}], "usage": {"input_tokens": 12, "output_tokens": 7}}),
                            )
                        } else if method == "POST" && good && path == "/v1/chat/completions" {
                            (
                                200,
                                json!({"choices": [{"message": {"content": "Hello from the model"}}], "usage": {"prompt_tokens": 12, "completion_tokens": 7}}),
                            )
                        } else if method == "POST" && good && path == "/v1/checkout/sessions" {
                            (200, json!({"id": "cs_1", "url": "https://pay.test/cs_1"}))
                        } else if method == "GET" && good && path == "/v1/checkout/sessions/cs_1" {
                            (
                                200,
                                json!({"id": "cs_1", "payment_status": if paid.load(Ordering::SeqCst) { "paid" } else { "unpaid" }}),
                            )
                        } else if method == "POST" && good && path == "/call" {
                            (201, json!({"id": "call_1"}))
                        } else if method == "POST" && good && path == "/v2/create-phone-call" {
                            (201, json!({"call_id": "rc_1"}))
                        } else if method == "POST" && good && path == "/v2/users/me/meetings" {
                            (201, json!({"id": 1, "join_url": "https://zoom.test/j/1"}))
                        } else if stale_token {
                            (401, json!({"error": {"message": "Invalid Credentials"}}))
                        } else if path.ends_with("/userinfo") {
                            if auth.contains("tok-good") && !revoke.load(Ordering::SeqCst) {
                                (200, json!({"email": "boss@example.com"}))
                            } else {
                                (401, json!({"error": "bad token"}))
                            }
                        } else if good {
                            (
                                200,
                                json!({"id": "acct_1", "friendly_name": "Test account"}),
                            )
                        } else {
                            (
                                401,
                                json!({"error": {"message": "Invalid API key provided"}}),
                            )
                        };
                        let mut rb = Response::builder()
                            .status(st)
                            .header("content-type", "application/json");
                        if let Some((k, v)) = extra_header {
                            rb = rb.header(k, v);
                        }
                        Ok::<_, std::convert::Infallible>(
                            rb.body(Full::new(Bytes::from(body.to_string()))).unwrap(),
                        )
                    }
                });
                let _ = hyper::server::conn::http1::Builder::new()
                    .serve_connection(TokioIo::new(s), svc)
                    .await;
            });
        }
    });
    format!("http://{addr}")
}

fn basic_ok(h: &str) -> bool {
    // Basic auth header: "Basic base64(user:pass)". The mock accepts passwords that contain "good".
    h.strip_prefix("Basic ")
        .map(|b| {
            let dec: Vec<u8> = b64(b);
            String::from_utf8_lossy(&dec).contains("good")
        })
        .unwrap_or(false)
}

fn b64(s: &str) -> Vec<u8> {
    let t = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = vec![];
    let (mut buf, mut bits) = (0u32, 0);
    for c in s.bytes().filter(|c| *c != b'=') {
        let Some(v) = t.iter().position(|x| *x == c) else {
            continue;
        };
        buf = (buf << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    out
}

impl Harness {
    pub async fn new() -> Harness {
        let url = std::env::var("REACHAI_TEST_DATABASE_URL")
            .unwrap_or_else(|_| "postgres://reachai:reachai@127.0.0.1:5433/reachai".into());
        std::env::set_var("REACHAI_OAUTH_GOOGLE_CLIENT_ID", "test-client");
        std::env::set_var("REACHAI_OAUTH_GOOGLE_CLIENT_SECRET", "test-secret");
        std::env::set_var("REACHAI_OAUTH_ZOOM_CLIENT_ID", "test-zoom");
        std::env::set_var("REACHAI_OAUTH_ZOOM_CLIENT_SECRET", "test-zoom-secret");
        let pool = database::connect(&url, 10).await.unwrap();
        database::migrate(&pool).await.unwrap();
        let revoke = Arc::new(AtomicBool::new(false));
        let log = Arc::new(std::sync::Mutex::new(vec![]));
        let paid = Arc::new(AtomicBool::new(false));
        let stale = Arc::new(AtomicBool::new(false));
        let dns: Arc<std::sync::Mutex<std::collections::HashMap<String, Vec<String>>>> =
            Arc::new(std::sync::Mutex::new(Default::default()));
        let mock_base = start_mock(revoke.clone(), log.clone(), paid.clone(), stale.clone()).await;
        let mut urls = ProviderUrls::default();
        for p in [
            "sendgrid",
            "resend",
            "mailgun",
            "vapi",
            "retell",
            "anthropic",
            "openai",
            "twilio",
            "telnyx",
            "stripe",
        ] {
            urls.overrides.insert(p.into(), mock_base.clone());
        }
        for p in [
            "gmail",
            "google_calendar",
            "google_meet",
            "outlook",
            "outlook_calendar",
            "zoom",
        ] {
            urls.overrides.insert(p.into(), mock_base.clone());
            urls.overrides
                .insert(format!("{p}.token"), format!("{mock_base}/token"));
            urls.overrides
                .insert(format!("{p}.userinfo"), format!("{mock_base}/userinfo"));
        }
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let cfg = configs::Config {
            database_url: url,
            listen: String::new(),
            base_url: base.clone(),
            master_key_hex: MASTER_KEY.into(),
            storage_dir: String::new(),
            static_dir: std::env::temp_dir()
                .join("reachai-static-test")
                .to_string_lossy()
                .into(),
            secure_cookies: false,
            session_hours: 24,
            idle_minutes: 120,
        };
        let mut app = App::new(pool, cfg, urls).unwrap();
        let dns2 = dns.clone();
        app.txt = Arc::new(move |name: String| {
            let d = dns2.clone();
            Box::pin(async move { Ok(d.lock().unwrap().get(&name).cloned().unwrap_or_default()) })
        });
        tokio::spawn(gateway::serve(app.clone(), listener));
        Harness {
            app,
            base,
            mock_base,
            revoke,
            log,
            paid,
            stale,
            dns,
            http: reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .unwrap(),
        }
    }

    /// Sign up a new company. Returns a client that sends the command-line token.
    pub async fn signup(&self, tag: &str) -> User {
        let email = unique_email(tag);
        let r = self.http.post(format!("{}/api/auth/signup", self.base)).header("x-client", "cli")
            .json(&json!({"company": format!("Company {tag}"), "name": format!("Owner {tag}"), "email": email, "password": "correct horse battery"})).send().await.unwrap();
        assert_eq!(r.status(), 200, "{}", r.text().await.unwrap());
        let b: Value = r.json().await.unwrap();
        User {
            h: self.http.clone(),
            base: self.base.clone(),
            token: b["token"].as_str().unwrap().into(),
            email,
            id: b["user_id"].as_str().unwrap().into(),
        }
    }
}

pub struct User {
    pub h: reqwest::Client,
    pub base: String,
    pub token: String,
    pub email: String,
    pub id: String,
}

pub struct Out {
    pub status: u16,
    pub body: Value,
    pub raw: Vec<u8>,
}

impl User {
    pub async fn send(&self, method: &str, path: &str, body: Option<Value>) -> Out {
        let mut r = self
            .h
            .request(method.parse().unwrap(), format!("{}{}", self.base, path))
            .bearer_auth(&self.token);
        if let Some(b) = body {
            r = r.json(&b);
        }
        Self::finish(r.send().await.unwrap()).await
    }
    pub async fn get(&self, path: &str) -> Out {
        self.send("GET", path, None).await
    }
    pub async fn post(&self, path: &str, b: Value) -> Out {
        self.send("POST", path, Some(b)).await
    }
    pub async fn put(&self, path: &str, b: Value) -> Out {
        self.send("PUT", path, Some(b)).await
    }
    pub async fn delete(&self, path: &str) -> Out {
        self.send("DELETE", path, None).await
    }
    pub async fn upload(&self, path: &str, filename: &str, bytes: Vec<u8>) -> Out {
        Self::finish(
            self.h
                .post(format!("{}{}", self.base, path))
                .bearer_auth(&self.token)
                .header("x-filename", filename)
                .body(bytes)
                .send()
                .await
                .unwrap(),
        )
        .await
    }
    async fn finish(r: reqwest::Response) -> Out {
        let status = r.status().as_u16();
        let raw = r.bytes().await.unwrap().to_vec();
        let body = serde_json::from_slice(&raw).unwrap_or(Value::Null);
        Out { status, body, raw }
    }
    /// Add a user with a role (by role name) and return a client for them.
    pub async fn add_user(&self, harness: &Harness, role: &str, tag: &str) -> User {
        let roles = self.get("/api/roles").await;
        let rid = roles.body["roles"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == role)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
        let email = unique_email(tag);
        let inv = self
            .post(
                "/api/users",
                json!({"name": format!("{tag} user"), "email": email, "role_id": rid}),
            )
            .await;
        assert_eq!(inv.status, 201, "{:?}", inv.body);
        let r = harness.http.post(format!("{}/api/auth/accept-invite", harness.base)).header("x-client", "cli")
            .json(&json!({"email": email, "code": inv.body["invite_code"], "password": "another long password"})).send().await.unwrap();
        assert_eq!(r.status(), 200);
        let b: Value = r.json().await.unwrap();
        User {
            h: self.h.clone(),
            base: self.base.clone(),
            token: b["token"].as_str().unwrap().into(),
            email,
            id: b["user_id"].as_str().unwrap().into(),
        }
    }
    pub async fn make(&self, res: &str, body: Value) -> String {
        let o = self.post(&format!("/api/records/{res}"), body).await;
        assert_eq!(o.status, 201, "create {res}: {:?}", o.body);
        o.body["id"].as_str().unwrap().to_string()
    }
}

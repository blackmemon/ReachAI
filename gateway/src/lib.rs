//! The only HTTP entry point. No web framework: hyper plus the routing written here.
//! It reads the request, checks the session and CSRF token, calls `backend::App` and writes JSON.

use std::convert::Infallible;

use backend::{App, AppError, Ctx};
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Incoming;
use hyper::header::{HeaderValue, CONTENT_TYPE};
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use shared::{ExportRequest, Filter, ListQuery, SortKey};
use uuid::Uuid;

type Resp = Response<Full<Bytes>>;

const JSON_LIMIT: usize = 1024 * 1024;
const UPLOAD_LIMIT: usize = 26 * 1024 * 1024;

pub async fn serve(app: App, listener: tokio::net::TcpListener) {
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            continue;
        };
        let app = app.clone();
        tokio::spawn(async move {
            let svc = hyper::service::service_fn(move |req| {
                let app = app.clone();
                async move { Ok::<_, Infallible>(handle(app, req).await) }
            });
            let _ = hyper::server::conn::http1::Builder::new()
                .serve_connection(TokioIo::new(stream), svc)
                .await;
        });
    }
}

// ---------- request helpers ----------

struct Rq {
    method: Method,
    segs: Vec<String>,
    query: Vec<(String, String)>,
    headers: hyper::HeaderMap,
    body: Bytes,
}

impl Rq {
    fn q(&self, k: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(a, _)| a == k)
            .map(|(_, v)| v.as_str())
    }
    fn json<T: DeserializeOwned>(&self) -> Result<T, AppError> {
        serde_json::from_slice(&self.body)
            .map_err(|e| AppError::BadRequest(format!("The request body is not valid: {e}")))
    }
    fn header(&self, k: &str) -> Option<&str> {
        self.headers.get(k).and_then(|v| v.to_str().ok())
    }
    fn cookie(&self, name: &str) -> Option<String> {
        self.header("cookie")?
            .split(';')
            .filter_map(|p| p.trim().split_once('='))
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.to_string())
    }
}

fn uuid(s: &str) -> Result<Uuid, AppError> {
    s.parse()
        .map_err(|_| AppError::BadRequest("The id is not valid.".into()))
}

fn json_resp(status: u16, v: Value) -> Resp {
    let mut r = Response::new(Full::new(Bytes::from(v.to_string())));
    *r.status_mut() = StatusCode::from_u16(status).unwrap();
    r.headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    r
}

fn err_resp(e: AppError) -> Resp {
    if let AppError::Internal(d) = &e {
        tracing::error!("internal error: {d}");
    }
    json_resp(
        e.status(),
        json!({"error": e.to_string(), "code": e.code()}),
    )
}

fn security_headers(r: &mut Resp, secure: bool, api: bool) {
    let h = r.headers_mut();
    let mut set = |k: &'static str, v: &str| {
        h.insert(k, HeaderValue::from_str(v).unwrap());
    };
    set("x-content-type-options", "nosniff");
    set("referrer-policy", "no-referrer");
    set("x-frame-options", "DENY");
    set("content-security-policy", "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; style-src-attr 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'");
    if api {
        set("cache-control", "no-store");
    }
    if secure {
        set(
            "strict-transport-security",
            "max-age=31536000; includeSubDomains",
        );
    }
}

fn parse_list_query(rq: &Rq) -> Result<ListQuery, AppError> {
    let mut q = ListQuery {
        search: rq.q("search").unwrap_or("").to_string(),
        ..Default::default()
    };
    q.page = rq.q("page").and_then(|v| v.parse().ok()).unwrap_or(1);
    q.page_size = rq.q("page_size").and_then(|v| v.parse().ok()).unwrap_or(0);
    if let Some(s) = rq.q("sort") {
        for part in s.split(',').filter(|p| !p.is_empty()) {
            let (col, dir) = part.split_once(':').unwrap_or((part, "asc"));
            q.sort.push(SortKey {
                col: col.into(),
                desc: dir == "desc",
            });
        }
    }
    for (k, v) in &rq.query {
        if k == "filter" {
            let mut it = v.splitn(3, ':');
            let (Some(col), Some(op)) = (it.next(), it.next()) else {
                return Err(AppError::BadRequest(
                    "A filter looks like column:op:value.".into(),
                ));
            };
            q.filters.push(Filter {
                col: col.into(),
                op: op.into(),
                value: it.next().unwrap_or("").into(),
            });
        }
    }
    Ok(q)
}

fn session_cookie_name(secure: bool) -> &'static str {
    if secure {
        "__Host-reachai_session"
    } else {
        "reachai_session"
    }
}

fn set_cookie(token: &str, secure: bool, max_age: i64) -> String {
    format!(
        "{}={}; Path=/; HttpOnly; SameSite=Strict; Max-Age={}{}",
        session_cookie_name(secure),
        token,
        max_age,
        if secure { "; Secure" } else { "" }
    )
}

fn me_json(ctx: &Ctx) -> Value {
    json!({"user_id": ctx.user, "tenant": ctx.tenant, "name": ctx.name, "email": ctx.email, "role": ctx.role, "perms": ctx.perms, "csrf": ctx.csrf})
}

// ---------- entry ----------

async fn handle(app: App, req: Request<Incoming>) -> Resp {
    let secure = app.cfg.secure_cookies;
    let (parts, body) = req.into_parts();
    let path = parts.uri.path().to_string();
    let is_api = path.starts_with("/api/") || path == "/healthz" || path == "/readyz";
    let is_upload = path.ends_with("/import/upload");
    let limit = if is_upload { UPLOAD_LIMIT } else { JSON_LIMIT };
    let body = match Limited::new(body, limit).collect().await {
        Ok(b) => b.to_bytes(),
        Err(_) => {
            let mut r = err_resp(AppError::TooLarge("The request is too large.".into()));
            security_headers(&mut r, secure, true);
            return r;
        }
    };
    let rq = Rq {
        method: parts.method.clone(),
        segs: path
            .trim_matches('/')
            .split('/')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect(),
        query: parts
            .uri
            .query()
            .map(|q| {
                url::form_urlencoded::parse(q.as_bytes())
                    .into_owned()
                    .collect()
            })
            .unwrap_or_default(),
        headers: parts.headers,
        body,
    };
    let mut resp = if is_api {
        route(&app, &rq).await.unwrap_or_else(err_resp)
    } else {
        static_file(&app, &rq).await
    };
    security_headers(&mut resp, secure, is_api);
    resp
}

async fn auth(app: &App, rq: &Rq) -> Result<Ctx, AppError> {
    let secure = app.cfg.secure_cookies;
    let bearer = rq
        .header("authorization")
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.to_string());
    let (token, via_cookie) = match bearer {
        Some(t) => (t, false),
        None => (
            rq.cookie(session_cookie_name(secure))
                .ok_or(AppError::Unauthorized)?,
            true,
        ),
    };
    let ctx = app.session(&token).await?;
    // Browser sessions need the CSRF token on every change.
    if via_cookie
        && !matches!(rq.method, Method::GET | Method::HEAD)
        && rq.header("x-csrf-token") != Some(ctx.csrf.as_str())
    {
        return Err(AppError::Forbidden);
    }
    Ok(ctx)
}

fn ok(v: Value) -> Result<Resp, AppError> {
    Ok(json_resp(200, v))
}
fn to_val<T: serde::Serialize>(t: &T) -> Value {
    serde_json::to_value(t).unwrap_or(Value::Null)
}

fn file_resp(name: &str, ctype: &str, data: Vec<u8>) -> Resp {
    let mut r = Response::new(Full::new(Bytes::from(data)));
    let h = r.headers_mut();
    h.insert(CONTENT_TYPE, HeaderValue::from_str(ctype).unwrap());
    let safe: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || "-_. ".contains(*c))
        .collect();
    h.insert(
        "content-disposition",
        HeaderValue::from_str(&format!("attachment; filename=\"{safe}\"")).unwrap(),
    );
    r
}

async fn route(app: &App, rq: &Rq) -> Result<Resp, AppError> {
    let s: Vec<&str> = rq.segs.iter().map(|x| x.as_str()).collect();
    let m = &rq.method;
    let secure = app.cfg.secure_cookies;
    match (m, s.as_slice()) {
        (&Method::GET, ["healthz"]) => ok(json!({"ok": true})),
        (&Method::GET, ["readyz"]) => {
            sqlx_ping(app).await?;
            ok(json!({"ready": true}))
        }

        // ----- sign in -----
        (&Method::POST, ["api", "auth", "signup"]) => {
            let b: Value = rq.json()?;
            let g = |k: &str| b.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let sg = app
                .signup(&g("company"), &g("name"), &g("email"), &g("password"))
                .await?;
            session_resp(app, rq, sg, secure)
        }
        (&Method::POST, ["api", "auth", "login"]) => {
            let b: Value = rq.json()?;
            let g = |k: &str| b.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let sg = app.login(&g("email"), &g("password")).await?;
            session_resp(app, rq, sg, secure)
        }
        (&Method::POST, ["api", "auth", "accept-invite"]) => {
            let b: Value = rq.json()?;
            let g = |k: &str| b.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let sg = app
                .accept_invite(&g("email"), &g("code"), &g("password"))
                .await?;
            session_resp(app, rq, sg, secure)
        }
        (&Method::POST, ["api", "auth", "logout"]) => {
            let ctx = auth(app, rq).await?;
            let _ = ctx;
            let token = rq
                .header("authorization")
                .and_then(|v| v.strip_prefix("Bearer "))
                .map(|s| s.to_string())
                .or_else(|| rq.cookie(session_cookie_name(secure)))
                .unwrap_or_default();
            app.logout(&token).await?;
            let mut r = json_resp(200, json!({"ok": true}));
            r.headers_mut().insert(
                "set-cookie",
                HeaderValue::from_str(&set_cookie("", secure, 0)).unwrap(),
            );
            Ok(r)
        }
        (&Method::GET, ["api", "integrations", "oauth", "callback"]) => {
            let (state, code) = (rq.q("state").unwrap_or(""), rq.q("code").unwrap_or(""));
            let target = match app.integration_oauth_callback(state, code).await {
                Ok(acct) => format!(
                    "{}/?integration=connected&account={}",
                    app.cfg.base_url.trim_end_matches('/'),
                    url::form_urlencoded::byte_serialize(acct.as_bytes()).collect::<String>()
                ),
                Err(e) => format!(
                    "{}/?integration=error&message={}",
                    app.cfg.base_url.trim_end_matches('/'),
                    url::form_urlencoded::byte_serialize(e.to_string().as_bytes())
                        .collect::<String>()
                ),
            };
            let mut r = Response::new(Full::new(Bytes::new()));
            *r.status_mut() = StatusCode::FOUND;
            r.headers_mut()
                .insert("location", HeaderValue::from_str(&target).unwrap());
            Ok(r)
        }
        _ => {
            let ctx = auth(app, rq).await?;
            route_authed(app, rq, &ctx, &s).await
        }
    }
}

async fn sqlx_ping(app: &App) -> Result<(), AppError> {
    app.ping().await
}

fn session_resp(
    app: &App,
    rq: &Rq,
    sg: backend::auth::Signed,
    secure: bool,
) -> Result<Resp, AppError> {
    let mut body = me_json(&sg.ctx);
    // Only the command line gets the token in the body. Browsers get an HttpOnly cookie.
    let cli = rq.header("x-client") == Some("cli");
    if cli {
        body["token"] = json!(sg.token);
    }
    let mut r = json_resp(200, body);
    if !cli {
        r.headers_mut().insert(
            "set-cookie",
            HeaderValue::from_str(&set_cookie(&sg.token, secure, app.cfg.session_hours * 3600))
                .unwrap(),
        );
    }
    Ok(r)
}

async fn route_authed(app: &App, rq: &Rq, ctx: &Ctx, s: &[&str]) -> Result<Resp, AppError> {
    let m = &rq.method;
    match (m, s) {
        (&Method::GET, ["api", "me"]) => ok(me_json(ctx)),
        (&Method::POST, ["api", "auth", "password"]) => {
            let b: Value = rq.json()?;
            let g = |k: &str| b.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            app.change_password(ctx, &g("current"), &g("new")).await?;
            ok(json!({"ok": true}))
        }
        (&Method::GET, ["api", "meta"]) => ok(json!({
            "resources": shared::RESOURCES.iter().filter(|r| ctx.can(r.perm, "view")).collect::<Vec<_>>(),
            "nav": shared::registry::NAV, "research_tabs": shared::registry::RESEARCH_TABS,
        })),
        (&Method::GET, ["api", "dashboard"]) => ok(app.dashboard(ctx).await?),

        // ----- records -----
        (&Method::GET, ["api", "records", res]) => {
            ok(to_val(&app.list(ctx, res, &parse_list_query(rq)?).await?))
        }
        (&Method::POST, ["api", "records", res, "query"]) => {
            ok(to_val(&app.list(ctx, res, &rq.json::<ListQuery>()?).await?))
        }
        (&Method::POST, ["api", "records", res]) => {
            let d: serde_json::Map<String, Value> = rq.json()?;
            Ok(json_resp(201, to_val(&app.create(ctx, res, &d).await?)))
        }
        (&Method::POST, ["api", "records", res, "delete"]) => {
            let b: Value = rq.json()?;
            let ids: Vec<Uuid> = b
                .get("ids")
                .and_then(|v| v.as_array())
                .ok_or_else(|| AppError::BadRequest("Send {\"ids\": [...]}".into()))?
                .iter()
                .map(|v| uuid(v.as_str().unwrap_or("")))
                .collect::<Result<_, _>>()?;
            ok(json!({"deleted": app.delete(ctx, res, &ids).await?}))
        }
        (&Method::GET, ["api", "lists", id, "members"]) => {
            ok(json!(app.list_members(ctx, uuid(id)?).await?))
        }
        (&Method::POST, ["api", "lists", "members"]) => {
            let b: Value = rq.json()?;
            let ids = |key: &str| -> Result<Vec<Uuid>, AppError> {
                b.get(key)
                    .and_then(Value::as_array)
                    .ok_or_else(|| AppError::BadRequest(format!("Send an array in '{key}'.")))?
                    .iter()
                    .map(|v| uuid(v.as_str().unwrap_or("")))
                    .collect()
            };
            let resource = b
                .get("resource")
                .and_then(Value::as_str)
                .ok_or_else(|| AppError::BadRequest("Send a resource.".into()))?;
            let added = app
                .add_records_to_lists(ctx, &ids("list_ids")?, resource, &ids("record_ids")?)
                .await?;
            ok(json!({"added": added}))
        }
        (&Method::GET, ["api", "records", res, "import", "template"]) => Ok(file_resp(
            &format!("{res}-template.csv"),
            "text/csv",
            app.import_template(res)?,
        )),
        (&Method::POST, ["api", "records", res, "import", "upload"]) => {
            let name = rq.header("x-filename").unwrap_or("upload.csv").to_string();
            ok(to_val(
                &app.import_upload(ctx, res, &name, rq.body.to_vec()).await?,
            ))
        }
        (&Method::POST, ["api", "records", res, "export"]) => {
            let mut b: ExportRequest = rq.json()?;
            b.query.page = 1;
            Ok(json_resp(
                202,
                to_val(&app.export_start(ctx, res, b).await?),
            ))
        }
        (&Method::GET, ["api", "records", res, id]) => {
            ok(to_val(&app.get(ctx, res, uuid(id)?).await?))
        }
        (&Method::PUT, ["api", "records", res, id]) => {
            let b: Value = rq.json()?;
            let data = b
                .get("data")
                .and_then(|v| v.as_object())
                .cloned()
                .ok_or_else(|| {
                    AppError::BadRequest("Send {\"data\": {...}, \"row_version\": n}".into())
                })?;
            let ver = b
                .get("row_version")
                .and_then(|v| v.as_i64())
                .ok_or_else(|| AppError::BadRequest("row_version is required.".into()))?
                as i32;
            ok(to_val(&app.update(ctx, res, uuid(id)?, &data, ver).await?))
        }
        (&Method::DELETE, ["api", "records", res, id]) => {
            ok(json!({"deleted": app.delete(ctx, res, &[uuid(id)?]).await?}))
        }

        // ----- imports and exports -----
        (&Method::POST, ["api", "imports", id, "check"]) => ok(to_val(
            &app.import_check(ctx, uuid(id)?, &rq.json()?).await?,
        )),
        (&Method::POST, ["api", "imports", id, "preview"]) => {
            let b: Value = rq.json()?;
            let mapping: Vec<Option<String>> = serde_json::from_value(b["mapping"].clone())
                .map_err(|_| AppError::BadRequest("Send {\"mapping\": [...]}".into()))?;
            ok(app.import_preview(ctx, uuid(id)?, &mapping, 10).await?)
        }
        (&Method::POST, ["api", "imports", id, "run"]) => Ok(json_resp(
            202,
            to_val(&app.import_run(ctx, uuid(id)?, rq.json()?).await?),
        )),
        (&Method::GET, ["api", "jobs", id]) => ok(to_val(&app.job_status(ctx, uuid(id)?).await?)),
        (&Method::GET, ["api", "jobs", id, "file"]) => {
            let (n, t, d) = app.job_file(ctx, uuid(id)?).await?;
            Ok(file_resp(&n, &t, d))
        }

        // ----- settings, assistant, users, roles -----
        (&Method::GET, ["api", "settings", sec]) => ok(app.setting_get(ctx, sec).await?),
        (&Method::PUT, ["api", "settings", sec]) => {
            ok(app.setting_put(ctx, sec, rq.json()?).await?)
        }
        (&Method::GET, ["api", "assistant", "prompt"]) => ok(app.prompt_get(ctx).await?),
        (&Method::PUT, ["api", "assistant", "prompt"]) => {
            let b: Value = rq.json()?;
            ok(app
                .prompt_set(ctx, b.get("prompt").and_then(|v| v.as_str()).unwrap_or(""))
                .await?)
        }
        (&Method::DELETE, ["api", "assistant", "prompt"]) => ok(app.prompt_reset(ctx).await?),
        (&Method::GET, ["api", "assistant", "usage"]) => ok(app.usage_list(ctx).await?),
        (&Method::GET, ["api", "users"]) => ok(app.users_list(ctx).await?),
        (&Method::POST, ["api", "users"]) => {
            let b: Value = rq.json()?;
            let g = |k: &str| b.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let code = app
                .invite_user(ctx, &g("name"), &g("email"), uuid(&g("role_id"))?)
                .await?;
            Ok(json_resp(
                201,
                json!({"invite_code": code, "note": "Give this code to the user. It is shown only once and works for 7 days."}),
            ))
        }
        (&Method::POST, ["api", "users", id, "resend-invite"]) => {
            let code = app.resend_invite(ctx, uuid(id)?).await?;
            Ok(json_resp(
                200,
                json!({"invite_code": code, "note": "Give this code to the user. It is shown only once and works for 7 days."}),
            ))
        }
        (&Method::PATCH, ["api", "users", id]) => {
            let b: Value = rq.json()?;
            let role = match b.get("role_id").and_then(|v| v.as_str()) {
                Some(r) => Some(uuid(r)?),
                None => None,
            };
            app.user_update(
                ctx,
                uuid(id)?,
                role,
                b.get("active").and_then(|v| v.as_bool()),
            )
            .await?;
            ok(json!({"ok": true}))
        }
        (&Method::GET, ["api", "roles"]) => ok(app.roles_list(ctx).await?),
        (&Method::POST, ["api", "roles"]) | (&Method::PUT, ["api", "roles", _]) => {
            let b: Value = rq.json()?;
            let id = if let ["api", "roles", id] = s {
                Some(uuid(id)?)
            } else {
                None
            };
            let perms = serde_json::from_value(b.get("perms").cloned().unwrap_or(json!({})))
                .map_err(|_| AppError::BadRequest("The permissions are not valid.".into()))?;
            let rid = app
                .role_save(
                    ctx,
                    id,
                    b.get("name").and_then(|v| v.as_str()).unwrap_or(""),
                    &perms,
                )
                .await?;
            ok(json!({"id": rid}))
        }
        (&Method::DELETE, ["api", "roles", id]) => {
            app.role_delete(ctx, uuid(id)?).await?;
            ok(json!({"ok": true}))
        }

        // ----- integrations -----
        // ----- working features -----
        (&Method::POST, ["api", "emails", id, "send"]) => {
            ok(app.email_record_send(ctx, uuid(id)?).await?)
        }
        (&Method::POST, ["api", "assistant", "chat"]) => {
            let b: Value = rq.json()?;
            ok(app
                .assistant_chat(ctx, b.get("message").and_then(|v| v.as_str()).unwrap_or(""))
                .await?)
        }
        (&Method::GET, ["api", "assistant", "history"]) => ok(app.assistant_history(ctx).await?),
        (&Method::DELETE, ["api", "assistant", "history"]) => {
            app.assistant_clear(ctx).await?;
            ok(json!({"ok": true}))
        }
        (&Method::GET, ["api", "sequences", id, "steps"]) => {
            ok(app.steps_list(ctx, uuid(id)?).await?)
        }
        (&Method::PUT, ["api", "sequences", id, "steps"]) => {
            let b: Value = rq.json()?;
            ok(app
                .steps_save(
                    ctx,
                    uuid(id)?,
                    b.get("steps")
                        .and_then(|v| v.as_array())
                        .map(|a| a.as_slice())
                        .unwrap_or(&[]),
                )
                .await?)
        }
        (&Method::POST, ["api", "sequences", id, "enroll"]) => {
            let b: Value = rq.json()?;
            let mut people: Vec<Uuid> = match b.get("people").and_then(|v| v.as_array()) {
                Some(a) => a
                    .iter()
                    .map(|v| uuid(v.as_str().unwrap_or("")))
                    .collect::<Result<_, _>>()?,
                None => vec![],
            };
            let mut not_found: Vec<String> = vec![];
            if let Some(em) = b.get("emails").and_then(|v| v.as_array()) {
                let list: Vec<String> = em
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                let (ids, missing) = app.people_by_email(ctx, &list).await?;
                people.extend(ids);
                not_found = missing;
            }
            if people.is_empty() && not_found.is_empty() {
                return Err(AppError::BadRequest(
                    "Send {\"people\": [...]} or {\"emails\": [...]}".into(),
                ));
            }
            let mut out = app.sequence_enroll(ctx, uuid(id)?, &people).await?;
            if !not_found.is_empty() {
                if let Some(sk) = out.get_mut("skipped").and_then(|v| v.as_array_mut()) {
                    for e in &not_found {
                        sk.push(
                            json!({"person": e, "reason": "No person with this email address"}),
                        );
                    }
                }
            }
            ok(out)
        }
        (&Method::GET, ["api", "sequences", id, "enrollments"]) => {
            ok(app.enrollments_list(ctx, uuid(id)?).await?)
        }
        (&Method::POST, ["api", "people", id, "replied"]) => {
            ok(json!({"stopped": app.sequence_mark_replied(ctx, uuid(id)?).await?}))
        }
        (&Method::POST, ["api", "people", id, "call"]) => {
            Ok(json_resp(201, app.call_start(ctx, uuid(id)?).await?))
        }
        (&Method::POST, ["api", "domains", id, "check"]) => {
            ok(app.domain_check(ctx, uuid(id)?).await?)
        }
        (&Method::GET, ["api", "contracts", id, "milestones"]) => {
            ok(app.milestones_list(ctx, uuid(id)?).await?)
        }
        (&Method::POST, ["api", "contracts", id, "milestones"]) => {
            let b: Value = rq.json()?;
            let mid = app
                .milestone_add(
                    ctx,
                    uuid(id)?,
                    b.get("title").and_then(|v| v.as_str()).unwrap_or(""),
                    b.get("amount_cents").and_then(|v| v.as_i64()).unwrap_or(0),
                    b.get("due").and_then(|v| v.as_str()),
                )
                .await?;
            Ok(json_resp(201, json!({"id": mid})))
        }
        (&Method::DELETE, ["api", "milestones", id]) => {
            app.milestone_delete(ctx, uuid(id)?).await?;
            ok(json!({"ok": true}))
        }
        (&Method::POST, ["api", "milestones", id, "payment-link"]) => {
            ok(app.milestone_payment_link(ctx, uuid(id)?).await?)
        }
        (&Method::POST, ["api", "milestones", id, "refresh"]) => {
            ok(app.milestone_refresh(ctx, uuid(id)?).await?)
        }
        (&Method::POST, ["api", "meetings", "create"]) => {
            let b: Value = rq.json()?;
            let g = |k: &str| b.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            Ok(json_resp(
                201,
                app.meeting_create(
                    ctx,
                    &g("topic"),
                    &g("with"),
                    &g("date"),
                    &g("time"),
                    b.get("minutes").and_then(|v| v.as_i64()).unwrap_or(30),
                )
                .await?,
            ))
        }

        (&Method::GET, ["api", "integrations"]) => ok(to_val(&app.integrations_list(ctx).await?)),
        (&Method::GET, ["api", "integrations", "summary"]) => {
            ok(app.integration_summary(ctx).await?)
        }
        (&Method::GET, ["api", "integrations", k]) => {
            let all = app.integrations_list(ctx).await?;
            ok(to_val(all.iter().find(|i| i.key == *k).ok_or_else(
                || AppError::NotFound("Unknown integration.".into()),
            )?))
        }
        (&Method::POST, ["api", "integrations", k, "connect"]) => {
            let b: Value = rq.json()?;
            let creds = b
                .get("credentials")
                .and_then(|v| v.as_object())
                .cloned()
                .unwrap_or_default();
            ok(app
                .integration_connect(
                    ctx,
                    k,
                    b.get("provider").and_then(|v| v.as_str()).unwrap_or(""),
                    &creds,
                )
                .await?)
        }
        (&Method::POST, ["api", "integrations", k, "test"]) => {
            ok(app.integration_test(ctx, k).await?)
        }
        (&Method::POST, ["api", "integrations", k, "disconnect"]) => {
            ok(app.integration_disconnect(ctx, k).await?)
        }
        (&Method::PUT, ["api", "integrations", k, "config"]) => {
            let b: Value = rq.json()?;
            app.integration_set_config(
                ctx,
                k,
                b.get("config")
                    .and_then(|v| v.as_object())
                    .unwrap_or(&Default::default()),
            )
            .await?;
            ok(json!({"ok": true}))
        }
        _ => Err(AppError::NotFound("This address does not exist.".into())),
    }
}

// ---------- static files ----------

fn mime(p: &str) -> &'static str {
    match p.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "json" => "application/json",
        "woff2" => "font/woff2",
        "css" => "text/css",
        _ => "application/octet-stream",
    }
}

/// Public bundle: `<static>/public`. Signed-in bundle: `<static>/app`, only with a valid session.
async fn static_file(app: &App, rq: &Rq) -> Resp {
    if rq.method != Method::GET {
        return err_resp(AppError::NotFound("Not found.".into()));
    }
    let protected = rq.segs.first().map(|s| s == "app").unwrap_or(false);
    if protected && auth(app, rq).await.is_err() {
        // a person who opens the app address without being signed in goes to the sign-in page
        let html = rq
            .headers
            .get("accept")
            .and_then(|v| v.to_str().ok())
            .map(|v| v.contains("text/html"))
            .unwrap_or(false);
        if html {
            let mut r = Response::new(Full::new(Bytes::new()));
            *r.status_mut() = StatusCode::FOUND;
            r.headers_mut()
                .insert("location", HeaderValue::from_static("/"));
            return r;
        }
        return err_resp(AppError::Unauthorized);
    }
    let rel: Vec<&str> = if protected {
        rq.segs[1..].iter().map(|s| s.as_str()).collect()
    } else {
        rq.segs.iter().map(|s| s.as_str()).collect()
    };
    if rel
        .iter()
        .any(|p| p.contains("..") || p.contains('\\') || p.starts_with('.'))
    {
        return err_resp(AppError::NotFound("Not found.".into()));
    }
    let base =
        std::path::Path::new(&app.cfg.static_dir).join(if protected { "app" } else { "public" });
    let mut file = base.clone();
    for p in &rel {
        file.push(p);
    }
    if rel.is_empty() || file.is_dir() {
        file.push("index.html");
    }
    match tokio::fs::read(&file).await {
        Ok(data) => {
            let mut r = Response::new(Full::new(Bytes::from(data)));
            let name = file.to_string_lossy().to_string();
            r.headers_mut()
                .insert(CONTENT_TYPE, HeaderValue::from_static(mime(&name)));
            // hashed files are cached for a year, the loader is always checked again
            let hashed = name
                .rsplit('/')
                .next()
                .map(|f| f.contains('-') && (f.ends_with(".wasm") || f.ends_with(".js")))
                .unwrap_or(false);
            r.headers_mut().insert(
                "cache-control",
                HeaderValue::from_static(if hashed && !protected {
                    "public, max-age=31536000, immutable"
                } else if protected {
                    "private, no-cache"
                } else {
                    "no-cache"
                }),
            );
            r
        }
        Err(_) => err_resp(AppError::NotFound("Not found.".into())),
    }
}

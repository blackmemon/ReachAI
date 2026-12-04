use serde_json::json;
use tests::*;

#[tokio::test]
async fn signup_login_me_logout() {
    let h = Harness::new().await;
    let u = h.signup("auth1").await;
    let me = u.get("/api/me").await;
    assert_eq!(me.status, 200);
    assert_eq!(me.body["role"], "Owner");
    // wrong password and unknown email give the same answer
    let a = h
        .http
        .post(format!("{}/api/auth/login", h.base))
        .json(&json!({"email": u.email, "password": "wrong password!!"}))
        .send()
        .await
        .unwrap();
    let b = h
        .http
        .post(format!("{}/api/auth/login", h.base))
        .json(&json!({"email": "nobody@example.com", "password": "wrong password!!"}))
        .send()
        .await
        .unwrap();
    assert_eq!(a.status(), 401);
    assert_eq!(b.status(), 401);
    assert_eq!(a.text().await.unwrap(), b.text().await.unwrap());
    // logout ends the session on the server
    assert_eq!(u.post("/api/auth/logout", json!({})).await.status, 200);
    assert_eq!(u.get("/api/me").await.status, 401);
}

#[tokio::test]
async fn weak_password_duplicate_email_and_bad_input() {
    let h = Harness::new().await;
    let post = |b: serde_json::Value| {
        let h = &h;
        async move {
            h.http
                .post(format!("{}/api/auth/signup", h.base))
                .json(&b)
                .send()
                .await
                .unwrap()
        }
    };
    assert_eq!(
        post(json!({"company": "A", "name": "B", "email": "x@y.co", "password": "short"}))
            .await
            .status(),
        400
    );
    assert_eq!(
        post(json!({"company": "", "name": "B", "email": "x@y.co", "password": "long enough pw"}))
            .await
            .status(),
        400
    );
    assert_eq!(post(json!({"company": "A", "name": "B", "email": "not-an-email", "password": "long enough pw"})).await.status(), 400);
    let u = h.signup("dup").await;
    assert_eq!(post(json!({"company": "A", "name": "B", "email": u.email.to_uppercase(), "password": "long enough pw"})).await.status(), 409);
    assert_eq!(
        h.http
            .post(format!("{}/api/auth/login", h.base))
            .body("{bad json")
            .send()
            .await
            .unwrap()
            .status(),
        400
    );
}

#[tokio::test]
async fn account_locks_after_five_wrong_passwords() {
    let h = Harness::new().await;
    let u = h.signup("lock").await;
    for _ in 0..5 {
        let r = h
            .http
            .post(format!("{}/api/auth/login", h.base))
            .json(&json!({"email": u.email, "password": "wrong password!!"}))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 401);
    }
    // now even the right password is refused for a while, with the same generic answer
    let r = h
        .http
        .post(format!("{}/api/auth/login", h.base))
        .json(&json!({"email": u.email, "password": "correct horse battery"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
    assert_eq!(
        r.json::<serde_json::Value>().await.unwrap()["error"],
        "Wrong email or password."
    );
}

#[tokio::test]
async fn session_expires_after_24_hours_and_when_idle() {
    let h = Harness::new().await;
    let u = h.signup("exp").await;
    assert_eq!(u.get("/api/me").await.status, 200);
    sqlx::query(
        "update auth_sessions set expires_at = now() - interval '1 minute' where user_id = $1",
    )
    .bind(u.id.parse::<uuid::Uuid>().unwrap())
    .execute(&h.app.pool)
    .await
    .unwrap();
    assert_eq!(u.get("/api/me").await.status, 401);
    let u2 = h.signup("idle").await;
    sqlx::query(
        "update auth_sessions set last_seen = now() - interval '3 hours' where user_id = $1",
    )
    .bind(u2.id.parse::<uuid::Uuid>().unwrap())
    .execute(&h.app.pool)
    .await
    .unwrap();
    assert_eq!(u2.get("/api/me").await.status, 401);
}

#[tokio::test]
async fn browser_cookie_session_needs_csrf_token_and_is_httponly() {
    let h = Harness::new().await;
    let u = h.signup("csrf").await;
    let r = h
        .http
        .post(format!("{}/api/auth/login", h.base))
        .json(&json!({"email": u.email, "password": "correct horse battery"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let cookie = r
        .headers()
        .get("set-cookie")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"));
    let body: serde_json::Value = r.json().await.unwrap();
    assert!(
        body.get("token").is_none(),
        "browser login must not return the token in the body"
    );
    let c = cookie.split(';').next().unwrap().to_string();
    // reading works with the cookie alone
    assert_eq!(
        h.http
            .get(format!("{}/api/me", h.base))
            .header("cookie", &c)
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    // changing data without the CSRF token is refused
    let no = h
        .http
        .post(format!("{}/api/records/tasks", h.base))
        .header("cookie", &c)
        .json(&json!({"task": "x"}))
        .send()
        .await
        .unwrap();
    assert_eq!(no.status(), 403);
    let yes = h
        .http
        .post(format!("{}/api/records/tasks", h.base))
        .header("cookie", &c)
        .header("x-csrf-token", body["csrf"].as_str().unwrap())
        .json(&json!({"task": "x"}))
        .send()
        .await
        .unwrap();
    assert_eq!(yes.status(), 201);
}

#[tokio::test]
async fn unauthenticated_requests_are_refused_and_headers_are_set() {
    let h = Harness::new().await;
    for p in [
        "/api/me",
        "/api/records/people",
        "/api/integrations",
        "/api/settings/company",
        "/api/dashboard",
    ] {
        assert_eq!(
            h.http
                .get(format!("{}{p}", h.base))
                .send()
                .await
                .unwrap()
                .status(),
            401,
            "{p}"
        );
    }
    let r = h
        .http
        .get(format!("{}/healthz", h.base))
        .send()
        .await
        .unwrap();
    assert_eq!(r.headers()["x-content-type-options"], "nosniff");
    assert!(r.headers()["content-security-policy"]
        .to_str()
        .unwrap()
        .contains("frame-ancestors 'none'"));
    assert_eq!(r.headers()["cache-control"], "no-store");
    assert_eq!(
        h.http
            .get(format!("{}/readyz", h.base))
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    // the signed-in app files need a session, and paths cannot climb out of the folder
    assert_eq!(
        h.http
            .get(format!("{}/app/index.html", h.base))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    // a browser (asks for HTML) that is not signed in is sent to the sign-in page instead of seeing an error
    let r = h
        .http
        .get(format!("{}/app/", h.base))
        .header("accept", "text/html")
        .send()
        .await
        .unwrap();
    assert_eq!(
        r.status(),
        302,
        "a browser visit of /app/ without a session is sent on"
    );
    assert_eq!(r.headers()["location"], "/");
    assert_eq!(
        h.http
            .get(format!("{}/..%2f..%2fetc/passwd", h.base))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
}

#[tokio::test]
async fn invited_user_inherits_role_and_deactivation_ends_sessions() {
    let h = Harness::new().await;
    let owner = h.signup("inv").await;
    let viewer = owner.add_user(&h, "Viewer", "v").await;
    assert_eq!(viewer.get("/api/me").await.body["role"], "Viewer");
    assert_eq!(
        viewer
            .post("/api/records/tasks", json!({"task": "x"}))
            .await
            .status,
        403
    );
    // invite code works once only
    let users = owner.get("/api/users").await;
    let id = users
        .body
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["email"] == viewer.email)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        owner
            .send(
                "PATCH",
                &format!("/api/users/{id}"),
                Some(json!({"active": false}))
            )
            .await
            .status,
        200
    );
    assert_eq!(viewer.get("/api/me").await.status, 401);
    let r = h
        .http
        .post(format!("{}/api/auth/login", h.base))
        .json(&json!({"email": viewer.email, "password": "another long password"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
}

#[tokio::test]
async fn resend_invite_replaces_the_code_and_respects_roles() {
    let h = Harness::new().await;
    let owner = h.signup("resend").await;
    let roles = owner.get("/api/roles").await;
    let viewer_role = roles.body["roles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == "Viewer")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let email = format!("pending.{stamp}@example.com");
    let email = email.as_str();
    let inv = owner
        .post(
            "/api/users",
            json!({"name": "Pending Person", "email": email, "role_id": viewer_role}),
        )
        .await;
    assert_eq!(inv.status, 201);
    let old_code = inv.body["invite_code"].as_str().unwrap().to_string();
    let users = owner.get("/api/users").await;
    let me = users
        .body
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["email"] == email)
        .unwrap()
        .clone();
    assert_eq!(me["invite"], "Invited");
    let id = me["id"].as_str().unwrap();
    let re = owner
        .post(&format!("/api/users/{id}/resend-invite"), json!({}))
        .await;
    assert_eq!(re.status, 200);
    let new_code = re.body["invite_code"].as_str().unwrap().to_string();
    assert_ne!(old_code, new_code);
    let accept = |code: String| {
        let h = &h;
        async move {
            h.http
                .post(format!("{}/api/auth/accept-invite", h.base))
                .json(
                    &json!({"email": email, "code": code, "password": "a long enough password 1"}),
                )
                .send()
                .await
                .unwrap()
                .status()
        }
    };
    assert_eq!(
        accept(old_code).await,
        400,
        "the old code must stop working"
    );
    assert_eq!(accept(new_code).await, 200);
    // already accepted: nothing to resend; and a Viewer may not resend at all
    assert_eq!(
        owner
            .post(&format!("/api/users/{id}/resend-invite"), json!({}))
            .await
            .status,
        400
    );
    let viewer = owner.add_user(&h, "Viewer", "w").await;
    assert_eq!(
        viewer
            .post(&format!("/api/users/{id}/resend-invite"), json!({}))
            .await
            .status,
        403
    );
}

#[tokio::test]
async fn notification_data_grid_and_start_page_settings_are_saved_per_user() {
    let h = Harness::new().await;
    let owner = h.signup("prefs").await;
    let viewer = owner.add_user(&h, "Viewer", "p").await;
    let prefs = json!({"replies_app": false, "replies_email": true, "system_app": true});
    assert_eq!(
        owner
            .send("PUT", "/api/settings/notif", Some(prefs.clone()))
            .await
            .status,
        200
    );
    assert_eq!(owner.get("/api/settings/notif").await.body, prefs);
    // another person of the same company has their own, still empty
    assert_eq!(viewer.get("/api/settings/notif").await.body, json!({}));
    // start page (profile) and data grid are also per person and a Viewer may save their own
    let start = json!({"name": "V", "startPage": "people"});
    assert_eq!(
        viewer
            .send("PUT", "/api/settings/profile", Some(start.clone()))
            .await
            .status,
        200
    );
    assert_eq!(viewer.get("/api/settings/profile").await.body, start);
    let grid = json!({"density": "Compact", "rowHeight": "48", "pageSize": "50", "cols_people": "company,-industry"});
    assert_eq!(
        viewer
            .send("PUT", "/api/settings/grid", Some(grid.clone()))
            .await
            .status,
        200
    );
    assert_eq!(viewer.get("/api/settings/grid").await.body, grid);
    assert_eq!(owner.get("/api/settings/grid").await.body, json!({}));
}

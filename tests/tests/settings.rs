use serde_json::json;
use tests::*;

#[tokio::test]
async fn company_details_are_saved_and_checked() {
    let h = Harness::new().await;
    let u = h.signup("set1").await;
    assert_eq!(
        u.put("/api/settings/company", json!({"name": ""}))
            .await
            .body["error"],
        "Enter the company name."
    );
    assert_eq!(
        u.put(
            "/api/settings/company",
            json!({"name": "Acme", "website": "not a site"})
        )
        .await
        .body["error"],
        "Enter a valid website, for example example.com."
    );
    assert_eq!(
        u.put(
            "/api/settings/company",
            json!({"name": "Acme", "website": "https://acme.com/x", "industry": "SaaS"})
        )
        .await
        .status,
        200
    );
    assert_eq!(
        u.get("/api/settings/company").await.body["industry"],
        "SaaS"
    );
    assert_eq!(u.get("/api/settings/bogus").await.status, 404);
}

#[tokio::test]
async fn assistant_prompt_default_edit_validate_reset() {
    let h = Harness::new().await;
    let u = h.signup("set2").await;
    let p = u.get("/api/assistant/prompt").await.body;
    assert_eq!(p["isDefault"], true);
    assert!(p["effective"]
        .as_str()
        .unwrap()
        .starts_with("You are the ReachAI Assistant."));
    assert_eq!(
        u.put("/api/assistant/prompt", json!({"prompt": "too short"}))
            .await
            .status,
        400
    );
    assert_eq!(
        u.put(
            "/api/assistant/prompt",
            json!({"prompt": "x".repeat(20_001)})
        )
        .await
        .status,
        400
    );
    let saved = u
        .put(
            "/api/assistant/prompt",
            json!({"prompt": "You are a careful sales assistant. Keep answers short."}),
        )
        .await;
    assert_eq!(saved.status, 200);
    assert_eq!(saved.body["isDefault"], false);
    assert_eq!(
        u.get("/api/assistant/prompt").await.body["effective"],
        "You are a careful sales assistant. Keep answers short."
    );
    // changing the other AI settings never touches the prompt
    assert_eq!(
        u.put(
            "/api/settings/ai",
            json!({"tone": "Friendly", "prompt": "hijack"})
        )
        .await
        .status,
        200
    );
    assert_eq!(
        u.get("/api/assistant/prompt").await.body["effective"],
        "You are a careful sales assistant. Keep answers short."
    );
    assert_eq!(
        u.put("/api/settings/ai", json!({"monthlyLimit": "abc"}))
            .await
            .status,
        400
    );
    // reset to the built-in default
    let r = u.delete("/api/assistant/prompt").await;
    assert_eq!(r.body["isDefault"], true);
    // members cannot edit it, other companies keep their own
    let m = u.add_user(&h, "Member", "m").await;
    assert_eq!(
        m.put(
            "/api/assistant/prompt",
            json!({"prompt": "You are a pirate assistant for sales."})
        )
        .await
        .status,
        403
    );
    assert_eq!(m.get("/api/assistant/prompt").await.status, 200);
    let other = h.signup("set2b").await;
    u.put(
        "/api/assistant/prompt",
        json!({"prompt": "Company one prompt text here."}),
    )
    .await;
    assert_eq!(
        other.get("/api/assistant/prompt").await.body["isDefault"],
        true
    );
}

#[tokio::test]
async fn personal_settings_are_per_user_and_roles_are_managed() {
    let h = Harness::new().await;
    let o = h.signup("set3").await;
    let m = o.add_user(&h, "Member", "m").await;
    assert_eq!(
        o.put("/api/settings/profile", json!({"title": "Boss"}))
            .await
            .status,
        200
    );
    assert_eq!(m.get("/api/settings/profile").await.body, json!({}));
    assert_eq!(
        m.put("/api/settings/grid", json!({"pageSize": 25}))
            .await
            .status,
        200
    );
    assert_eq!(o.get("/api/settings/grid").await.body, json!({}));
    // roles
    assert_eq!(
        o.post("/api/roles", json!({"name": "", "perms": {}}))
            .await
            .status,
        400
    );
    assert_eq!(
        o.post("/api/roles", json!({"name": "Viewer", "perms": {}}))
            .await
            .status,
        409
    );
    assert_eq!(
        o.post(
            "/api/roles",
            json!({"name": "R", "perms": {"people": ["fly"]}})
        )
        .await
        .status,
        400
    );
    let r = o
        .post(
            "/api/roles",
            json!({"name": "Caller", "perms": {"calls": ["view", "create"]}}),
        )
        .await;
    let id = r.body["id"].as_str().unwrap();
    assert_eq!(
        o.put(
            &format!("/api/roles/{id}"),
            json!({"name": "Caller", "perms": {"calls": ["view", "create", "edit"]}})
        )
        .await
        .status,
        200
    );
    assert_eq!(o.delete(&format!("/api/roles/{id}")).await.status, 200);
    assert_eq!(
        m.post("/api/roles", json!({"name": "X", "perms": {}}))
            .await
            .status,
        403
    );
    // password change signs out other sessions
    assert_eq!(
        m.post(
            "/api/auth/password",
            json!({"current": "wrong", "new": "a brand new password"})
        )
        .await
        .status,
        401
    );
    assert_eq!(
        m.post(
            "/api/auth/password",
            json!({"current": "another long password", "new": "short"})
        )
        .await
        .status,
        400
    );
}

#[tokio::test]
async fn audit_log_records_changes() {
    let h = Harness::new().await;
    let u = h.signup("aud").await;
    let id = u.make("people", json!({"name": "A"})).await;
    u.delete(&format!("/api/records/people/{id}")).await;
    u.put(
        "/api/assistant/prompt",
        json!({"prompt": "A long enough prompt for audit."}),
    )
    .await;
    let t: uuid::Uuid =
        sqlx::query_scalar("select tenant_id from auth_accounts where user_id = $1")
            .bind(u.id.parse::<uuid::Uuid>().unwrap())
            .fetch_one(&h.app.pool)
            .await
            .unwrap();
    let mut tx = database::begin_tenant(&h.app.pool, t).await.unwrap();
    let actions: Vec<String> = sqlx::query_scalar("select action from audit_log order by id")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    assert_eq!(
        actions,
        ["record.create", "record.delete", "assistant.prompt.update"]
    );
}

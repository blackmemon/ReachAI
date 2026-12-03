use serde_json::json;
use std::sync::atomic::Ordering;
use tests::*;

#[tokio::test]
async fn table_has_the_seven_integrations_with_artifact_wording() {
    let h = Harness::new().await;
    let u = h.signup("int1").await;
    let l = u.get("/api/integrations").await.body;
    let labels: Vec<&str> = l
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["label"].as_str().unwrap())
        .collect();
    assert_eq!(
        labels,
        [
            "Email provider",
            "AI calling provider",
            "Calendar",
            "AI text provider",
            "Phone calling",
            "Video meetings",
            "Payment provider"
        ]
    );
    let first = &l[0];
    assert_eq!(first["status"], "Disconnected");
    assert_eq!(
        first["details"],
        "No email provider is connected. Automatic email steps will wait until one is connected."
    );
    assert_eq!(first["actions"], json!(["Connect"]));
}

#[tokio::test]
async fn connected_only_after_the_provider_accepts_the_key() {
    let h = Harness::new().await;
    let u = h.signup("int2").await;
    // bad key: refused, nothing saved, status stays Disconnected
    let bad = u
        .post(
            "/api/integrations/pay/connect",
            json!({"provider": "stripe", "credentials": {"api_key": "sk_bad"}}),
        )
        .await;
    assert_eq!(bad.status, 400);
    assert!(
        bad.body["error"]
            .as_str()
            .unwrap()
            .contains("Stripe did not accept the connection"),
        "{:?}",
        bad.body
    );
    assert_eq!(
        u.get("/api/integrations/pay").await.body["status"],
        "Disconnected"
    );
    // good key
    let ok = u
        .post(
            "/api/integrations/pay/connect",
            json!({"provider": "stripe", "credentials": {"api_key": "sk_good_SECRET123"}}),
        )
        .await;
    assert_eq!(ok.status, 200, "{:?}", ok.body);
    let row = u.get("/api/integrations/pay").await.body;
    assert_eq!(row["status"], "Connected");
    assert!(row["account"].as_str().unwrap().contains("Stripe"));
    assert!(row["details"]
        .as_str()
        .unwrap()
        .contains("Verified with the provider"));
    assert_eq!(
        row["actions"],
        json!(["Test connection", "Configure", "Disconnect"])
    );
    // the key is never sent back
    for p in [
        "/api/integrations",
        "/api/integrations/pay",
        "/api/integrations/summary",
    ] {
        assert!(
            !String::from_utf8_lossy(&u.get(p).await.raw).contains("SECRET123"),
            "{p}"
        );
    }
    // it is stored encrypted, not as text
    let enc: Vec<u8> = sqlx::query_scalar(
        "select secret_enc from integrations where key = 'pay' and secret_enc is not null",
    )
    .fetch_one(
        &mut *database::begin_tenant(&h.app.pool, tenant_of(&h, &u).await)
            .await
            .unwrap(),
    )
    .await
    .unwrap();
    assert!(
        !enc.windows(9).any(|w| w == b"SECRET123") && !enc.windows(8).any(|w| w == b"sk_good_")
    );
    // missing and invalid fields
    assert_eq!(
        u.post(
            "/api/integrations/pay/connect",
            json!({"provider": "stripe", "credentials": {}})
        )
        .await
        .status,
        400
    );
    assert_eq!(
        u.post(
            "/api/integrations/pay/connect",
            json!({"provider": "twilio", "credentials": {"api_key": "x"}})
        )
        .await
        .status,
        400
    );
    assert_eq!(
        u.post(
            "/api/integrations/nope/connect",
            json!({"provider": "stripe"})
        )
        .await
        .status,
        404
    );
}

async fn tenant_of(h: &Harness, u: &User) -> uuid::Uuid {
    sqlx::query_scalar("select tenant_id from auth_accounts where user_id = $1")
        .bind(u.id.parse::<uuid::Uuid>().unwrap())
        .fetch_one(&h.app.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn test_reconnect_configure_and_disconnect_work() {
    let h = Harness::new().await;
    let u = h.signup("int3").await;
    u.post(
        "/api/integrations/llm/connect",
        json!({"provider": "anthropic", "credentials": {"api_key": "good-key-1"}}),
    )
    .await;
    assert_eq!(
        u.post("/api/integrations/llm/test", json!({})).await.body["ok"],
        true
    );
    // Configure: only settings of this integration, only simple values
    assert_eq!(
        u.put(
            "/api/integrations/llm/config",
            json!({"config": {"model": "my-model"}})
        )
        .await
        .status,
        200
    );
    assert_eq!(
        u.get("/api/integrations/llm").await.body["config"]["model"],
        "my-model"
    );
    assert_eq!(
        u.put(
            "/api/integrations/llm/config",
            json!({"config": {"evil": "x"}})
        )
        .await
        .status,
        400
    );
    assert_eq!(
        u.put(
            "/api/integrations/llm/config",
            json!({"config": {"model": {"a": 1}}})
        )
        .await
        .status,
        400
    );
    assert_eq!(
        u.put(
            "/api/integrations/email/config",
            json!({"config": {"from_name": "x"}})
        )
        .await
        .status,
        400,
        "connect first"
    );
    // the provider revokes the key: Test turns the status to Error with the provider's reason
    h.revoke.store(true, Ordering::SeqCst);
    let t = u.post("/api/integrations/llm/test", json!({})).await;
    assert_eq!(t.body["ok"], false);
    assert!(
        t.body["error"].as_str().unwrap().contains("refused"),
        "{:?}",
        t.body
    );
    let row = u.get("/api/integrations/llm").await.body;
    assert_eq!(row["status"], "Error");
    assert_eq!(
        row["actions"],
        json!(["Reconnect", "Test connection", "Disconnect"])
    );
    assert!(row["details"]
        .as_str()
        .unwrap()
        .starts_with("The provider reported a problem"));
    assert_eq!(
        u.get("/api/integrations/summary").await.body["llm"]["connected"],
        false
    );
    // Reconnect with a new key after the provider works again
    h.revoke.store(false, Ordering::SeqCst);
    assert_eq!(
        u.post(
            "/api/integrations/llm/connect",
            json!({"provider": "anthropic", "credentials": {"api_key": "good-key-2"}})
        )
        .await
        .status,
        200
    );
    assert_eq!(
        u.get("/api/integrations/llm").await.body["status"],
        "Connected"
    );
    assert_eq!(
        u.get("/api/integrations/summary").await.body["llm"]["connected"],
        true
    );
    // Disconnect deletes the saved key
    assert_eq!(
        u.post("/api/integrations/llm/disconnect", json!({}))
            .await
            .status,
        200
    );
    assert_eq!(
        u.get("/api/integrations/llm").await.body["status"],
        "Disconnected"
    );
    assert_eq!(
        u.post("/api/integrations/llm/test", json!({})).await.status,
        400
    );
    let n: i64 = sqlx::query_scalar("select count(*) from integrations where key = 'llm'")
        .fetch_one(
            &mut *database::begin_tenant(&h.app.pool, tenant_of(&h, &u).await)
                .await
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn every_api_key_provider_is_checked_with_its_own_fields() {
    let h = Harness::new().await;
    let u = h.signup("int4").await;
    let cases = [
        ("email", "sendgrid", json!({"api_key": "good"})),
        ("email", "resend", json!({"api_key": "good"})),
        (
            "email",
            "mailgun",
            json!({"api_key": "good", "domain": "mg.example.com"}),
        ),
        ("ai", "vapi", json!({"api_key": "good"})),
        ("ai", "retell", json!({"api_key": "good"})),
        ("llm", "openai", json!({"api_key": "good"})),
        (
            "phone",
            "twilio",
            json!({"account_sid": "AC123", "auth_token": "good-token"}),
        ),
        ("phone", "telnyx", json!({"api_key": "good"})),
    ];
    for (k, p, c) in cases {
        let r = u
            .post(
                &format!("/api/integrations/{k}/connect"),
                json!({"provider": p, "credentials": c}),
            )
            .await;
        assert_eq!(r.status, 200, "{p}: {:?}", r.body);
        assert_eq!(
            u.get(&format!("/api/integrations/{k}")).await.body["provider"],
            p
        );
    }
    let bad_tw = u.post("/api/integrations/phone/connect", json!({"provider": "twilio", "credentials": {"account_sid": "AC123", "auth_token": "nope"}})).await;
    assert_eq!(bad_tw.status, 400);
    // a failed attempt does not change the saved connection
    assert_eq!(
        u.get("/api/integrations/phone").await.body["provider"],
        "telnyx"
    );
    assert_eq!(
        u.get("/api/integrations/phone").await.body["status"],
        "Connected"
    );
}

#[tokio::test]
async fn browser_sign_in_connects_only_after_the_provider_answers() {
    let h = Harness::new().await;
    let u = h.signup("int5").await;
    let c = u
        .post(
            "/api/integrations/calendar/connect",
            json!({"provider": "google_calendar"}),
        )
        .await;
    assert_eq!(c.status, 200, "{:?}", c.body);
    assert_eq!(c.body["status"], "Pending");
    assert_eq!(
        u.get("/api/integrations/calendar").await.body["status"],
        "Pending",
        "waiting is not connected"
    );
    let url = url_parts(c.body["url"].as_str().unwrap());
    assert!(url.0.starts_with("https://accounts.google.com/"));
    assert_eq!(url.1["client_id"], "test-client");
    assert_eq!(
        url.1["redirect_uri"],
        format!("{}/api/integrations/oauth/callback", h.base)
    );
    let state = url.1["state"].clone();
    // a wrong state is refused
    let bad = h
        .http
        .get(format!(
            "{}/api/integrations/oauth/callback?state=x.y&code=abc",
            h.base
        ))
        .send()
        .await
        .unwrap();
    assert!(bad.headers()["location"]
        .to_str()
        .unwrap()
        .contains("integration=error"));
    assert_eq!(
        u.get("/api/integrations/calendar").await.body["status"],
        "Pending"
    );
    // the real redirect
    let ok = h
        .http
        .get(format!(
            "{}/api/integrations/oauth/callback?state={state}&code=abc",
            h.base
        ))
        .send()
        .await
        .unwrap();
    assert!(
        ok.headers()["location"]
            .to_str()
            .unwrap()
            .contains("integration=connected"),
        "{:?}",
        ok.headers()
    );
    let row = u.get("/api/integrations/calendar").await.body;
    assert_eq!(row["status"], "Connected");
    assert_eq!(row["account"], "boss@example.com");
    assert!(
        !String::from_utf8_lossy(&u.get("/api/integrations/calendar").await.raw)
            .contains("tok-good")
    );
    // the state works once
    let again = h
        .http
        .get(format!(
            "{}/api/integrations/oauth/callback?state={state}&code=abc",
            h.base
        ))
        .send()
        .await
        .unwrap();
    assert!(again.headers()["location"]
        .to_str()
        .unwrap()
        .contains("integration=error"));
    // test works through the stored token
    assert_eq!(
        u.post("/api/integrations/calendar/test", json!({}))
            .await
            .body["ok"],
        true
    );
    // a provider whose server setup is missing says so and does not pretend
    let z = u
        .post(
            "/api/integrations/email/connect",
            json!({"provider": "outlook"}),
        )
        .await;
    assert_eq!(z.status, 400);
    assert!(z.body["error"]
        .as_str()
        .unwrap()
        .contains("server owner has not added"));
    let listed = u.get("/api/integrations/email").await.body;
    assert_eq!(listed["status"], "Disconnected");
    let outlook = listed["providers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "outlook")
        .unwrap();
    assert_eq!(outlook["ready"], false);
}

fn url_parts(u: &str) -> (String, std::collections::HashMap<String, String>) {
    let (base, q) = u.split_once('?').unwrap();
    let m = q
        .split('&')
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.to_string(), pct(v)))
        .collect();
    (base.to_string(), m)
}
fn pct(s: &str) -> String {
    let b = s.as_bytes();
    let mut o = vec![];
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() + 0 {
            o.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap());
            i += 3
        } else if b[i] == b'+' {
            o.push(b' ');
            i += 1
        } else {
            o.push(b[i]);
            i += 1
        }
    }
    String::from_utf8(o).unwrap()
}

#[tokio::test]
async fn permissions_and_company_separation() {
    let h = Harness::new().await;
    let owner = h.signup("int6").await;
    let member = owner.add_user(&h, "Member", "m").await;
    let other = h.signup("int6b").await;
    assert_eq!(
        member
            .post(
                "/api/integrations/pay/connect",
                json!({"provider": "stripe", "credentials": {"api_key": "good"}})
            )
            .await
            .status,
        403
    );
    assert_eq!(
        member
            .post("/api/integrations/pay/test", json!({}))
            .await
            .status,
        403
    );
    assert_eq!(
        member
            .post("/api/integrations/pay/disconnect", json!({}))
            .await
            .status,
        403
    );
    owner
        .post(
            "/api/integrations/pay/connect",
            json!({"provider": "stripe", "credentials": {"api_key": "good"}}),
        )
        .await;
    // members may see whether a provider is connected (to show hints), not the details
    assert_eq!(
        member.get("/api/integrations/summary").await.body["pay"]["connected"],
        true
    );
    assert_eq!(member.get("/api/integrations").await.status, 403);
    // another company sees its own state
    assert_eq!(
        other.get("/api/integrations/pay").await.body["status"],
        "Disconnected"
    );
    assert_eq!(
        other
            .post("/api/integrations/pay/test", json!({}))
            .await
            .status,
        400
    );
}

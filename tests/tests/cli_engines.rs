//! The command line commands for steps, enrolling, domain checks and the assistant.
use serde_json::{json, Value};
use tests::*;

async fn cli(args: &[&str]) -> Result<String, String> {
    let mut v = vec!["reachai".to_string()];
    v.extend(args.iter().map(|s| s.to_string()));
    let mut out: Vec<u8> = vec![];
    reachai_cli::run(v, &mut out)
        .await
        .map(|_| String::from_utf8(out).unwrap())
}

#[tokio::test]
async fn command_line_engine_commands() {
    let h = Harness::new().await;
    let dir = std::env::temp_dir().join(format!("reachai-cli-eng-{}", uuid::Uuid::new_v4()));
    std::env::set_var("REACHAI_CONFIG_DIR", &dir);
    std::env::remove_var("REACHAI_TOKEN");
    let u = h.signup("cliengines").await;
    let srv = h.base.clone();
    cli(&[
        "--server",
        &srv,
        "login",
        "--email",
        &u.email,
        "--password",
        "correct horse battery",
    ])
    .await
    .unwrap();

    // domain check (fake DNS answers)
    h.dns.lock().unwrap().insert(
        "cli.example".into(),
        vec!["v=spf1 include:_spf.google.com ~all".into()],
    );
    let d = u.make("domains", json!({"domain": "cli.example"})).await;
    let r: Value = serde_json::from_str(&cli(&["domain-check", &d]).await.unwrap()).unwrap();
    assert_eq!(r["spf"], "Pass");

    // steps from a file, then read them back
    let seq = u
        .make(
            "sequences",
            json!({"sequence": "From CLI", "status": "Active"}),
        )
        .await;
    let f = dir.join("steps.json");
    std::fs::write(&f, json!([{"name": "One", "wait_value": 0, "wait_unit": "hours", "subject": "Hi", "body": "Hello {{first_name}}"}]).to_string()).unwrap();
    cli(&["steps", &seq, "--file", f.to_str().unwrap()])
        .await
        .unwrap();
    let got: Value = serde_json::from_str(&cli(&["steps", &seq]).await.unwrap()).unwrap();
    assert_eq!(got[0]["name"], "One");
    // a bad file gives a clear message
    std::fs::write(&f, "not json").unwrap();
    assert!(cli(&["steps", &seq, "--file", f.to_str().unwrap()])
        .await
        .unwrap_err()
        .contains("not valid JSON"));

    // enroll by email
    u.make(
        "people",
        json!({"name": "Ann Lee", "email": "ann@example.com"}),
    )
    .await;
    let e: Value = serde_json::from_str(
        &cli(&["enroll", &seq, "--email", "ann@example.com"])
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(e["enrolled"], 1);
    let en: Value = serde_json::from_str(&cli(&["enrolled", &seq]).await.unwrap()).unwrap();
    assert_eq!(en[0]["name"], "Ann Lee");

    // assistant
    assert!(cli(&["ask", "Hello"])
        .await
        .unwrap_err()
        .contains("No AI text provider"));
    let c = u
        .post(
            "/api/integrations/llm/connect",
            json!({"provider": "anthropic", "credentials": {"api_key": "good-an"}}),
        )
        .await;
    assert_eq!(c.status, 200);
    assert!(cli(&["ask", "Hello"])
        .await
        .unwrap()
        .contains("Hello from the model"));

    // milestones
    let c = u
        .make("contracts", json!({"contract": "Site", "client": "Acme"}))
        .await;
    cli(&[
        "milestone-add",
        &c,
        "--title",
        "Design",
        "--amount",
        "2500.50",
        "--due",
        "2026-12-31",
    ])
    .await
    .unwrap();
    let m: Value = serde_json::from_str(&cli(&["milestones", &c]).await.unwrap()).unwrap();
    assert_eq!(m[0]["amount_cents"], 250050);
    let _ = std::fs::remove_dir_all(&dir);
}

//! The command line uses the same server API and the same permissions.
//! One test function: the saved login is a file, so the steps must run in order.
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
async fn command_line_full_flow() {
    let h = Harness::new().await;
    let dir = std::env::temp_dir().join(format!("reachai-cli-test-{}", uuid::Uuid::new_v4()));
    std::env::set_var("REACHAI_CONFIG_DIR", &dir);
    std::env::remove_var("REACHAI_TOKEN");
    let owner = h.signup("cli").await;
    let viewer = owner.add_user(&h, "Viewer", "v").await;
    let srv = h.base.clone();

    // not signed in
    assert!(cli(&["whoami"])
        .await
        .unwrap_err()
        .contains("not signed in"));
    // wrong password
    assert_eq!(
        cli(&[
            "--server",
            &srv,
            "login",
            "--email",
            &owner.email,
            "--password",
            "nope nope nope"
        ])
        .await
        .unwrap_err(),
        "Wrong email or password."
    );
    // login saves a token file that only the owner can read
    let o = cli(&[
        "--server",
        &srv,
        "login",
        "--email",
        &owner.email,
        "--password",
        "correct horse battery",
    ])
    .await
    .unwrap();
    assert!(o.contains("Signed in as") && o.contains("24 hours"));
    let f = dir.join("credentials.json");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&f).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    assert!(!cli(&["whoami"]).await.unwrap().is_empty());

    // record commands, table and json output
    let c = cli(&[
        "--output",
        "json",
        "create",
        "people",
        "--set",
        "name=Ann Lee",
        "--set",
        "email=ann@x.com",
        "--set",
        "company=Acme",
    ])
    .await
    .unwrap();
    assert!(c.contains("\"name\": \"Ann Lee\""), "{c}");
    cli(&[
        "create",
        "people",
        "--set",
        "name=Bob Ray",
        "--set",
        "company=Beta",
    ])
    .await
    .unwrap();
    let t = cli(&["list", "people", "--sort", "name"]).await.unwrap();
    assert!(
        t.lines().next().unwrap().contains("Name")
            && t.contains("Ann Lee")
            && t.contains("Bob Ray"),
        "{t}"
    );
    let j: Value = serde_json::from_str(
        &cli(&["--output", "json", "list", "people", "--search", "acme"])
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(j["total"], 1);
    let j: Value = serde_json::from_str(
        &cli(&[
            "--output",
            "json",
            "list",
            "people",
            "--filter",
            "company:eq:Beta",
        ])
        .await
        .unwrap(),
    )
    .unwrap();
    let id = j["rows"][0]["id"].as_str().unwrap().to_string();
    cli(&["update", "people", &id, "--set", "job_title=CTO"])
        .await
        .unwrap();
    let g: Value = serde_json::from_str(&cli(&["get", "people", &id]).await.unwrap()).unwrap();
    assert_eq!(g["data"]["job_title"], "CTO");
    assert_eq!(g["data"]["name"], "Bob Ray");
    assert!(cli(&["create", "people", "--set", "email=bad"])
        .await
        .is_err());
    assert!(cli(&["create", "people", "--set", "oops"])
        .await
        .unwrap_err()
        .contains("key=value"));
    assert!(cli(&["resources"]).await.unwrap().contains("people"));

    // import with check-only, then real, failed rows saved
    let csv = dir.join("in.csv");
    std::fs::write(
        &csv,
        "Full Name,E-mail,Team\nCy Dee,cy@x.com,a\nAnn Again,ann@x.com,b\n,nobody@x.com,c\n",
    )
    .unwrap();
    let chk = cli(&[
        "import",
        "people",
        csv.to_str().unwrap(),
        "--check-only",
        "--map",
        "Team=company",
    ])
    .await
    .unwrap();
    assert!(
        chk.contains("New: 1")
            && chk.contains("Skipped: 1")
            && chk.contains("Failed: 1")
            && chk.contains("Nothing was saved"),
        "{chk}"
    );
    let j: Value =
        serde_json::from_str(&cli(&["--output", "json", "list", "people"]).await.unwrap()).unwrap();
    assert_eq!(j["total"], 2);
    let failed = dir.join("failed.csv");
    let r = cli(&[
        "import",
        "people",
        csv.to_str().unwrap(),
        "--map",
        "Team=company",
        "--failed-out",
        failed.to_str().unwrap(),
    ])
    .await
    .unwrap();
    assert!(r.contains("Created: 1") && r.contains("saved to"), "{r}");
    let fc = std::fs::read_to_string(&failed).unwrap();
    assert!(fc.contains("Name is required") && fc.contains("Already exists"));
    assert!(cli(&["import", "tasks", csv.to_str().unwrap()])
        .await
        .unwrap_err()
        .contains("not available"));
    assert!(cli(&["import-template", "people"])
        .await
        .unwrap()
        .starts_with("Name,Company"));

    // export
    let out = dir.join("people.csv");
    let e = cli(&[
        "export",
        "people",
        "--out",
        out.to_str().unwrap(),
        "--columns",
        "name,company",
        "--filter",
        "company:eq:Acme",
    ])
    .await
    .unwrap();
    assert!(e.contains("Exported 1 rows"), "{e}");
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        "Name,Company\nAnn Lee,Acme\n"
    );
    let x = dir.join("people.xlsx");
    cli(&[
        "export",
        "people",
        "--format",
        "xlsx",
        "--out",
        x.to_str().unwrap(),
        "--all-fields",
    ])
    .await
    .unwrap();
    assert!(std::fs::read(&x).unwrap().starts_with(b"PK"));
    assert!(cli(&[
        "export",
        "people",
        "--format",
        "pdf",
        "--out",
        x.to_str().unwrap()
    ])
    .await
    .unwrap_err()
    .contains("CSV or XLSX"));

    // integrations
    let l = cli(&["integrations", "list"]).await.unwrap();
    assert!(
        l.contains("Email provider")
            && l.contains("Payment provider")
            && l.contains("Disconnected")
    );
    std::env::set_var("REACHAI_CRED_API_KEY", "good-from-env");
    let c = cli(&["integrations", "connect", "pay", "--provider", "stripe"])
        .await
        .unwrap();
    std::env::remove_var("REACHAI_CRED_API_KEY");
    assert!(c.contains("Connected:"), "{c}");
    assert!(cli(&["integrations", "test", "pay"])
        .await
        .unwrap()
        .contains("Connection works"));
    assert!(
        cli(&["integrations", "config", "pay", "--set", "currency=usd"])
            .await
            .unwrap()
            .contains("Settings saved")
    );
    assert!(cli(&[
        "integrations",
        "connect",
        "llm",
        "--provider",
        "openai",
        "--cred",
        "api_key=bad"
    ])
    .await
    .unwrap_err()
    .contains("did not accept"));
    let jl: Value = serde_json::from_str(
        &cli(&["--output", "json", "integrations", "list"])
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(jl[6]["status"], "Connected");
    assert!(!jl.to_string().contains("good-from-env"));
    assert!(cli(&["integrations", "disconnect", "pay"])
        .await
        .unwrap()
        .contains("Disconnected"));

    // users
    assert!(cli(&[
        "users",
        "invite",
        "--name",
        "New Hire",
        "--email",
        &unique_email("hire"),
        "--role",
        "member"
    ])
    .await
    .unwrap()
    .contains("Invite code"));
    assert!(cli(&["users", "list"]).await.unwrap().contains("Owner"));
    assert!(cli(&[
        "users",
        "invite",
        "--name",
        "X",
        "--email",
        &unique_email("x"),
        "--role",
        "ghost"
    ])
    .await
    .unwrap_err()
    .contains("no role"));

    // delete
    let ids: Vec<String> =
        serde_json::from_str::<Value>(&cli(&["--output", "json", "list", "people"]).await.unwrap())
            .unwrap()["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].as_str().unwrap().to_string())
            .collect();
    let mut a = vec!["delete", "people"];
    a.extend(ids.iter().map(|s| s.as_str()));
    assert!(cli(&a).await.unwrap().contains("Deleted 3"));

    // logout deletes the file and ends the session on the server
    let token: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    assert!(cli(&["logout"]).await.unwrap().contains("Signed out"));
    assert!(!f.exists());
    let after = h
        .http
        .get(format!("{srv}/api/me"))
        .bearer_auth(token["token"].as_str().unwrap())
        .send()
        .await
        .unwrap();
    assert_eq!(after.status(), 401);

    // the same permissions apply: a Viewer can read but not change, import, export or manage integrations
    cli(&[
        "--server",
        &srv,
        "login",
        "--email",
        &viewer.email,
        "--password",
        "another long password",
    ])
    .await
    .unwrap();
    assert!(cli(&["list", "people"]).await.is_ok());
    for args in [
        vec!["create", "people", "--set", "name=Z"],
        vec!["integrations", "list"],
        vec!["users", "list"],
        vec!["export", "people", "--out", "/tmp/never.csv"],
        vec!["import", "people", csv.to_str().unwrap()],
    ] {
        let e = cli(&args).await.unwrap_err();
        assert!(e.contains("permission"), "{args:?}: {e}");
    }
    assert!(cli(&[
        "integrations",
        "connect",
        "pay",
        "--provider",
        "stripe",
        "--cred",
        "api_key=good"
    ])
    .await
    .unwrap_err()
    .contains("permission"));
    // a revoked or expired token gives a clear message
    cli(&["logout"]).await.unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(&f, json!({"server": srv, "token": "stale"}).to_string()).unwrap();
    assert!(cli(&["whoami"])
        .await
        .unwrap_err()
        .contains("session ended"));
    assert!(cli(&["--output", "xml", "whoami"]).await.is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

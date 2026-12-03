//! `reachai` command line. It talks to the server API, so the server's permissions apply
//! to every command. The token is kept in a file that only the owner can read.

use std::io::Write;
use std::path::PathBuf;

use clap::{Parser, Subcommand};
use serde_json::{json, Value};

#[derive(Parser)]
#[command(name = "reachai", about = "ReachAI command line", version)]
struct Cli {
    /// table or json
    #[arg(long, global = true, default_value = "table")]
    output: String,
    /// Server address. Saved by `login`. Can also come from REACHAI_SERVER.
    #[arg(long, global = true, env = "REACHAI_SERVER")]
    server: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Sign in and save the token
    Login {
        #[arg(long)]
        email: String,
        #[arg(long, env = "REACHAI_PASSWORD", hide_env_values = true)]
        password: Option<String>,
    },
    /// Sign out and delete the saved token
    Logout,
    Whoami,
    /// Send a saved email record through the connected email provider
    EmailSend {
        id: String,
    },
    /// Start an AI phone call to a person (needs the AI calling provider and a phone number)
    Call {
        person: String,
    },
    /// Check SPF, DKIM and DMARC of a Domain Health record
    DomainCheck {
        id: String,
    },
    /// Show or replace the steps of a sequence (give a JSON file with a list of steps to replace them)
    Steps {
        sequence: String,
        #[arg(long)]
        file: Option<String>,
    },
    /// Enroll people in a sequence by email address
    Enroll {
        sequence: String,
        #[arg(long = "email", required = true)]
        emails: Vec<String>,
    },
    /// Show who is in a sequence and where they are
    Enrolled {
        sequence: String,
    },
    /// Mark a person as replied so their follow-ups stop
    Replied {
        person: String,
    },
    /// Chat with the AI assistant
    Ask {
        message: String,
    },
    /// List the milestones of a contract
    Milestones {
        contract: String,
    },
    /// Add a milestone to a contract (amount in the main currency unit, for example 2500.00)
    MilestoneAdd {
        contract: String,
        #[arg(long)]
        title: String,
        #[arg(long)]
        amount: f64,
        #[arg(long)]
        due: Option<String>,
    },
    /// Create the payment page of a milestone, or check if it was paid
    MilestonePay {
        milestone: String,
        #[arg(long)]
        check: bool,
    },
    /// Create a video meeting with the connected provider
    Meeting {
        #[arg(long)]
        topic: String,
        #[arg(long = "with")]
        with_: String,
        #[arg(long)]
        date: String,
        #[arg(long)]
        time: String,
        #[arg(long, default_value_t = 30)]
        minutes: i64,
    },
    /// List the pages (resources) you may view
    Resources,
    List {
        resource: String,
        #[arg(long, default_value = "")]
        search: String,
        #[arg(long)]
        filter: Vec<String>,
        #[arg(long)]
        sort: Option<String>,
        #[arg(long, default_value_t = 1)]
        page: i64,
        #[arg(long, default_value_t = 25)]
        page_size: i64,
    },
    Get {
        resource: String,
        id: String,
    },
    Create {
        resource: String,
        #[arg(long = "set", value_name = "KEY=VALUE")]
        set: Vec<String>,
    },
    Update {
        resource: String,
        id: String,
        #[arg(long = "set", value_name = "KEY=VALUE")]
        set: Vec<String>,
    },
    Delete {
        resource: String,
        ids: Vec<String>,
    },
    /// Download an empty CSV template for People or Companies
    ImportTemplate {
        resource: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Import a CSV or XLSX file into People or Companies
    Import {
        resource: String,
        file: PathBuf,
        /// Match a file column to a field: --map "Mobile=phone_number". Columns that look the same are matched by themselves.
        #[arg(long = "map")]
        map: Vec<String>,
        #[arg(long, default_value = "skip")]
        on_duplicate: String,
        /// Only check the file. Nothing is saved.
        #[arg(long)]
        check_only: bool,
        /// Where to save the failed and skipped rows (CSV)
        #[arg(long)]
        failed_out: Option<PathBuf>,
    },
    Export {
        resource: String,
        #[arg(long, default_value = "csv")]
        format: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long = "id")]
        ids: Vec<String>,
        #[arg(long)]
        all_fields: bool,
        #[arg(long, value_delimiter = ',')]
        columns: Vec<String>,
        #[arg(long, default_value = "")]
        search: String,
        #[arg(long)]
        filter: Vec<String>,
        #[arg(long)]
        sort: Option<String>,
    },
    #[command(subcommand)]
    Integrations(IntCmd),
    #[command(subcommand)]
    Users(UserCmd),
}

#[derive(Subcommand)]
enum IntCmd {
    List,
    /// Connect with an API key. Give keys with --cred name=value or with REACHAI_CRED_<NAME> (safer: no shell history).
    Connect {
        key: String,
        #[arg(long)]
        provider: String,
        #[arg(long = "cred")]
        cred: Vec<String>,
    },
    Test {
        key: String,
    },
    Disconnect {
        key: String,
    },
    Config {
        key: String,
        #[arg(long = "set")]
        set: Vec<String>,
    },
}

#[derive(Subcommand)]
enum UserCmd {
    List,
    Invite {
        #[arg(long)]
        name: String,
        #[arg(long)]
        email: String,
        #[arg(long)]
        role: String,
    },
}

// ---------- saved login ----------

fn config_dir() -> PathBuf {
    if let Ok(d) = std::env::var("REACHAI_CONFIG_DIR") {
        return PathBuf::from(d);
    }
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config").join("reachai")
}

fn cred_path() -> PathBuf {
    config_dir().join("credentials.json")
}

fn save_login(server: &str, token: &str) -> Result<(), String> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    }
    let p = cred_path();
    let body = json!({"server": server, "token": token}).to_string();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&p)
            .map_err(|e| e.to_string())?;
        f.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
    }
    #[cfg(not(unix))]
    {
        std::fs::write(&p, body).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn load_login(server_arg: &Option<String>) -> Result<(String, String), String> {
    if let (Ok(t), Some(s)) = (std::env::var("REACHAI_TOKEN"), server_arg) {
        return Ok((s.trim_end_matches('/').to_string(), t));
    }
    let raw = std::fs::read_to_string(cred_path()).map_err(|_| {
        "You are not signed in. Run: reachai login --server <address> --email <you>".to_string()
    })?;
    let v: Value = serde_json::from_str(&raw)
        .map_err(|_| "The saved login file is damaged. Run `reachai login` again.".to_string())?;
    let server = server_arg
        .clone()
        .or_else(|| v["server"].as_str().map(|s| s.to_string()))
        .ok_or("No server address saved.")?;
    Ok((
        server.trim_end_matches('/').to_string(),
        v["token"].as_str().ok_or("No token saved.")?.to_string(),
    ))
}

// ---------- http ----------

struct Api {
    c: reqwest::Client,
    base: String,
    token: String,
}

impl Api {
    async fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> Result<(u16, Vec<u8>), String> {
        let mut r = self
            .c
            .request(method.parse().unwrap(), format!("{}{}", self.base, path))
            .bearer_auth(&self.token)
            .header("x-client", "cli");
        if let Some(b) = body {
            r = r.json(&b);
        }
        let resp = r.send().await.map_err(|e| {
            format!(
                "cannot reach the server at {}: {}",
                self.base,
                e.without_url()
            )
        })?;
        let st = resp.status().as_u16();
        Ok((st, resp.bytes().await.map_err(|e| e.to_string())?.to_vec()))
    }
    async fn json(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        let (st, raw) = self.call(method, path, body).await?;
        let v: Value = serde_json::from_slice(&raw).unwrap_or(Value::Null);
        if st >= 400 {
            if st == 401 {
                return Err("Your session ended. Run `reachai login` again.".into());
            }
            return Err(v["error"]
                .as_str()
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("the server answered {st}")));
        }
        Ok(v)
    }
}

fn kv(items: &[String]) -> Result<serde_json::Map<String, Value>, String> {
    let mut m = serde_json::Map::new();
    for i in items {
        let (k, v) = i
            .split_once('=')
            .ok_or_else(|| format!("'{i}' must look like key=value"))?;
        m.insert(k.trim().to_string(), Value::String(v.to_string()));
    }
    Ok(m)
}

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn query_string(
    search: &str,
    filters: &[String],
    sort: &Option<String>,
    page: i64,
    page_size: i64,
) -> String {
    let mut q = format!("?page={page}&page_size={page_size}");
    if !search.is_empty() {
        q += &format!("&search={}", enc(search));
    }
    for f in filters {
        q += &format!("&filter={}", enc(f));
    }
    if let Some(s) = sort {
        q += &format!("&sort={}", enc(s));
    }
    q
}

fn print_table(out: &mut dyn Write, head: &[String], rows: &[Vec<String>]) {
    let n = head.len();
    let mut w: Vec<usize> = head.iter().map(|h| h.chars().count()).collect();
    for r in rows {
        for (i, c) in r.iter().enumerate().take(n) {
            w[i] = w[i].max(c.chars().count().min(40));
        }
    }
    let line = |cells: &[String]| {
        cells
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let c: String = c.chars().take(40).collect();
                format!("{c:<width$}", width = w[i])
            })
            .collect::<Vec<_>>()
            .join("  ")
    };
    let _ = writeln!(out, "{}", line(head).trim_end());
    for r in rows {
        let _ = writeln!(out, "{}", line(r).trim_end());
    }
}

fn rows_table(out: &mut dyn Write, res: &str, page: &Value) {
    let Some(r) = shared::resource(res) else {
        return;
    };
    let mut head: Vec<String> = vec!["id".into()];
    head.extend(r.table_cols().map(|c| c.label.to_string()));
    let rows: Vec<Vec<String>> = page["rows"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|row| {
            let mut v = vec![row["id"].as_str().unwrap_or("").to_string()];
            v.extend(
                r.table_cols()
                    .map(|c| row["data"][c.key].as_str().unwrap_or("").to_string()),
            );
            v
        })
        .collect();
    print_table(out, &head, &rows);
    let _ = writeln!(
        out,
        "\nPage {} of {} rows ({} total)",
        page["page"],
        rows.len(),
        page["total"]
    );
}

async fn wait_job(api: &Api, id: &str, out: &mut dyn Write, show: bool) -> Result<Value, String> {
    let mut last = -1i64;
    loop {
        let j = api.json("GET", &format!("/api/jobs/{id}"), None).await?;
        let done = j["done"].as_i64().unwrap_or(0);
        if show && done != last {
            let _ = writeln!(out, "Progress: {} of {}", done, j["total"]);
            last = done;
        }
        match j["state"].as_str() {
            Some("done") => return Ok(j),
            Some("failed") => {
                return Err(j["message"]
                    .as_str()
                    .unwrap_or("The job failed.")
                    .to_string())
            }
            _ => tokio::time::sleep(std::time::Duration::from_millis(250)).await,
        }
    }
}

fn pretty(out: &mut dyn Write, v: &Value) {
    let _ = writeln!(
        out,
        "{}",
        serde_json::to_string_pretty(v).unwrap_or_default()
    );
}

/// Run one command line. `args[0]` is the program name.
pub async fn run(args: Vec<String>, out: &mut dyn Write) -> Result<(), String> {
    let cli = match Cli::try_parse_from(args) {
        Ok(c) => c,
        // --help and --version are not errors: print them and stop.
        Err(e) if !e.use_stderr() => {
            let _ = write!(out, "{e}");
            return Ok(());
        }
        Err(e) => return Err(e.to_string()),
    };
    let json_out = cli.output == "json";
    if cli.output != "json" && cli.output != "table" {
        return Err("--output must be table or json".into());
    }
    let c = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;

    if let Cmd::Login { email, password } = &cli.cmd {
        let server = cli
            .server
            .clone()
            .ok_or("Give the server address with --server or REACHAI_SERVER.")?
            .trim_end_matches('/')
            .to_string();
        let pw = match password {
            Some(p) => p.clone(),
            None => rpassword::prompt_password("Password: ").map_err(|e| e.to_string())?,
        };
        let r = c
            .post(format!("{server}/api/auth/login"))
            .header("x-client", "cli")
            .json(&json!({"email": email, "password": pw}))
            .send()
            .await
            .map_err(|e| format!("cannot reach the server at {server}: {}", e.without_url()))?;
        let st = r.status();
        let v: Value = r.json().await.unwrap_or(Value::Null);
        if !st.is_success() {
            return Err(v["error"].as_str().unwrap_or("Sign in failed.").to_string());
        }
        save_login(
            &server,
            v["token"]
                .as_str()
                .ok_or("The server did not return a token.")?,
        )?;
        let _ = writeln!(
            out,
            "Signed in as {} ({}). The token lasts 24 hours.",
            v["name"].as_str().unwrap_or(""),
            v["role"].as_str().unwrap_or("")
        );
        return Ok(());
    }

    let (base, token) = load_login(&cli.server)?;
    let api = Api { c, base, token };

    match cli.cmd {
        Cmd::Login { .. } => unreachable!(),
        Cmd::Logout => {
            let _ = api.call("POST", "/api/auth/logout", Some(json!({}))).await;
            let _ = std::fs::remove_file(cred_path());
            let _ = writeln!(out, "Signed out. The saved token was deleted.");
        }
        Cmd::Whoami => {
            let v = api.json("GET", "/api/me", None).await?;
            if json_out {
                pretty(out, &v)
            } else {
                let _ = writeln!(
                    out,
                    "{} <{}> role: {}",
                    v["name"].as_str().unwrap_or(""),
                    v["email"].as_str().unwrap_or(""),
                    v["role"].as_str().unwrap_or("")
                );
            }
        }
        Cmd::EmailSend { id } => {
            let v = api
                .json(
                    "POST",
                    &format!("/api/emails/{}/send", enc(&id)),
                    Some(json!({})),
                )
                .await?;
            pretty(out, &v)
        }
        Cmd::Call { person } => {
            let v = api
                .json(
                    "POST",
                    &format!("/api/people/{}/call", enc(&person)),
                    Some(json!({})),
                )
                .await?;
            pretty(out, &v)
        }
        Cmd::DomainCheck { id } => {
            let v = api
                .json(
                    "POST",
                    &format!("/api/domains/{}/check", enc(&id)),
                    Some(json!({})),
                )
                .await?;
            pretty(out, &v)
        }
        Cmd::Steps { sequence, file } => {
            let v = match file {
                Some(f) => {
                    let steps: Value = serde_json::from_str(
                        &std::fs::read_to_string(&f)
                            .map_err(|e| format!("cannot read {f}: {e}"))?,
                    )
                    .map_err(|e| format!("{f} is not valid JSON: {e}"))?;
                    api.json(
                        "PUT",
                        &format!("/api/sequences/{}/steps", enc(&sequence)),
                        Some(json!({"steps": steps})),
                    )
                    .await?
                }
                None => {
                    api.json(
                        "GET",
                        &format!("/api/sequences/{}/steps", enc(&sequence)),
                        None,
                    )
                    .await?
                }
            };
            pretty(out, &v)
        }
        Cmd::Enroll { sequence, emails } => {
            let v = api
                .json(
                    "POST",
                    &format!("/api/sequences/{}/enroll", enc(&sequence)),
                    Some(json!({"emails": emails})),
                )
                .await?;
            pretty(out, &v)
        }
        Cmd::Enrolled { sequence } => {
            let v = api
                .json(
                    "GET",
                    &format!("/api/sequences/{}/enrollments", enc(&sequence)),
                    None,
                )
                .await?;
            pretty(out, &v)
        }
        Cmd::Replied { person } => {
            let v = api
                .json(
                    "POST",
                    &format!("/api/people/{}/replied", enc(&person)),
                    Some(json!({})),
                )
                .await?;
            pretty(out, &v)
        }
        Cmd::Ask { message } => {
            let v = api
                .json(
                    "POST",
                    "/api/assistant/chat",
                    Some(json!({"message": message})),
                )
                .await?;
            if json_out {
                pretty(out, &v)
            } else {
                let _ = writeln!(out, "{}", v["reply"].as_str().unwrap_or(""));
            }
        }
        Cmd::Milestones { contract } => {
            let v = api
                .json(
                    "GET",
                    &format!("/api/contracts/{}/milestones", enc(&contract)),
                    None,
                )
                .await?;
            pretty(out, &v)
        }
        Cmd::MilestoneAdd {
            contract,
            title,
            amount,
            due,
        } => {
            let mut b = json!({"title": title, "amount_cents": (amount * 100.0).round() as i64});
            if let Some(d) = due {
                b["due"] = json!(d);
            }
            let v = api
                .json(
                    "POST",
                    &format!("/api/contracts/{}/milestones", enc(&contract)),
                    Some(b),
                )
                .await?;
            pretty(out, &v)
        }
        Cmd::MilestonePay { milestone, check } => {
            let path = if check { "refresh" } else { "payment-link" };
            let v = api
                .json(
                    "POST",
                    &format!("/api/milestones/{}/{path}", enc(&milestone)),
                    Some(json!({})),
                )
                .await?;
            pretty(out, &v)
        }
        Cmd::Meeting {
            topic,
            with_,
            date,
            time,
            minutes,
        } => {
            let v = api.json("POST", "/api/meetings/create", Some(json!({"topic": topic, "with": with_, "date": date, "time": time, "minutes": minutes}))).await?;
            pretty(out, &v)
        }
        Cmd::Resources => {
            let v = api.json("GET", "/api/meta", None).await?;
            if json_out {
                pretty(out, &v["resources"])
            } else {
                let rows: Vec<Vec<String>> = v["resources"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .map(|r| {
                        vec![
                            r["key"].as_str().unwrap_or("").into(),
                            r["label"].as_str().unwrap_or("").into(),
                            if r["import"].as_bool() == Some(true) {
                                "yes".into()
                            } else {
                                "no".into()
                            },
                        ]
                    })
                    .collect();
                print_table(out, &["key".into(), "page".into(), "import".into()], &rows);
            }
        }
        Cmd::List {
            resource,
            search,
            filter,
            sort,
            page,
            page_size,
        } => {
            let v = api
                .json(
                    "GET",
                    &format!(
                        "/api/records/{}{}",
                        enc(&resource),
                        query_string(&search, &filter, &sort, page, page_size)
                    ),
                    None,
                )
                .await?;
            if json_out {
                pretty(out, &v)
            } else {
                rows_table(out, &resource, &v)
            }
        }
        Cmd::Get { resource, id } => pretty(
            out,
            &api.json(
                "GET",
                &format!("/api/records/{}/{}", enc(&resource), enc(&id)),
                None,
            )
            .await?,
        ),
        Cmd::Create { resource, set } => {
            let v = api
                .json(
                    "POST",
                    &format!("/api/records/{}", enc(&resource)),
                    Some(Value::Object(kv(&set)?)),
                )
                .await?;
            if json_out {
                pretty(out, &v)
            } else {
                let _ = writeln!(out, "Created {}", v["id"].as_str().unwrap_or(""));
            }
        }
        Cmd::Update { resource, id, set } => {
            // Read the record, change the fields you gave and save with its version number.
            let cur = api
                .json(
                    "GET",
                    &format!("/api/records/{}/{}", enc(&resource), enc(&id)),
                    None,
                )
                .await?;
            let mut data = cur["data"].as_object().cloned().unwrap_or_default();
            for (k, v) in kv(&set)? {
                data.insert(k, v);
            }
            let v = api
                .json(
                    "PUT",
                    &format!("/api/records/{}/{}", enc(&resource), enc(&id)),
                    Some(json!({"data": data, "row_version": cur["row_version"]})),
                )
                .await?;
            if json_out {
                pretty(out, &v)
            } else {
                let _ = writeln!(out, "Updated {}", v["id"].as_str().unwrap_or(""));
            }
        }
        Cmd::Delete { resource, ids } => {
            let v = api
                .json(
                    "POST",
                    &format!("/api/records/{}/delete", enc(&resource)),
                    Some(json!({"ids": ids})),
                )
                .await?;
            let _ = writeln!(out, "Deleted {} record(s)", v["deleted"]);
        }
        Cmd::ImportTemplate {
            resource,
            out: path,
        } => {
            let (st, raw) = api
                .call(
                    "GET",
                    &format!("/api/records/{}/import/template", enc(&resource)),
                    None,
                )
                .await?;
            if st >= 400 {
                return Err(serde_json::from_slice::<Value>(&raw)
                    .ok()
                    .and_then(|v| v["error"].as_str().map(|s| s.to_string()))
                    .unwrap_or(format!("the server answered {st}")));
            }
            match path {
                Some(p) => {
                    std::fs::write(&p, raw).map_err(|e| e.to_string())?;
                    let _ = writeln!(out, "Template saved to {}", p.display());
                }
                None => {
                    let _ = out.write_all(&raw);
                }
            }
        }
        Cmd::Import {
            resource,
            file,
            map,
            on_duplicate,
            check_only,
            failed_out,
        } => {
            let bytes =
                std::fs::read(&file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
            let fname = file
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "upload.csv".into());
            let r = api
                .c
                .post(format!(
                    "{}/api/records/{}/import/upload",
                    api.base,
                    enc(&resource)
                ))
                .bearer_auth(&api.token)
                .header("x-filename", fname)
                .body(bytes)
                .send()
                .await
                .map_err(|e| e.without_url().to_string())?;
            let st = r.status().as_u16();
            let up: Value = r.json().await.unwrap_or(Value::Null);
            if st >= 400 {
                return Err(up["error"].as_str().unwrap_or("Upload failed.").to_string());
            }
            let headers: Vec<String> = up["headers"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .map(|h| h.as_str().unwrap_or("").to_string())
                .collect();
            let mut mapping: Vec<Value> = up["suggested"].as_array().cloned().unwrap_or_default();
            for m in &map {
                let (h, k) = m
                    .split_once('=')
                    .ok_or_else(|| format!("--map '{m}' must look like \"File column=field\""))?;
                let i = headers
                    .iter()
                    .position(|x| x.eq_ignore_ascii_case(h.trim()))
                    .ok_or_else(|| format!("The file has no column called '{h}'."))?;
                mapping[i] = if k.trim().is_empty() {
                    Value::Null
                } else {
                    json!(k.trim())
                };
            }
            let opts = json!({"mapping": mapping, "on_duplicate": on_duplicate});
            let job = up["job_id"].as_str().unwrap_or("").to_string();
            let chk = api
                .json(
                    "POST",
                    &format!("/api/imports/{job}/check"),
                    Some(opts.clone()),
                )
                .await?;
            let _ = writeln!(
                out,
                "Check: {} rows. New: {}. Updates: {}. Skipped: {}. Failed: {}.",
                chk["total"], chk["created"], chk["updated"], chk["skipped"], chk["failed"]
            );
            for i in chk["issues"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .take(10)
            {
                let _ = writeln!(
                    out,
                    "  row {}: {} - {}",
                    i["row"],
                    i["result"].as_str().unwrap_or(""),
                    i["reason"].as_str().unwrap_or("")
                );
            }
            if check_only {
                let _ = writeln!(out, "Nothing was saved (check only).");
                return Ok(());
            }
            let started = api
                .json("POST", &format!("/api/imports/{job}/run"), Some(opts))
                .await?;
            let done =
                wait_job(&api, started["id"].as_str().unwrap_or(&job), out, !json_out).await?;
            let s = &done["summary"];
            let _ = writeln!(
                out,
                "Import finished. Created: {}. Updated: {}. Skipped: {}. Failed: {}.",
                s["created"], s["updated"], s["skipped"], s["failed"]
            );
            let n = s["failed"].as_u64().unwrap_or(0) + s["skipped"].as_u64().unwrap_or(0);
            if let (Some(p), true) = (failed_out, n > 0) {
                let (_, raw) = api
                    .call("GET", &format!("/api/jobs/{job}/file"), None)
                    .await?;
                std::fs::write(&p, raw).map_err(|e| e.to_string())?;
                let _ = writeln!(
                    out,
                    "Failed and skipped rows with reasons saved to {}",
                    p.display()
                );
            }
        }
        Cmd::Export {
            resource,
            format,
            out: path,
            ids,
            all_fields,
            columns,
            search,
            filter,
            sort,
        } => {
            let mut q = json!({"search": search, "page": 1});
            q["filters"] = Value::Array(filter.iter().map(|f| { let mut it = f.splitn(3, ':'); json!({"col": it.next().unwrap_or(""), "op": it.next().unwrap_or(""), "value": it.next().unwrap_or("")}) }).collect());
            if let Some(s) = sort {
                q["sort"] = Value::Array(
                    s.split(',')
                        .map(|p| {
                            let (c, d) = p.split_once(':').unwrap_or((p, "asc"));
                            json!({"col": c, "desc": d == "desc"})
                        })
                        .collect(),
                );
            }
            let job = api.json("POST", &format!("/api/records/{}/export", enc(&resource)), Some(json!({"format": format, "ids": ids, "query": q, "all_fields": all_fields, "columns": columns}))).await?;
            let id = job["id"].as_str().unwrap_or("").to_string();
            let done = wait_job(&api, &id, out, !json_out).await?;
            let (st, raw) = api
                .call("GET", &format!("/api/jobs/{id}/file"), None)
                .await?;
            if st >= 400 {
                return Err("The file could not be downloaded.".into());
            }
            std::fs::write(&path, raw)
                .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
            let _ = writeln!(
                out,
                "Exported {} rows to {}",
                done["summary"]["rows"],
                path.display()
            );
        }
        Cmd::Integrations(ic) => match ic {
            IntCmd::List => {
                let v = api.json("GET", "/api/integrations", None).await?;
                if json_out {
                    pretty(out, &v)
                } else {
                    let rows: Vec<Vec<String>> = v
                        .as_array()
                        .cloned()
                        .unwrap_or_default()
                        .iter()
                        .map(|i| {
                            vec![
                                i["key"].as_str().unwrap_or("").into(),
                                i["label"].as_str().unwrap_or("").into(),
                                i["status"].as_str().unwrap_or("").into(),
                                i["providerLabel"]
                                    .as_str()
                                    .unwrap_or("Not connected")
                                    .into(),
                                i["details"].as_str().unwrap_or("").into(),
                            ]
                        })
                        .collect();
                    print_table(
                        out,
                        &[
                            "key".into(),
                            "Integration".into(),
                            "Status".into(),
                            "Provider".into(),
                            "Details".into(),
                        ],
                        &rows,
                    );
                }
            }
            IntCmd::Connect {
                key,
                provider,
                cred,
            } => {
                let mut creds = kv(&cred)?;
                // Keys from the environment keep them out of the shell history.
                for f in ["api_key", "domain", "account_sid", "auth_token"] {
                    if !creds.contains_key(f) {
                        if let Ok(v) = std::env::var(format!("REACHAI_CRED_{}", f.to_uppercase())) {
                            creds.insert(f.into(), Value::String(v));
                        }
                    }
                }
                let v = api
                    .json(
                        "POST",
                        &format!("/api/integrations/{}/connect", enc(&key)),
                        Some(json!({"provider": provider, "credentials": creds})),
                    )
                    .await?;
                if let Some(u) = v["url"].as_str() {
                    let _ = writeln!(out, "Open this address in a browser to sign in:\n{u}");
                } else {
                    let _ = writeln!(out, "Connected: {}", v["account"].as_str().unwrap_or(""));
                }
            }
            IntCmd::Test { key } => {
                let v = api
                    .json(
                        "POST",
                        &format!("/api/integrations/{}/test", enc(&key)),
                        None,
                    )
                    .await?;
                if v["ok"] == true {
                    let _ = writeln!(out, "Connection works. The provider answered just now.");
                } else {
                    return Err(format!(
                        "The provider reported a problem: {}",
                        v["error"].as_str().unwrap_or("")
                    ));
                }
            }
            IntCmd::Disconnect { key } => {
                let v = api
                    .json(
                        "POST",
                        &format!("/api/integrations/{}/disconnect", enc(&key)),
                        None,
                    )
                    .await?;
                let _ = writeln!(out, "Disconnected. {}", v["note"].as_str().unwrap_or(""));
            }
            IntCmd::Config { key, set } => {
                let m: serde_json::Map<String, Value> = kv(&set)?
                    .into_iter()
                    .map(|(k, v)| {
                        let b = match v.as_str() {
                            Some("true") => Value::Bool(true),
                            Some("false") => Value::Bool(false),
                            _ => v,
                        };
                        (k, b)
                    })
                    .collect();
                api.json(
                    "PUT",
                    &format!("/api/integrations/{}/config", enc(&key)),
                    Some(json!({"config": m})),
                )
                .await?;
                let _ = writeln!(out, "Settings saved");
            }
        },
        Cmd::Users(uc) => match uc {
            UserCmd::List => {
                let v = api.json("GET", "/api/users", None).await?;
                if json_out {
                    pretty(out, &v)
                } else {
                    let rows: Vec<Vec<String>> = v
                        .as_array()
                        .cloned()
                        .unwrap_or_default()
                        .iter()
                        .map(|u| {
                            vec![
                                u["name"].as_str().unwrap_or("").into(),
                                u["email"].as_str().unwrap_or("").into(),
                                u["role"].as_str().unwrap_or("").into(),
                                u["invite"].as_str().unwrap_or("").into(),
                            ]
                        })
                        .collect();
                    print_table(
                        out,
                        &[
                            "Name".into(),
                            "Email".into(),
                            "Role".into(),
                            "Invite".into(),
                        ],
                        &rows,
                    );
                }
            }
            UserCmd::Invite { name, email, role } => {
                let roles = api.json("GET", "/api/roles", None).await?;
                let rid = roles["roles"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .find(|r| {
                        r["name"]
                            .as_str()
                            .map(|n| n.eq_ignore_ascii_case(&role))
                            .unwrap_or(false)
                    })
                    .and_then(|r| r["id"].as_str().map(|s| s.to_string()))
                    .ok_or_else(|| format!("There is no role called '{role}'."))?;
                let v = api
                    .json(
                        "POST",
                        "/api/users",
                        Some(json!({"name": name, "email": email, "role_id": rid})),
                    )
                    .await?;
                let _ = writeln!(
                    out,
                    "Invite code (shown once): {}",
                    v["invite_code"].as_str().unwrap_or("")
                );
            }
        },
    }
    Ok(())
}

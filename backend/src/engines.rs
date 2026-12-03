//! Working features that use connected providers: sending email, AI assistant chat, sequences with
//! automatic follow-ups, domain health, contract milestones with payment links, calls and meetings.
//! Every call goes to the provider through the address in `ProviderUrls` (the real API in production).

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc, Weekday};
use serde_json::{json, Map, Value};
use uuid::Uuid;

use crate::app::{App, Ctx};
use crate::error::{bad, AppError, Res};

fn msg_of(body: &Value) -> String {
    let m = body
        .pointer("/error/message")
        .or(body.get("message"))
        .or(body.pointer("/errors/0/message"))
        .or(body.get("error_description"))
        .or(body.get("error"))
        .and_then(|v| v.as_str())
        .unwrap_or("the provider refused the request");
    m.chars().filter(|c| !c.is_control()).take(200).collect()
}
async fn read(resp: reqwest::Response) -> Result<(Value, reqwest::header::HeaderMap), String> {
    let st = resp.status();
    let h = resp.headers().clone();
    let text = resp.text().await.unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(json!({}));
    if st.is_success() {
        Ok((v, h))
    } else {
        Err(format!("{} (status {})", msg_of(&v), st.as_u16()))
    }
}
fn net(e: reqwest::Error) -> String {
    format!("could not reach the provider ({})", e.without_url())
}

// ======================= email =======================
impl App {
    /// Send one email through the connected email provider. Returns the provider's message id (may be empty).
    pub async fn mail_send(
        &self,
        ctx: &Ctx,
        to: &str,
        subject: &str,
        body: &str,
        reply_to: Option<&str>,
    ) -> Res<String> {
        if !shared::valid_email(to) {
            return bad("The To address is not a valid email address.");
        }
        if subject.trim().is_empty() {
            return bad("Enter a subject.");
        }
        let (prov, sec, cfg) = self.integration_use(ctx, "email").await?;
        let from_email = cfg
            .get("from_email")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let from_name = cfg
            .get("from_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let from = if from_name.is_empty() {
            from_email.clone()
        } else {
            format!("{from_name} <{from_email}>")
        };
        let key = sec
            .get("api_key")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let u = |id: &str, d: &str| self.urls.base(id, d);
        let need_from = || -> Res<()> {
            if from_email.is_empty() {
                bad("Set the From address first: Settings, Integrations, Email provider, Configure.")
            } else {
                Ok(())
            }
        };
        let res: Result<String, String> = match prov.as_str() {
            "sendgrid" => {
                need_from()?;
                let mut payload = json!({"personalizations": [{"to": [{"email": to}]}], "from": {"email": from_email, "name": from_name}, "subject": subject, "content": [{"type": "text/plain", "value": body}]});
                if let Some(r) = reply_to {
                    payload["headers"] = json!({"In-Reply-To": r, "References": r});
                }
                match self
                    .http
                    .post(format!(
                        "{}/v3/mail/send",
                        u("sendgrid", "https://api.sendgrid.com")
                    ))
                    .bearer_auth(&key)
                    .json(&payload)
                    .send()
                    .await
                {
                    Ok(r) => read(r).await.map(|(_, h)| {
                        h.get("x-message-id")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("")
                            .to_string()
                    }),
                    Err(e) => Err(net(e)),
                }
            }
            "resend" => {
                need_from()?;
                let mut payload =
                    json!({"from": from, "to": [to], "subject": subject, "text": body});
                if let Some(r) = reply_to {
                    payload["headers"] = json!({"In-Reply-To": r, "References": r});
                }
                match self
                    .http
                    .post(format!("{}/emails", u("resend", "https://api.resend.com")))
                    .bearer_auth(&key)
                    .json(&payload)
                    .send()
                    .await
                {
                    Ok(r) => read(r)
                        .await
                        .map(|(v, _)| v["id"].as_str().unwrap_or("").to_string()),
                    Err(e) => Err(net(e)),
                }
            }
            "mailgun" => {
                need_from()?;
                let domain = sec.get("domain").and_then(|v| v.as_str()).unwrap_or("");
                let mut form = vec![
                    ("from", from.clone()),
                    ("to", to.to_string()),
                    ("subject", subject.to_string()),
                    ("text", body.to_string()),
                ];
                if let Some(r) = reply_to {
                    form.push(("h:In-Reply-To", r.to_string()));
                }
                match self
                    .http
                    .post(format!(
                        "{}/v3/{}/messages",
                        u("mailgun", "https://api.mailgun.net"),
                        domain
                    ))
                    .basic_auth("api", Some(&key))
                    .form(&form)
                    .send()
                    .await
                {
                    Ok(r) => read(r)
                        .await
                        .map(|(v, _)| v["id"].as_str().unwrap_or("").to_string()),
                    Err(e) => Err(net(e)),
                }
            }
            "gmail" | "outlook" => {
                let mut token = sec
                    .get("access_token")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let mut last: Result<String, String> = Err("not sent".into());
                for attempt in 0..2 {
                    last = self
                        .oauth_mail(&prov, &token, &from, to, subject, body, reply_to)
                        .await;
                    if last.is_ok()
                        || attempt == 1
                        || !last
                            .as_ref()
                            .err()
                            .map(|e| e.contains("401"))
                            .unwrap_or(false)
                    {
                        break;
                    }
                    token = self.oauth_refresh(ctx, "email").await?.1["access_token"]
                        .as_str()
                        .unwrap_or("")
                        .to_string();
                }
                last
            }
            _ => return bad("This email provider cannot send yet."),
        };
        res.map_err(|e| {
            AppError::BadRequest(format!("The email provider did not send the message: {e}"))
        })
    }

    async fn oauth_mail(
        &self,
        prov: &str,
        token: &str,
        from: &str,
        to: &str,
        subject: &str,
        body: &str,
        reply_to: Option<&str>,
    ) -> Result<String, String> {
        if prov == "gmail" {
            use base64::Engine;
            let mut raw = format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n");
            if let Some(r) = reply_to {
                raw.push_str(&format!("In-Reply-To: {r}\r\nReferences: {r}\r\n"));
            }
            raw.push_str("\r\n");
            raw.push_str(body);
            let enc = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(raw.as_bytes());
            let r = self
                .http
                .post(format!(
                    "{}/gmail/v1/users/me/messages/send",
                    self.urls.base("gmail", "https://gmail.googleapis.com")
                ))
                .bearer_auth(token)
                .json(&json!({"raw": enc}))
                .send()
                .await
                .map_err(net)?;
            read(r)
                .await
                .map(|(v, _)| v["id"].as_str().unwrap_or("").to_string())
        } else {
            let payload = json!({"message": {"subject": subject, "body": {"contentType": "Text", "content": body}, "toRecipients": [{"emailAddress": {"address": to}}]}, "saveToSentItems": true});
            let r = self
                .http
                .post(format!(
                    "{}/v1.0/me/sendMail",
                    self.urls.base("outlook", "https://graph.microsoft.com")
                ))
                .bearer_auth(token)
                .json(&payload)
                .send()
                .await
                .map_err(net)?;
            read(r).await.map(|_| String::new())
        }
    }

    /// Send the email saved on the Emails page and mark it Sent (or Failed with the reason).
    pub async fn email_record_send(&self, ctx: &Ctx, id: Uuid) -> Res<Value> {
        ctx.require("emails", "edit")?;
        let row = self.get(ctx, "emails", id).await?;
        let g = |k: &str| {
            row.data
                .get(k)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        if g("status") == "Sent" || g("status") == "Replied" {
            return bad("This email was already sent.");
        }
        let result = self
            .mail_send(ctx, &g("to"), &g("subject"), &g("message"), None)
            .await;
        let mut data: Map<String, Value> = row.data.clone();
        match &result {
            Ok(_) => {
                data.insert("status".into(), json!("Sent"));
                data.insert(
                    "date".into(),
                    json!(Utc::now().format("%Y-%m-%d").to_string()),
                );
                data.remove("error");
            }
            Err(e) => {
                data.insert("status".into(), json!("Failed"));
                data.insert("error".into(), json!(e.to_string()));
            }
        }
        // `error` is not a column of the Emails page, so keep it out of the saved record.
        let reason = data.remove("error");
        self.update(ctx, "emails", id, &data, row.row_version)
            .await?;
        match result {
            Ok(mid) => Ok(json!({"sent": true, "message_id": mid})),
            Err(e) => Err(AppError::BadRequest(
                reason
                    .and_then(|r| r.as_str().map(|s| s.to_string()))
                    .unwrap_or_else(|| e.to_string()),
            )),
        }
    }
}

// ======================= AI assistant =======================
const DEFAULT_MODELS: [(&str, &str); 2] = [
    ("anthropic", "claude-sonnet-4-5"),
    ("openai", "gpt-4o-mini"),
];

impl App {
    /// One chat turn: system prompt + the last messages + the new message, sent to the connected AI text provider.
    pub async fn assistant_chat(&self, ctx: &Ctx, message: &str) -> Res<Value> {
        ctx.require("assistant", "view")?;
        let message = message.trim();
        if message.is_empty() {
            return bad("Write a message first.");
        }
        if message.chars().count() > 8000 {
            return bad("The message is too long (8000 characters at most).");
        }
        let (prov, sec, cfg) = self.integration_use(ctx, "llm").await.map_err(|_| {
            AppError::BadRequest(
                "No AI text provider is connected. Connect one in Settings, Integrations.".into(),
            )
        })?;
        let ai = self.setting(ctx, "ai").await?;
        if let Some(limit) = ai
            .get("monthlyLimit")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|l| *l > 0)
        {
            let mut tx = self.tx(ctx).await?;
            let used: Option<i64> = sqlx::query_scalar("select sum(input_tokens + output_tokens)::bigint from ai_usage where at > now() - interval '30 days'").fetch_one(&mut *tx).await?;
            tx.commit().await?;
            if used.unwrap_or(0) >= limit {
                return bad("The monthly AI token limit has been reached. An Owner can raise it in Settings, AI Assistant.");
            }
        }
        let mut system = self.prompt_get(ctx).await?["effective"]
            .as_str()
            .unwrap_or("")
            .to_string();
        // saved Company Details are context about the user's own business
        let company = self.setting(ctx, "company").await.unwrap_or_default();
        let details: Vec<String> = [
            ("name", "Company name"),
            ("website", "Website"),
            ("industry", "Industry"),
            ("description", "Description"),
            ("products", "Products and services"),
            ("audience", "Target audience"),
            ("targetIndustries", "Target industries"),
            ("size", "Company size"),
            ("model", "Business model"),
            ("markets", "Main markets"),
            ("location", "Location"),
            ("usp", "Unique selling points"),
            ("advantages", "Competitive advantages"),
        ]
        .iter()
        .filter_map(|(k, l)| {
            let v = company
                .get(*k)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            (!v.is_empty()).then(|| format!("- {l}: {v}"))
        })
        .collect();
        for (k, l) in [("tone", "Tone"), ("length", "Response length")] {
            if let Some(v) = ai.get(k).and_then(|v| v.as_str()).filter(|v| !v.is_empty()) {
                system.push_str(&format!(
                    "
{l}: {v}."
                ));
            }
        }
        if ai.get("useCompany").and_then(|v| v.as_bool()) != Some(false) && !details.is_empty() {
            system.push_str(&format!(
                "

Company Details (saved by the user):
{}",
                details.join(
                    "
"
                )
            ));
        }
        let mut tx = self.tx(ctx).await?;
        let hist: Vec<(String, String)> = sqlx::query_as("select role, content from (select role, content, at from chat_messages where user_id = $1 order by at desc limit 20) t order by at").bind(ctx.user).fetch_all(&mut *tx).await?;
        tx.commit().await?;
        let model = cfg
            .get("model")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .or_else(|| {
                ai.get("model")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
            })
            .or_else(|| {
                DEFAULT_MODELS
                    .iter()
                    .find(|(p, _)| *p == prov)
                    .map(|(_, m)| m.to_string())
            })
            .unwrap_or_default();
        let key = sec
            .get("api_key")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let mut msgs: Vec<Value> = hist
            .iter()
            .map(|(r, c)| json!({"role": r, "content": c}))
            .collect();
        msgs.push(json!({"role": "user", "content": message}));
        let (reply, tin, tout) = match prov.as_str() {
            "anthropic" => {
                let r = self.http.post(format!("{}/v1/messages", self.urls.base("anthropic", "https://api.anthropic.com"))).header("x-api-key", &key).header("anthropic-version", "2023-06-01")
                    .json(&json!({"model": model, "max_tokens": 1024, "system": system, "messages": msgs})).send().await.map_err(|e| AppError::BadRequest(net(e)))?;
                let (v, _) = read(r).await.map_err(|e| {
                    AppError::BadRequest(format!("The AI provider did not answer: {e}"))
                })?;
                let text = v["content"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|b| b["text"].as_str())
                            .collect::<Vec<_>>()
                            .join("")
                    })
                    .unwrap_or_default();
                (
                    text,
                    v["usage"]["input_tokens"].as_i64().unwrap_or(0),
                    v["usage"]["output_tokens"].as_i64().unwrap_or(0),
                )
            }
            "openai" => {
                let mut all = vec![json!({"role": "system", "content": system})];
                all.extend(msgs);
                let r = self
                    .http
                    .post(format!(
                        "{}/v1/chat/completions",
                        self.urls.base("openai", "https://api.openai.com")
                    ))
                    .bearer_auth(&key)
                    .json(&json!({"model": model, "messages": all}))
                    .send()
                    .await
                    .map_err(|e| AppError::BadRequest(net(e)))?;
                let (v, _) = read(r).await.map_err(|e| {
                    AppError::BadRequest(format!("The AI provider did not answer: {e}"))
                })?;
                (
                    v.pointer("/choices/0/message/content")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    v["usage"]["prompt_tokens"].as_i64().unwrap_or(0),
                    v["usage"]["completion_tokens"].as_i64().unwrap_or(0),
                )
            }
            _ => return bad("This AI provider is not supported."),
        };
        if reply.trim().is_empty() {
            return bad("The AI provider returned an empty answer.");
        }
        let mut tx = self.tx(ctx).await?;
        for (role, content) in [("user", message), ("assistant", reply.as_str())] {
            sqlx::query("insert into chat_messages (id, tenant_id, user_id, role, content) values ($1,$2,$3,$4,$5)").bind(Uuid::new_v4()).bind(ctx.tenant).bind(ctx.user).bind(role).bind(content).execute(&mut *tx).await?;
        }
        sqlx::query("insert into ai_usage (tenant_id, user_id, kind, model, input_tokens, output_tokens) values ($1,$2,'chat',$3,$4,$5)").bind(ctx.tenant).bind(ctx.user).bind(&model).bind(tin).bind(tout).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(json!({"reply": reply, "model": model, "input_tokens": tin, "output_tokens": tout}))
    }

    pub async fn assistant_history(&self, ctx: &Ctx) -> Res<Value> {
        ctx.require("assistant", "view")?;
        let mut tx = self.tx(ctx).await?;
        let rows: Vec<(String, String, DateTime<Utc>)> = sqlx::query_as("select role, content, at from chat_messages where user_id = $1 order by at desc limit 100").bind(ctx.user).fetch_all(&mut *tx).await?;
        tx.commit().await?;
        Ok(Value::Array(
            rows.into_iter()
                .rev()
                .map(|(r, c, a)| json!({"role": r, "content": c, "at": a.to_rfc3339()}))
                .collect(),
        ))
    }
    pub async fn assistant_clear(&self, ctx: &Ctx) -> Res<()> {
        ctx.require("assistant", "view")?;
        let mut tx = self.tx(ctx).await?;
        sqlx::query("delete from chat_messages where user_id = $1")
            .bind(ctx.user)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

// ======================= sequences =======================
fn add_wait(from: DateTime<Utc>, value: i64, unit: &str, business: bool) -> DateTime<Utc> {
    let mut t = match unit {
        "hours" => from + Duration::hours(value),
        "weeks" => from + Duration::weeks(value),
        _ => from + Duration::days(value),
    };
    // Business days only apply to days and weeks: a result on a weekend moves to Monday.
    if business && unit != "hours" {
        while matches!(t.weekday(), Weekday::Sat | Weekday::Sun) {
            t += Duration::days(1);
        }
    }
    t
}
fn merge(text: &str, person: &Map<String, Value>) -> String {
    let name = person.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let first = name.split_whitespace().next().unwrap_or("");
    let mut out = text.to_string();
    for (k, v) in [
        ("first_name", first.to_string()),
        ("name", name.to_string()),
        (
            "company",
            person
                .get("company")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
        ),
        (
            "job_title",
            person
                .get("job_title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
        ),
    ] {
        out = out.replace(&format!("{{{{{k}}}}}"), &v);
    }
    out
}

impl App {
    pub async fn steps_list(&self, ctx: &Ctx, seq: Uuid) -> Res<Value> {
        ctx.require("sequences", "view")?;
        self.get(ctx, "sequences", seq).await?;
        let mut tx = self.tx(ctx).await?;
        let rows: Vec<(Uuid, i32, String, i32, String, bool, String, String, String, bool)> = sqlx::query_as("select id, position, name, wait_value, wait_unit, business_days, run_when, subject, body, reply_to_previous from sequence_steps where sequence_id = $1 order by position").bind(seq).fetch_all(&mut *tx).await?;
        tx.commit().await?;
        Ok(Value::Array(rows.into_iter().map(|r| json!({"id": r.0, "position": r.1, "name": r.2, "wait_value": r.3, "wait_unit": r.4, "business_days": r.5, "run_when": r.6, "subject": r.7, "body": r.8, "reply_to_previous": r.9})).collect()))
    }

    /// Replace all steps of a sequence. Checks every field and updates the "Steps" count of the record.
    pub async fn steps_save(&self, ctx: &Ctx, seq: Uuid, steps: &[Value]) -> Res<Value> {
        ctx.require("sequences", "edit")?;
        if steps.len() > 20 {
            return bad("A sequence can have at most 20 steps.");
        }
        let row = self.get(ctx, "sequences", seq).await?;
        let mut clean = vec![];
        for (i, s) in steps.iter().enumerate() {
            let g = |k: &str| {
                s.get(k)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string()
            };
            let n = i + 1;
            if g("name").is_empty() {
                return bad(format!("Step {n}: enter a step name."));
            }
            let wait = s.get("wait_value").and_then(|v| v.as_i64()).unwrap_or(-1);
            if !(0..=365).contains(&wait) {
                return bad(format!(
                    "Step {n}: the wait must be a whole number from 0 to 365."
                ));
            }
            let unit = if g("wait_unit").is_empty() {
                "days".to_string()
            } else {
                g("wait_unit")
            };
            if !["hours", "days", "weeks"].contains(&unit.as_str()) {
                return bad(format!("Step {n}: choose hours, days or weeks."));
            }
            let when = if g("run_when").is_empty() {
                "no_reply".to_string()
            } else {
                g("run_when")
            };
            if !["always", "no_reply"].contains(&when.as_str()) {
                return bad(format!("Step {n}: choose when this step runs."));
            }
            let reply = s
                .get("reply_to_previous")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if g("body").is_empty() {
                return bad(format!("Step {n}: write the email."));
            }
            if g("subject").is_empty() && !(reply && n > 1) {
                return bad(format!("Step {n}: enter a subject."));
            }
            if reply && n == 1 {
                return bad("Step 1 cannot reply to a previous email.");
            }
            clean.push((
                n as i32,
                g("name"),
                wait as i32,
                unit,
                s.get("business_days")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true),
                when,
                g("subject"),
                g("body"),
                reply,
            ));
        }
        let mut tx = self.tx(ctx).await?;
        sqlx::query("delete from sequence_steps where sequence_id = $1")
            .bind(seq)
            .execute(&mut *tx)
            .await?;
        for c in &clean {
            sqlx::query("insert into sequence_steps (id, tenant_id, sequence_id, position, name, wait_value, wait_unit, business_days, run_when, subject, body, reply_to_previous) values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)")
                .bind(Uuid::new_v4()).bind(ctx.tenant).bind(seq).bind(c.0).bind(&c.1).bind(c.2).bind(&c.3).bind(c.4).bind(&c.5).bind(&c.6).bind(&c.7).bind(c.8).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        let mut data = row.data.clone();
        data.insert("steps".into(), json!(clean.len()));
        self.update(ctx, "sequences", seq, &data, row.row_version)
            .await?;
        Ok(json!({"steps": clean.len()}))
    }

    /// Put people into a sequence. The first step is due now (after its own wait).
    pub async fn sequence_enroll(&self, ctx: &Ctx, seq: Uuid, people: &[Uuid]) -> Res<Value> {
        ctx.require("sequences", "edit")?;
        let seq_row = self.get(ctx, "sequences", seq).await?;
        if seq_row.data.get("status").and_then(|v| v.as_str()) == Some("Archived") {
            return bad("This sequence is archived.");
        }
        let mut tx = self.tx(ctx).await?;
        let first: Option<(i32, String, bool)> = sqlx::query_as("select wait_value, wait_unit, business_days from sequence_steps where sequence_id = $1 and position = 1").bind(seq).fetch_optional(&mut *tx).await?;
        let Some((wv, wu, bd)) = first else {
            return bad("Add at least one step before enrolling people.");
        };
        let (mut added, mut skipped, mut queued) = (0, vec![], vec![]);
        for p in people {
            let person: Option<Value> = sqlx::query_scalar(
                "select data from records where id = $1 and resource = 'people'",
            )
            .bind(p)
            .fetch_optional(&mut *tx)
            .await?;
            let Some(person) = person else {
                skipped.push(format!("{p}: person not found"));
                continue;
            };
            let email = person.get("email").and_then(|v| v.as_str()).unwrap_or("");
            if !shared::valid_email(email) {
                skipped.push(format!(
                    "{}: no valid email",
                    person.get("name").and_then(|v| v.as_str()).unwrap_or("?")
                ));
                continue;
            }
            if matches!(
                person.get("status").and_then(|v| v.as_str()),
                Some("Do not contact") | Some("Not interested")
            ) {
                skipped.push(format!(
                    "{}: marked {}",
                    person["name"].as_str().unwrap_or("?"),
                    person["status"].as_str().unwrap_or("")
                ));
                continue;
            }
            let (eid, at) = (Uuid::new_v4(), add_wait(Utc::now(), wv as i64, &wu, bd));
            let n = sqlx::query("insert into enrollments (id, tenant_id, sequence_id, person_id, next_at) values ($1,$2,$3,$4,$5) on conflict (sequence_id, person_id) do nothing")
                .bind(eid).bind(ctx.tenant).bind(seq).bind(p).bind(at).execute(&mut *tx).await?.rows_affected();
            if n == 1 {
                queued.push((eid, at));
                added += 1
            } else {
                skipped.push(format!(
                    "{}: already enrolled",
                    person["name"].as_str().unwrap_or("?")
                ));
            }
        }
        let total: i64 =
            sqlx::query_scalar("select count(*) from enrollments where sequence_id = $1")
                .bind(seq)
                .fetch_one(&mut *tx)
                .await?;
        tx.commit().await?;
        for (eid, at) in queued {
            self.queue_set(eid, ctx.tenant, Some(at)).await?;
        }
        let mut data = seq_row.data.clone();
        data.insert("enrolled".into(), json!(total));
        self.update(
            ctx,
            "sequences",
            seq,
            &data,
            self.get(ctx, "sequences", seq).await?.row_version,
        )
        .await?;
        Ok(json!({"enrolled": added, "skipped": skipped}))
    }

    /// Stop one person's follow-ups because they replied.
    pub async fn sequence_mark_replied(&self, ctx: &Ctx, person: Uuid) -> Res<u64> {
        ctx.require("sequences", "edit")?;
        let mut tx = self.tx(ctx).await?;
        self.get(ctx, "people", person).await?;
        let ids: Vec<Uuid> = sqlx::query_scalar("update enrollments set state = 'replied' where person_id = $1 and state = 'active' returning id").bind(person).fetch_all(&mut *tx).await?;
        tx.commit().await?;
        for id in &ids {
            self.queue_set(*id, ctx.tenant, None).await?;
        }
        Ok(ids.len() as u64)
    }

    /// Put an enrollment in the due queue (Some) or take it out (None).
    pub(crate) async fn queue_set(
        &self,
        id: Uuid,
        tenant: Uuid,
        at: Option<DateTime<Utc>>,
    ) -> Res<()> {
        match at {
            Some(at) => {
                sqlx::query("insert into sequence_queue (enrollment_id, tenant_id, next_at) values ($1,$2,$3) on conflict (enrollment_id) do update set next_at = excluded.next_at").bind(id).bind(tenant).bind(at).execute(&self.pool).await?;
            }
            None => {
                sqlx::query("delete from sequence_queue where enrollment_id = $1")
                    .bind(id)
                    .execute(&self.pool)
                    .await?;
            }
        }
        Ok(())
    }

    /// Send every step that is due, for all companies (or one company when `only` is set).
    /// Called by the server once a minute and by tests. Returns how many emails were sent.
    pub async fn sequences_run_due(&self) -> Res<usize> {
        self.sequences_run_due_for(None).await
    }

    pub async fn sequences_run_due_for(&self, only: Option<Uuid>) -> Res<usize> {
        let due: Vec<(Uuid, Uuid)> = sqlx::query_as("select enrollment_id, tenant_id from sequence_queue where next_at <= now() and ($1::uuid is null or tenant_id = $1) order by next_at limit 100").bind(only).fetch_all(&self.pool).await?;
        let mut sent = 0;
        for (id, tenant) in due {
            let ctx = self.system_ctx(tenant);
            match self.run_enrollment(&ctx, id).await {
                Ok(true) => sent += 1,
                Ok(false) => {}
                Err(e) => {
                    // A problem (for example no email provider) stops this person's sequence with the reason, so nothing is retried blindly.
                    let mut tx = self.tx(&ctx).await?;
                    sqlx::query(
                        "update enrollments set state = 'failed', last_error = $2 where id = $1",
                    )
                    .bind(id)
                    .bind(e.to_string())
                    .execute(&mut *tx)
                    .await?;
                    tx.commit().await?;
                    self.queue_set(id, tenant, None).await?;
                }
            }
        }
        Ok(sent)
    }

    async fn run_enrollment(&self, ctx: &Ctx, id: Uuid) -> Res<bool> {
        let mut tx = self.tx(ctx).await?;
        let en: Option<(i32, String, Uuid, Uuid)> = sqlx::query_as("select next_step, last_message_id, sequence_id, person_id from enrollments where id = $1 and state = 'active' for update").bind(id).fetch_optional(&mut *tx).await?;
        let Some((pos, last_mid, seq, person)) = en else {
            tx.commit().await?;
            self.queue_set(id, ctx.tenant, None).await?;
            return Ok(false);
        };
        tx.commit().await?;
        let mut tx = self.tx(ctx).await?;
        let seq_status: Option<String> =
            sqlx::query_scalar("select data->>'status' from records where id = $1")
                .bind(seq)
                .fetch_optional(&mut *tx)
                .await?
                .flatten();
        if matches!(
            seq_status.as_deref(),
            Some("Paused") | Some("Draft") | Some("Archived") | Some("Completed")
        ) {
            tx.commit().await?;
            self.queue_set(id, ctx.tenant, Some(Utc::now() + Duration::minutes(5)))
                .await?;
            return Ok(false);
        }
        let step: Option<(String, String, bool, String, bool, i32, String, bool)> = sqlx::query_as("select subject, body, reply_to_previous, run_when, business_days, wait_value, wait_unit, false from sequence_steps where sequence_id = $1 and position = $2").bind(seq).bind(pos).fetch_optional(&mut *tx).await?;
        let person_data: Option<Value> =
            sqlx::query_scalar("select data from records where id = $1")
                .bind(person)
                .fetch_optional(&mut *tx)
                .await?;
        let Some((subject, body, reply, run_when, _, _, _, _)) = step else {
            sqlx::query("update enrollments set state = 'done' where id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
            self.queue_set(id, ctx.tenant, None).await?;
            return Ok(false);
        };
        let Some(pd) = person_data.and_then(|v| v.as_object().cloned()) else {
            sqlx::query("update enrollments set state = 'stopped', last_error = 'The person was deleted.' where id = $1").bind(id).execute(&mut *tx).await?;
            tx.commit().await?;
            self.queue_set(id, ctx.tenant, None).await?;
            return Ok(false);
        };
        let status = pd.get("status").and_then(|v| v.as_str()).unwrap_or("");
        if matches!(
            status,
            "Replied" | "Meeting booked" | "Not interested" | "Do not contact"
        ) && run_when != "always"
            || matches!(status, "Not interested" | "Do not contact")
        {
            sqlx::query("update enrollments set state = $2 where id = $1")
                .bind(id)
                .bind(if status == "Replied" || status == "Meeting booked" {
                    "replied"
                } else {
                    "stopped"
                })
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
            self.queue_set(id, ctx.tenant, None).await?;
            return Ok(false);
        }
        tx.commit().await?;
        let to = pd
            .get("email")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let subj = if reply && !last_mid.is_empty() || reply {
            format!("Re: {}", merge(&self.first_subject(ctx, seq).await?, &pd))
        } else {
            merge(&subject, &pd)
        };
        let mid = self
            .mail_send(
                ctx,
                &to,
                &subj,
                &merge(&body, &pd),
                if reply && !last_mid.is_empty() {
                    Some(last_mid.as_str())
                } else {
                    None
                },
            )
            .await?;
        // Record the email on the Emails page.
        let mut data = Map::new();
        data.insert("to".into(), json!(to));
        data.insert("subject".into(), json!(subj));
        data.insert("message".into(), json!(merge(&body, &pd)));
        data.insert(
            "date".into(),
            json!(Utc::now().format("%Y-%m-%d").to_string()),
        );
        data.insert("status".into(), json!("Sent"));
        if let Some(name) = self
            .get(ctx, "sequences", seq)
            .await?
            .data
            .get("sequence")
            .and_then(|v| v.as_str())
        {
            data.insert("campaign".into(), json!(name));
        }
        let _ = self.create(ctx, "emails", &data).await;
        let mut tx = self.tx(ctx).await?;
        let next: Option<(i32, String, bool)> = sqlx::query_as("select wait_value, wait_unit, business_days from sequence_steps where sequence_id = $1 and position = $2").bind(seq).bind(pos + 1).fetch_optional(&mut *tx).await?;
        match next {
            Some((wv, wu, bd)) => {
                let at = add_wait(Utc::now(), wv as i64, &wu, bd);
                sqlx::query("update enrollments set next_step = $2, next_at = $3, last_message_id = $4 where id = $1").bind(id).bind(pos + 1).bind(at).bind(if mid.is_empty() { last_mid } else { mid }).execute(&mut *tx).await?;
                tx.commit().await?;
                self.queue_set(id, ctx.tenant, Some(at)).await?;
                return Ok(true);
            }
            None => {
                sqlx::query(
                    "update enrollments set state = 'done', last_message_id = $2 where id = $1",
                )
                .bind(id)
                .bind(mid)
                .execute(&mut *tx)
                .await?;
                tx.commit().await?;
                self.queue_set(id, ctx.tenant, None).await?;
                return Ok(true);
            }
        }
        #[allow(unreachable_code)]
        tx.commit().await?;
        Ok(true)
    }

    async fn first_subject(&self, ctx: &Ctx, seq: Uuid) -> Res<String> {
        let mut tx = self.tx(ctx).await?;
        let s: Option<String> = sqlx::query_scalar("select subject from sequence_steps where sequence_id = $1 and subject <> '' order by position limit 1").bind(seq).fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        Ok(s.unwrap_or_default())
    }

    /// Find people by email address (used when enrolling by email). Unknown addresses are returned separately.
    pub async fn people_by_email(
        &self,
        ctx: &Ctx,
        emails: &[String],
    ) -> Res<(Vec<Uuid>, Vec<String>)> {
        ctx.require("people", "view")?;
        let wanted: Vec<String> = emails
            .iter()
            .map(|e| e.trim().to_lowercase())
            .filter(|e| !e.is_empty())
            .collect();
        let mut tx = self.tx(ctx).await?;
        let rows: Vec<(Uuid, String)> = sqlx::query_as("select id, lower(data->>'email') from records where resource = 'people' and lower(data->>'email') = any($1)").bind(&wanted).fetch_all(&mut *tx).await?;
        tx.commit().await?;
        let missing = wanted
            .iter()
            .filter(|e| !rows.iter().any(|r| &r.1 == *e))
            .cloned()
            .collect();
        Ok((rows.into_iter().map(|r| r.0).collect(), missing))
    }

    pub async fn enrollments_list(&self, ctx: &Ctx, seq: Uuid) -> Res<Value> {
        ctx.require("sequences", "view")?;
        self.get(ctx, "sequences", seq).await?;
        let mut tx = self.tx(ctx).await?;
        let rows: Vec<(Uuid, Option<String>, i32, DateTime<Utc>, String, String)> = sqlx::query_as("select e.person_id, r.data->>'name', e.next_step, e.next_at, e.state, e.last_error from enrollments e left join records r on r.id = e.person_id where e.sequence_id = $1 order by e.created_at").bind(seq).fetch_all(&mut *tx).await?;
        tx.commit().await?;
        Ok(Value::Array(rows.into_iter().map(|r| json!({"person_id": r.0, "name": r.1, "next_step": r.2, "next_at": r.3.to_rfc3339(), "state": r.4, "error": r.5})).collect()))
    }
}

// ======================= domain health =======================
/// Look up TXT records for a name. Real DNS in production; replaced in tests.
pub type TxtLookup = std::sync::Arc<
    dyn Fn(
            String,
        ) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = Result<Vec<String>, String>> + Send>,
        > + Send
        + Sync,
>;

pub fn system_txt_lookup() -> TxtLookup {
    use hickory_resolver::TokioResolver;
    std::sync::Arc::new(|name: String| {
        Box::pin(async move {
            let resolver = TokioResolver::builder_tokio()
                .map_err(|e| e.to_string())?
                .build();
            match resolver.txt_lookup(name).await {
                Ok(l) => Ok(l
                    .iter()
                    .map(|t| {
                        t.txt_data()
                            .iter()
                            .map(|b| String::from_utf8_lossy(b).to_string())
                            .collect::<String>()
                    })
                    .collect()),
                Err(e) if e.is_no_records_found() => Ok(vec![]),
                Err(e) => Err(e.to_string()),
            }
        })
    })
}

pub struct DomainReport {
    pub spf: String,
    pub dkim: String,
    pub dmarc: String,
    pub reputation: String,
    pub notes: Vec<String>,
}

pub async fn check_domain(domain: &str, txt: &TxtLookup) -> Result<DomainReport, String> {
    let get = |n: String| {
        let t = txt.clone();
        async move { t(n).await }
    };
    let apex = get(domain.to_string()).await?;
    let spf_recs: Vec<&String> = apex
        .iter()
        .filter(|t| t.to_lowercase().starts_with("v=spf1"))
        .collect();
    let mut notes = vec![];
    let spf = match spf_recs.len() {
        0 => {
            notes.push("No SPF record. Add a TXT record starting with v=spf1.".to_string());
            "Missing".to_string()
        }
        1 => {
            let r = spf_recs[0].to_lowercase();
            if r.ends_with("-all") || r.ends_with("~all") {
                "Pass".to_string()
            } else {
                notes.push("The SPF record does not end with ~all or -all.".into());
                "Weak".to_string()
            }
        }
        _ => {
            notes.push("More than one SPF record. Only one is allowed.".into());
            "Invalid".to_string()
        }
    };
    let dmarc_recs = get(format!("_dmarc.{domain}")).await?;
    let dmarc = match dmarc_recs
        .iter()
        .find(|t| t.to_lowercase().starts_with("v=dmarc1"))
    {
        None => {
            notes.push("No DMARC record at _dmarc.".to_string() + domain);
            "Missing".to_string()
        }
        Some(r) => {
            let l = r.to_lowercase().replace(' ', "");
            if l.contains("p=none") {
                notes.push("DMARC policy is p=none (monitoring only).".into());
                "Monitoring".into()
            } else {
                "Pass".into()
            }
        }
    };
    let mut dkim = "Not found".to_string();
    for sel in [
        "default",
        "google",
        "selector1",
        "selector2",
        "s1",
        "s2",
        "k1",
        "mail",
        "dkim",
        "resend",
        "mandrill",
        "smtp",
    ] {
        let recs = get(format!("{sel}._domainkey.{domain}"))
            .await
            .unwrap_or_default();
        if recs
            .iter()
            .any(|t| t.to_lowercase().contains("v=dkim1") || t.to_lowercase().contains("p="))
        {
            dkim = format!("Pass ({sel})");
            break;
        }
    }
    if dkim == "Not found" {
        notes.push("No DKIM key found at common selector names. If your provider uses another selector this check cannot see it.".into());
    }
    let good = [spf == "Pass", dmarc == "Pass", dkim.starts_with("Pass")]
        .iter()
        .filter(|b| **b)
        .count();
    let partial = [spf == "Weak", dmarc == "Monitoring"]
        .iter()
        .filter(|b| **b)
        .count();
    let reputation = match (good, partial) {
        (3, _) => "Good",
        (2, _) | (1, 1..) | (0, 2) => "Fair",
        _ => "Poor",
    }
    .to_string();
    Ok(DomainReport {
        spf,
        dkim,
        dmarc,
        reputation,
        notes,
    })
}

impl App {
    /// Run the DNS checks for a Domain Health record and save SPF, DKIM, Reputation (and DMARC, notes in the extra fields).
    pub async fn domain_check(&self, ctx: &Ctx, id: Uuid) -> Res<Value> {
        ctx.require("sequences", "edit")?;
        let row = self.get(ctx, "domains", id).await?;
        let domain = row
            .data
            .get("domain")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_lowercase();
        if domain.is_empty() || !domain.contains('.') || domain.contains(char::is_whitespace) {
            return bad("Enter a valid domain, for example example.com.");
        }
        let rep = check_domain(&domain, &self.txt)
            .await
            .map_err(|e| AppError::BadRequest(format!("The DNS lookup failed: {e}")))?;
        let mut data = row.data.clone();
        data.insert("spf".into(), json!(rep.spf));
        data.insert("dkim".into(), json!(rep.dkim));
        data.insert("reputation".into(), json!(rep.reputation));
        self.update(ctx, "domains", id, &data, row.row_version)
            .await?;
        Ok(
            json!({"domain": domain, "spf": rep.spf, "dkim": rep.dkim, "dmarc": rep.dmarc, "reputation": rep.reputation, "notes": rep.notes}),
        )
    }
}

// ======================= contracts, milestones, payments =======================
impl App {
    pub async fn milestones_list(&self, ctx: &Ctx, contract: Uuid) -> Res<Value> {
        ctx.require("contracts", "view")?;
        self.get(ctx, "contracts", contract).await?;
        let mut tx = self.tx(ctx).await?;
        let rows: Vec<(Uuid, String, i64, String, Option<NaiveDate>, String, String)> = sqlx::query_as("select id, title, amount_cents, currency, due, state, payment_url from milestones where contract_id = $1 order by due nulls last, created_at").bind(contract).fetch_all(&mut *tx).await?;
        tx.commit().await?;
        Ok(Value::Array(rows.into_iter().map(|r| json!({"id": r.0, "title": r.1, "amount_cents": r.2, "currency": r.3, "due": r.4.map(|d| d.to_string()), "state": r.5, "payment_url": r.6})).collect()))
    }

    pub async fn milestone_add(
        &self,
        ctx: &Ctx,
        contract: Uuid,
        title: &str,
        amount_cents: i64,
        due: Option<&str>,
    ) -> Res<Uuid> {
        ctx.require("contracts", "edit")?;
        if title.trim().is_empty() {
            return bad("Enter a milestone title.");
        }
        if amount_cents <= 0 || amount_cents > 100_000_000_00 {
            return bad("The amount must be more than zero.");
        }
        let due = match due.filter(|d| !d.is_empty()) {
            Some(d) => Some(NaiveDate::parse_from_str(d, "%Y-%m-%d").map_err(|_| {
                AppError::BadRequest("The due date must look like 2026-12-31.".into())
            })?),
            None => None,
        };
        self.get(ctx, "contracts", contract).await?;
        let currency = self
            .integration_use(ctx, "pay")
            .await
            .ok()
            .and_then(|(_, _, c)| {
                c.get("currency")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_lowercase())
            })
            .unwrap_or_else(|| "usd".into());
        let id = Uuid::new_v4();
        let mut tx = self.tx(ctx).await?;
        sqlx::query("insert into milestones (id, tenant_id, contract_id, title, amount_cents, currency, due) values ($1,$2,$3,$4,$5,$6,$7)").bind(id).bind(ctx.tenant).bind(contract).bind(title.trim()).bind(amount_cents).bind(currency).bind(due).execute(&mut *tx).await?;
        self.audit(
            &mut tx,
            ctx,
            "milestone.add",
            "contracts",
            &contract.to_string(),
            json!({"title": title, "amount_cents": amount_cents}),
        )
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    pub async fn milestone_delete(&self, ctx: &Ctx, id: Uuid) -> Res<()> {
        ctx.require("contracts", "edit")?;
        let mut tx = self.tx(ctx).await?;
        let st: Option<String> = sqlx::query_scalar("select state from milestones where id = $1")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
        match st.as_deref() {
            None => return Err(AppError::NotFound("This milestone was not found.".into())),
            Some("paid") => return bad("A paid milestone cannot be deleted."),
            _ => {}
        }
        sqlx::query("delete from milestones where id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Ask the payment provider (Stripe) for a payment page for this milestone. Nothing is charged here.
    pub async fn milestone_payment_link(&self, ctx: &Ctx, id: Uuid) -> Res<Value> {
        ctx.require("contracts", "edit")?;
        let (prov, sec, _) = self.integration_use(ctx, "pay").await.map_err(|_| {
            AppError::BadRequest(
                "No payment provider is connected. Connect one in Settings, Integrations.".into(),
            )
        })?;
        let mut tx = self.tx(ctx).await?;
        let m: Option<(String, i64, String, String, Uuid)> = sqlx::query_as("select title, amount_cents, currency, state, contract_id from milestones where id = $1").bind(id).fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        let Some((title, cents, cur, state, contract)) = m else {
            return Err(AppError::NotFound("This milestone was not found.".into()));
        };
        if state == "paid" {
            return bad("This milestone is already paid.");
        }
        if prov != "stripe" {
            return bad("This payment provider cannot create payment links yet.");
        }
        let key = sec.get("api_key").and_then(|v| v.as_str()).unwrap_or("");
        let back = self.cfg.base_url.trim_end_matches('/').to_string();
        let form = [
            ("mode", "payment".to_string()),
            ("success_url", format!("{back}/app/")),
            ("cancel_url", format!("{back}/app/")),
            ("line_items[0][quantity]", "1".into()),
            ("line_items[0][price_data][currency]", cur),
            ("line_items[0][price_data][unit_amount]", cents.to_string()),
            ("line_items[0][price_data][product_data][name]", title),
            ("metadata[milestone_id]", id.to_string()),
            ("metadata[contract_id]", contract.to_string()),
        ];
        let r = self
            .http
            .post(format!(
                "{}/v1/checkout/sessions",
                self.urls.base("stripe", "https://api.stripe.com")
            ))
            .bearer_auth(key)
            .form(&form)
            .send()
            .await
            .map_err(|e| AppError::BadRequest(net(e)))?;
        let (v, _) = read(r).await.map_err(|e| {
            AppError::BadRequest(format!(
                "The payment provider did not create the payment page: {e}"
            ))
        })?;
        let (sid, url) = (
            v["id"].as_str().unwrap_or("").to_string(),
            v["url"].as_str().unwrap_or("").to_string(),
        );
        if sid.is_empty() || url.is_empty() {
            return bad("The payment provider did not return a payment page.");
        }
        let mut tx = self.tx(ctx).await?;
        sqlx::query("update milestones set payment_ref = $2, payment_url = $3, state = 'awaiting_payment' where id = $1").bind(id).bind(&sid).bind(&url).execute(&mut *tx).await?;
        self.audit(
            &mut tx,
            ctx,
            "milestone.payment_link",
            "contracts",
            &id.to_string(),
            json!({"session": sid}),
        )
        .await?;
        tx.commit().await?;
        Ok(json!({"url": url}))
    }

    /// Ask the payment provider if the milestone was paid. Marked paid only if the provider says so.
    pub async fn milestone_refresh(&self, ctx: &Ctx, id: Uuid) -> Res<Value> {
        ctx.require("contracts", "edit")?;
        let (_, sec, _) = self.integration_use(ctx, "pay").await?;
        let mut tx = self.tx(ctx).await?;
        let m: Option<(String, String)> =
            sqlx::query_as("select payment_ref, state from milestones where id = $1")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;
        tx.commit().await?;
        let Some((sid, state)) = m else {
            return Err(AppError::NotFound("This milestone was not found.".into()));
        };
        if sid.is_empty() {
            return bad("No payment page was created for this milestone yet.");
        }
        let key = sec.get("api_key").and_then(|v| v.as_str()).unwrap_or("");
        let r = self
            .http
            .get(format!(
                "{}/v1/checkout/sessions/{}",
                self.urls.base("stripe", "https://api.stripe.com"),
                sid
            ))
            .bearer_auth(key)
            .send()
            .await
            .map_err(|e| AppError::BadRequest(net(e)))?;
        let (v, _) = read(r).await.map_err(|e| {
            AppError::BadRequest(format!("The payment provider did not answer: {e}"))
        })?;
        let paid = v["payment_status"].as_str() == Some("paid");
        if paid && state != "paid" {
            let mut tx = self.tx(ctx).await?;
            sqlx::query("update milestones set state = 'paid', paid_at = now() where id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await?;
            self.audit(
                &mut tx,
                ctx,
                "milestone.paid",
                "contracts",
                &id.to_string(),
                json!({}),
            )
            .await?;
            tx.commit().await?;
        }
        Ok(json!({"paid": paid, "provider_status": v["payment_status"]}))
    }
}

// ======================= calls and meetings =======================
impl App {
    /// Start an AI call with the connected AI calling provider and log it on the Calls page.
    pub async fn call_start(&self, ctx: &Ctx, person: Uuid) -> Res<Value> {
        ctx.require("calls", "create")?;
        let p = self.get(ctx, "people", person).await?;
        let phone = p
            .data
            .get("phone_number")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if !shared::valid_phone(&phone) {
            return bad("This person has no valid phone number.");
        }
        let name = p
            .data
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let (prov, sec, cfg) = self.integration_use(ctx, "ai").await.map_err(|_| {
            AppError::BadRequest(
                "No AI calling provider is connected. Connect one in Settings, Integrations."
                    .into(),
            )
        })?;
        let key = sec
            .get("api_key")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let g = |k: &str| {
            cfg.get(k)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        let (assistant, number) = (g("assistant_id"), g("phone_number_id"));
        if assistant.is_empty() || number.is_empty() {
            return bad("Set the assistant and the phone number first: Settings, Integrations, AI calling provider, Configure.");
        }
        let req = match prov.as_str() {
            "vapi" => self.http.post(format!("{}/call", self.urls.base("vapi", "https://api.vapi.ai"))).bearer_auth(&key).json(&json!({"assistantId": assistant, "phoneNumberId": number, "customer": {"number": phone, "name": name}})),
            "retell" => self.http.post(format!("{}/v2/create-phone-call", self.urls.base("retell", "https://api.retellai.com"))).bearer_auth(&key).json(&json!({"from_number": number, "to_number": phone, "override_agent_id": assistant})),
            _ => return bad("This calling provider is not supported."),
        };
        let r = req.send().await.map_err(|e| AppError::BadRequest(net(e)))?;
        let (v, _) = read(r).await.map_err(|e| {
            AppError::BadRequest(format!("The calling provider did not start the call: {e}"))
        })?;
        let call_id = v["id"]
            .as_str()
            .or(v["call_id"].as_str())
            .unwrap_or("")
            .to_string();
        let mut data = Map::new();
        data.insert("contact".into(), json!(name));
        data.insert("direction".into(), json!("Outbound"));
        data.insert(
            "date".into(),
            json!(Utc::now().format("%Y-%m-%d").to_string()),
        );
        self.create(ctx, "calls", &data).await?;
        Ok(json!({"started": true, "call_id": call_id}))
    }

    /// Create a video meeting (Zoom or Google Meet) and record it on the Meetings page.
    pub async fn meeting_create(
        &self,
        ctx: &Ctx,
        topic: &str,
        with: &str,
        date: &str,
        time: &str,
        minutes: i64,
    ) -> Res<Value> {
        ctx.require("meetings", "create")?;
        if topic.trim().is_empty() || with.trim().is_empty() {
            return bad("Enter the meeting title and who it is with.");
        }
        let day = NaiveDate::parse_from_str(date, "%Y-%m-%d")
            .map_err(|_| AppError::BadRequest("The date must look like 2026-12-31.".into()))?;
        let t = chrono::NaiveTime::parse_from_str(time, "%H:%M")
            .map_err(|_| AppError::BadRequest("The time must look like 14:30.".into()))?;
        if !(5..=600).contains(&minutes) {
            return bad("The length must be between 5 and 600 minutes.");
        }
        let start = day.and_time(t).and_utc();
        let (prov, mut sec, _) = self.integration_use(ctx, "video").await.map_err(|_| {
            AppError::BadRequest(
                "No video meeting provider is connected. Connect one in Settings, Integrations."
                    .into(),
            )
        })?;
        let mut link = String::new();
        for attempt in 0..2 {
            let token = sec
                .get("access_token")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let r = match prov.as_str() {
                "zoom" => self.http.post(format!("{}/v2/users/me/meetings", self.urls.base("zoom", "https://api.zoom.us"))).bearer_auth(&token).json(&json!({"topic": topic, "type": 2, "start_time": start.format("%Y-%m-%dT%H:%M:%SZ").to_string(), "duration": minutes, "timezone": "UTC"})),
                "google_meet" => self.http.post(format!("{}/calendar/v3/calendars/primary/events?conferenceDataVersion=1", self.urls.base("google_meet", "https://www.googleapis.com"))).bearer_auth(&token).json(&json!({"summary": topic, "start": {"dateTime": start.to_rfc3339()}, "end": {"dateTime": (start + Duration::minutes(minutes)).to_rfc3339()}, "conferenceData": {"createRequest": {"requestId": Uuid::new_v4().to_string(), "conferenceSolutionKey": {"type": "hangoutsMeet"}}}})),
                _ => return bad("This video provider is not supported."),
            };
            match r.send().await {
                Ok(resp) => match read(resp).await {
                    Ok((v, _)) => {
                        link = v["join_url"]
                            .as_str()
                            .or(v["hangoutLink"].as_str())
                            .unwrap_or("")
                            .to_string();
                        break;
                    }
                    Err(e) if e.contains("401") && attempt == 0 => {
                        sec = self.oauth_refresh(ctx, "video").await?.1;
                    }
                    Err(e) => {
                        return bad(format!(
                            "The video provider did not create the meeting: {e}"
                        ))
                    }
                },
                Err(e) => return bad(net(e)),
            }
        }
        if link.is_empty() {
            return bad("The video provider did not return a meeting link.");
        }
        let mut data = Map::new();
        data.insert("meeting".into(), json!(topic));
        data.insert("with".into(), json!(with));
        data.insert("date".into(), json!(date));
        data.insert("time".into(), json!(time));
        data.insert("length".into(), json!(format!("{minutes} min")));
        data.insert("status".into(), json!("Scheduled"));
        let row = self.create(ctx, "meetings", &data).await?;
        Ok(json!({"id": row.id, "join_url": link}))
    }
}

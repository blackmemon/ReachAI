//! Integrations: Email, AI calling, Calendar, AI text, Phone calling, Video meetings, Payment.
//! A status becomes Connected only after the provider itself accepts the key or the sign-in.
//! Keys and tokens are encrypted before they are stored and are never sent back to the browser.

use std::collections::HashMap;

use chrono::Utc;
use serde::Serialize;
use serde_json::{json, Map, Value};
use shared::integrations::{integration, provider, Provider, INTEGRATIONS};
use uuid::Uuid;

use crate::app::{App, Ctx};
use crate::crypto::{random_token, sha256_hex};
use crate::error::{bad, AppError, Res};

/// Addresses of the provider APIs. Production uses the real ones. Tests point them at a local mock.
#[derive(Default, Clone)]
pub struct ProviderUrls {
    pub overrides: HashMap<String, String>,
}

impl ProviderUrls {
    pub(crate) fn base(&self, key: &str, default: &str) -> String {
        self.overrides
            .get(key)
            .cloned()
            .unwrap_or_else(|| default.to_string())
    }
}

#[derive(Serialize)]
pub struct ProviderInfo {
    pub id: &'static str,
    pub label: &'static str,
    pub auth: &'static str,
    pub fields: Vec<Value>,
    pub needs: &'static str,
    pub ready: bool,
}

#[derive(Serialize)]
pub struct IntegrationRow {
    pub key: &'static str,
    pub label: &'static str,
    pub status: String,
    pub provider: Option<String>,
    #[serde(rename = "providerLabel")]
    pub provider_label: Option<String>,
    pub account: Option<String>,
    pub message: String,
    pub details: String,
    #[serde(rename = "lastVerified")]
    pub last_verified: Option<i64>,
    #[serde(rename = "lastSync")]
    pub last_sync: Option<i64>,
    pub config: Value,
    #[serde(rename = "configKeys")]
    pub config_keys: &'static [&'static str],
    pub providers: Vec<ProviderInfo>,
    #[serde(rename = "redirectUri")]
    pub redirect_uri: String,
    pub actions: Vec<&'static str>,
}

struct OAuthSpec {
    family: &'static str,
    auth: &'static str,
    token: &'static str,
    userinfo: &'static str,
    scope: &'static str,
}

fn oauth_spec(id: &str) -> Option<OAuthSpec> {
    Some(match id {
        "gmail" => OAuthSpec { family: "google", auth: "https://accounts.google.com/o/oauth2/v2/auth", token: "https://oauth2.googleapis.com/token", userinfo: "https://openidconnect.googleapis.com/v1/userinfo", scope: "openid email https://www.googleapis.com/auth/gmail.send https://www.googleapis.com/auth/gmail.readonly" },
        "google_calendar" => OAuthSpec { family: "google", auth: "https://accounts.google.com/o/oauth2/v2/auth", token: "https://oauth2.googleapis.com/token", userinfo: "https://openidconnect.googleapis.com/v1/userinfo", scope: "openid email https://www.googleapis.com/auth/calendar" },
        "google_meet" => OAuthSpec { family: "google", auth: "https://accounts.google.com/o/oauth2/v2/auth", token: "https://oauth2.googleapis.com/token", userinfo: "https://openidconnect.googleapis.com/v1/userinfo", scope: "openid email https://www.googleapis.com/auth/calendar.events" },
        "outlook" => OAuthSpec { family: "microsoft", auth: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize", token: "https://login.microsoftonline.com/common/oauth2/v2.0/token", userinfo: "https://graph.microsoft.com/v1.0/me", scope: "offline_access User.Read Mail.Send Mail.ReadWrite" },
        "outlook_calendar" => OAuthSpec { family: "microsoft", auth: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize", token: "https://login.microsoftonline.com/common/oauth2/v2.0/token", userinfo: "https://graph.microsoft.com/v1.0/me", scope: "offline_access User.Read Calendars.ReadWrite" },
        "zoom" => OAuthSpec { family: "zoom", auth: "https://zoom.us/oauth/authorize", token: "https://zoom.us/oauth/token", userinfo: "https://api.zoom.us/v2/users/me", scope: "" },
        _ => return None,
    })
}

fn aad(tenant: Uuid, key: &str) -> Vec<u8> {
    format!("{tenant}:{key}").into_bytes()
}

fn clean_msg(s: &str) -> String {
    let t: String = s.chars().filter(|c| !c.is_control()).take(300).collect();
    t.trim().to_string()
}

type Row = (
    String,
    String,
    String,
    Option<String>,
    Option<Vec<u8>>,
    Value,
    Option<String>,
    Option<chrono::DateTime<Utc>>,
    Option<chrono::DateTime<Utc>>,
);

impl App {
    fn oauth_ready(&self, p: &Provider) -> bool {
        p.auth == "oauth"
            && oauth_spec(p.id)
                .map(|s| configs::oauth_client(s.family).is_some())
                .unwrap_or(false)
    }
    fn redirect_uri(&self) -> String {
        format!(
            "{}/api/integrations/oauth/callback",
            self.cfg.base_url.trim_end_matches('/')
        )
    }

    /// Status only (no details). Every signed-in user may read it, so pages can show "no provider" hints.
    pub async fn integration_summary(&self, ctx: &Ctx) -> Res<Value> {
        let mut tx = self.tx(ctx).await?;
        let rows: Vec<(String, String, String)> =
            sqlx::query_as("select key, status, provider from integrations")
                .fetch_all(&mut *tx)
                .await?;
        tx.commit().await?;
        let mut m = Map::new();
        for i in INTEGRATIONS {
            let hit = rows.iter().find(|r| r.0 == i.key && r.1 == "Connected");
            m.insert(
                i.key.into(),
                json!({"connected": hit.is_some(), "provider": hit.map(|r| r.2.clone())}),
            );
        }
        Ok(Value::Object(m))
    }

    pub async fn integrations_list(&self, ctx: &Ctx) -> Res<Vec<IntegrationRow>> {
        ctx.require("settings", "view")?;
        let mut tx = self.tx(ctx).await?;
        let rows: Vec<Row> = sqlx::query_as("select key, status, provider, account, null::bytea, config, message, last_verified, last_sync from integrations").fetch_all(&mut *tx).await?;
        tx.commit().await?;
        let can_manage = ctx.can("settings", "manage");
        Ok(INTEGRATIONS
            .iter()
            .map(|i| {
                let r = rows.iter().find(|r| r.0 == i.key);
                let status = r
                    .map(|r| r.1.clone())
                    .unwrap_or_else(|| "Disconnected".into());
                let prov = r.and_then(|r| i.providers.iter().find(|p| p.id == r.2));
                let account = r.and_then(|r| r.3.clone());
                let fmt = |t: &chrono::DateTime<Utc>| t.format("%b %-d, %Y %H:%M UTC").to_string();
                let details = match status.as_str() {
                    "Connected" => {
                        let r = r.unwrap();
                        format!(
                            "Account: {}. Verified with the provider: {}.{}",
                            account.clone().unwrap_or_else(|| "unknown".into()),
                            r.7.as_ref().map(fmt).unwrap_or_else(|| "not yet".into()),
                            r.8.as_ref()
                                .map(|t| format!(" Last sync: {}.", fmt(t)))
                                .unwrap_or_default()
                        )
                    }
                    "Pending" => "Waiting for the sign-in to finish at the provider.".into(),
                    "Error" => r
                        .and_then(|r| r.6.clone())
                        .unwrap_or_else(|| "The provider reported a problem.".into()),
                    _ => i.empty_msg.to_string(),
                };
                // Action names are those of the artifact.
                let actions: Vec<&'static str> = if !can_manage {
                    vec![]
                } else {
                    match status.as_str() {
                        "Connected" => vec!["Test connection", "Configure", "Disconnect"],
                        "Pending" => vec!["Check status", "Cancel"],
                        "Error" => vec!["Reconnect", "Test connection", "Disconnect"],
                        _ => vec!["Connect"],
                    }
                };
                IntegrationRow {
                    key: i.key,
                    label: i.label,
                    status,
                    provider: r.map(|r| r.2.clone()),
                    provider_label: prov.map(|p| p.label.to_string()),
                    account,
                    message: i.empty_msg.to_string(),
                    details,
                    last_verified: r.and_then(|r| r.7.map(|t| t.timestamp())),
                    last_sync: r.and_then(|r| r.8.map(|t| t.timestamp())),
                    config: r.map(|r| r.5.clone()).unwrap_or(json!({})),
                    config_keys: i.config_keys,
                    providers: i
                        .providers
                        .iter()
                        .map(|p| ProviderInfo {
                            id: p.id,
                            label: p.label,
                            auth: p.auth,
                            needs: p.needs,
                            fields: p
                                .fields
                                .iter()
                                .map(
                                    |f| json!({"key": f.key, "label": f.label, "secret": f.secret}),
                                )
                                .collect(),
                            ready: p.auth == "api_key" || self.oauth_ready(p),
                        })
                        .collect(),
                    redirect_uri: self.redirect_uri(),
                    actions,
                }
            })
            .collect())
    }

    /// Connect with an API key (checked with the provider now) or start a browser sign-in (returns the address to open).
    pub async fn integration_connect(
        &self,
        ctx: &Ctx,
        key: &str,
        prov_id: &str,
        creds: &Map<String, Value>,
    ) -> Res<Value> {
        ctx.require("settings", "manage")?;
        let int =
            integration(key).ok_or_else(|| AppError::NotFound("Unknown integration.".into()))?;
        let p = provider(key, prov_id)
            .ok_or_else(|| AppError::BadRequest("Choose a provider from the list.".into()))?;
        let _ = int;
        if p.auth == "oauth" {
            let spec = oauth_spec(p.id)
                .ok_or_else(|| AppError::Internal("missing sign-in settings".into()))?;
            let Some((client_id, _)) = configs::oauth_client(spec.family) else {
                return bad(format!("The server owner has not added the {} sign-in details yet. See the setup guide.", p.label));
            };
            let state = format!("{}.{}", ctx.tenant, random_token());
            self.save_integration(
                ctx,
                key,
                p.id,
                "Pending",
                None,
                None,
                Some("Waiting for the sign-in to finish at the provider."),
                Some(&sha256_hex(&state)),
            )
            .await?;
            let mut u =
                url::Url::parse(spec.auth).map_err(|e| AppError::Internal(e.to_string()))?;
            {
                let mut q = u.query_pairs_mut();
                q.append_pair("client_id", &client_id)
                    .append_pair("redirect_uri", &self.redirect_uri())
                    .append_pair("response_type", "code")
                    .append_pair("state", &state);
                if !spec.scope.is_empty() {
                    q.append_pair("scope", spec.scope);
                }
                if spec.family == "google" {
                    q.append_pair("access_type", "offline")
                        .append_pair("prompt", "consent");
                }
            }
            return Ok(json!({"status": "Pending", "url": u.to_string()}));
        }
        let mut sec = Map::new();
        for f in p.fields {
            let v = creds
                .get(f.key)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if v.is_empty() {
                return bad(format!("Enter the {}.", f.label));
            }
            if v.len() > 1000 || v.chars().any(|c| c.is_control()) {
                return bad(format!("The {} is not valid.", f.label));
            }
            sec.insert(f.key.into(), Value::String(v));
        }
        match self.verify(p.id, &Value::Object(sec.clone())).await {
            Ok(account) => {
                self.save_integration(
                    ctx,
                    key,
                    p.id,
                    "Connected",
                    Some(&account),
                    Some(&Value::Object(sec)),
                    Some("Connected and ready."),
                    None,
                )
                .await?;
                self.log_integration(ctx, "integration.connect", key, p.id)
                    .await?;
                Ok(json!({"status": "Connected", "account": account}))
            }
            Err(msg) => bad(format!("{} did not accept the connection: {msg}", p.label)),
        }
    }

    /// Called by the provider's redirect. No session: the state value finds the company.
    pub async fn integration_oauth_callback(&self, state: &str, code: &str) -> Res<String> {
        let tenant: Uuid = state
            .split('.')
            .next()
            .and_then(|t| t.parse().ok())
            .ok_or_else(|| AppError::BadRequest("The sign-in link is not valid.".into()))?;
        let mut tx = database::begin_tenant(&self.pool, tenant).await?;
        let r: Option<(String, String, chrono::DateTime<Utc>)> = sqlx::query_as("select key, provider, updated_at from integrations where oauth_state = $1 and status = 'Pending'")
            .bind(sha256_hex(state)).fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        let Some((key, prov, at)) = r else {
            return bad("The sign-in link is not valid or was already used.");
        };
        let ctx = self.system_ctx(tenant);
        if Utc::now() - at > chrono::Duration::minutes(10) {
            self.save_integration(
                &ctx,
                &key,
                &prov,
                "Error",
                None,
                None,
                Some("The sign-in took more than 10 minutes. Try again."),
                None,
            )
            .await?;
            return bad("The sign-in took more than 10 minutes. Try again.");
        }
        let p = provider(&key, &prov).ok_or_else(|| AppError::Internal("provider".into()))?;
        let spec = oauth_spec(&prov).ok_or_else(|| AppError::Internal("spec".into()))?;
        let (cid, csec) = configs::oauth_client(spec.family)
            .ok_or_else(|| AppError::Internal("oauth not configured".into()))?;
        let tok_url = self.urls.base(&format!("{}.token", p.id), spec.token);
        let mut req = self
            .http
            .post(&tok_url)
            .header("Accept", "application/json");
        let form = [
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", &self.redirect_uri()),
        ];
        req = if spec.family == "zoom" {
            req.basic_auth(&cid, Some(&csec)).form(&form)
        } else {
            req.form(&form).form(&[
                ("client_id", cid.as_str()),
                ("client_secret", csec.as_str()),
            ])
        };
        let outcome: Result<(String, Value), String> = async {
            let resp = req.send().await.map_err(|e| format!("could not reach the provider ({})", e.without_url()))?;
            let st = resp.status();
            let body: Value = resp.json().await.unwrap_or(json!({}));
            if !st.is_success() { return Err(clean_msg(body.get("error_description").or(body.get("error")).and_then(|v| v.as_str()).unwrap_or("the provider refused the sign-in code"))); }
            let access = body.get("access_token").and_then(|v| v.as_str()).ok_or("the provider did not return an access token")?.to_string();
            let secret = json!({"access_token": access, "refresh_token": body.get("refresh_token"), "expires_in": body.get("expires_in")});
            let account = self.oauth_account(&prov, &access).await?;
            Ok((account, secret))
        }.await;
        match outcome {
            Ok((account, secret)) => {
                self.save_integration(
                    &ctx,
                    &key,
                    &prov,
                    "Connected",
                    Some(&account),
                    Some(&secret),
                    Some("Connected and ready."),
                    None,
                )
                .await?;
                self.log_integration(&ctx, "integration.connect", &key, &prov)
                    .await?;
                Ok(account)
            }
            Err(m) => {
                self.save_integration(
                    &ctx,
                    &key,
                    &prov,
                    "Error",
                    None,
                    None,
                    Some(&format!("The sign-in failed: {m}")),
                    None,
                )
                .await?;
                bad(format!("The sign-in failed: {m}"))
            }
        }
    }

    async fn oauth_account(&self, prov: &str, access: &str) -> Result<String, String> {
        let spec = oauth_spec(prov).ok_or("unknown provider")?;
        let url = self.urls.base(&format!("{prov}.userinfo"), spec.userinfo);
        let resp = self
            .http
            .get(&url)
            .bearer_auth(access)
            .send()
            .await
            .map_err(|e| format!("could not reach the provider ({})", e.without_url()))?;
        let st = resp.status();
        let b: Value = resp.json().await.unwrap_or(json!({}));
        if !st.is_success() {
            return Err(format!("the provider answered {}", st.as_u16()));
        }
        b.get("email")
            .or(b.get("mail"))
            .or(b.get("userPrincipalName"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| "the provider did not return an account".to_string())
    }

    /// Ask the provider. `Ok(account label)` only when the provider accepts the credentials.
    pub async fn verify(&self, prov: &str, sec: &Value) -> Result<String, String> {
        let get = |k: &str| {
            sec.get(k)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        let key = get("api_key");
        let u = |id: &str, default: &str| self.urls.base(id, default);
        let (req, label): (reqwest::RequestBuilder, String) = match prov {
            "sendgrid" => (
                self.http
                    .get(format!(
                        "{}/v3/user/account",
                        u("sendgrid", "https://api.sendgrid.com")
                    ))
                    .bearer_auth(&key),
                "SendGrid account".into(),
            ),
            "resend" => (
                self.http
                    .get(format!("{}/domains", u("resend", "https://api.resend.com")))
                    .bearer_auth(&key),
                "Resend account".into(),
            ),
            "mailgun" => {
                let d = get("domain");
                (
                    self.http
                        .get(format!(
                            "{}/v3/domains/{}",
                            u("mailgun", "https://api.mailgun.net"),
                            d
                        ))
                        .basic_auth("api", Some(&key)),
                    d,
                )
            }
            "vapi" => (
                self.http
                    .get(format!(
                        "{}/assistant?limit=1",
                        u("vapi", "https://api.vapi.ai")
                    ))
                    .bearer_auth(&key),
                "Vapi account".into(),
            ),
            "retell" => (
                self.http
                    .get(format!(
                        "{}/list-agents",
                        u("retell", "https://api.retellai.com")
                    ))
                    .bearer_auth(&key),
                "Retell account".into(),
            ),
            "anthropic" => (
                self.http
                    .get(format!(
                        "{}/v1/models",
                        u("anthropic", "https://api.anthropic.com")
                    ))
                    .header("x-api-key", &key)
                    .header("anthropic-version", "2023-06-01"),
                "Anthropic account".into(),
            ),
            "openai" => (
                self.http
                    .get(format!(
                        "{}/v1/models",
                        u("openai", "https://api.openai.com")
                    ))
                    .bearer_auth(&key),
                "OpenAI account".into(),
            ),
            "twilio" => {
                let sid = get("account_sid");
                (
                    self.http
                        .get(format!(
                            "{}/2010-04-01/Accounts/{}.json",
                            u("twilio", "https://api.twilio.com"),
                            sid
                        ))
                        .basic_auth(&sid, Some(get("auth_token"))),
                    format!("Twilio {sid}"),
                )
            }
            "telnyx" => (
                self.http
                    .get(format!(
                        "{}/v2/balance",
                        u("telnyx", "https://api.telnyx.com")
                    ))
                    .bearer_auth(&key),
                "Telnyx account".into(),
            ),
            "stripe" => (
                self.http
                    .get(format!(
                        "{}/v1/account",
                        u("stripe", "https://api.stripe.com")
                    ))
                    .bearer_auth(&key),
                "Stripe account".into(),
            ),
            p if oauth_spec(p).is_some() => {
                let access = get("access_token");
                return match self.oauth_account(p, &access).await {
                    Ok(a) => Ok(a),
                    Err(_) if !get("refresh_token").is_empty() => {
                        Err("the saved sign-in expired. Use Reconnect.".into())
                    }
                    Err(e) => Err(e),
                };
            }
            _ => return Err("unknown provider".into()),
        };
        let resp = req
            .send()
            .await
            .map_err(|e| format!("could not reach the provider ({})", e.without_url()))?;
        let st = resp.status();
        if st.is_success() {
            let b: Value = resp.json().await.unwrap_or(json!({}));
            // A few providers return a readable account name.
            let name = b
                .get("friendly_name")
                .or(b.pointer("/business_profile/name"))
                .or(b.get("id"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            return Ok(name.map(|n| format!("{label} ({n})")).unwrap_or(label));
        }
        let body = resp.text().await.unwrap_or_default();
        let detail = serde_json::from_str::<Value>(&body)
            .ok()
            .and_then(|v| {
                v.pointer("/error/message")
                    .or(v.get("message"))
                    .or(v.get("error"))
                    .and_then(|m| m.as_str().map(|s| s.to_string()))
            })
            .unwrap_or_default();
        Err(match st.as_u16() {
            401 | 403 => format!(
                "the key was refused ({}){}",
                st.as_u16(),
                if detail.is_empty() {
                    String::new()
                } else {
                    format!(": {}", clean_msg(&detail))
                }
            ),
            c => format!(
                "the provider answered {c}{}",
                if detail.is_empty() {
                    String::new()
                } else {
                    format!(": {}", clean_msg(&detail))
                }
            ),
        })
    }

    pub async fn integration_test(&self, ctx: &Ctx, key: &str) -> Res<Value> {
        ctx.require("settings", "manage")?;
        integration(key).ok_or_else(|| AppError::NotFound("Unknown integration.".into()))?;
        let (prov, sec) = self.load_secret(ctx, key).await?;
        match self.verify(&prov, &sec).await {
            Ok(account) => {
                self.save_integration(
                    ctx,
                    key,
                    &prov,
                    "Connected",
                    Some(&account),
                    None,
                    Some("Connected and ready."),
                    None,
                )
                .await?;
                Ok(json!({"ok": true, "account": account}))
            }
            Err(e) => {
                self.save_integration(
                    ctx,
                    key,
                    &prov,
                    "Error",
                    None,
                    None,
                    Some(&format!("The provider reported a problem: {e}")),
                    None,
                )
                .await?;
                Ok(json!({"ok": false, "error": e}))
            }
        }
    }

    pub async fn integration_disconnect(&self, ctx: &Ctx, key: &str) -> Res<Value> {
        ctx.require("settings", "manage")?;
        integration(key).ok_or_else(|| AppError::NotFound("Unknown integration.".into()))?;
        let mut tx = self.tx(ctx).await?;
        let prov: Option<String> =
            sqlx::query_scalar("delete from integrations where key = $1 returning provider")
                .bind(key)
                .fetch_optional(&mut *tx)
                .await?;
        if let Some(p) = &prov {
            self.audit(
                &mut tx,
                ctx,
                "integration.disconnect",
                "settings",
                key,
                json!({"provider": p}),
            )
            .await?;
        }
        tx.commit().await?;
        Ok(
            json!({"note": "The saved key was deleted from the server. Revoke it at the provider as well if you no longer use it."}),
        )
    }

    pub async fn integration_set_config(
        &self,
        ctx: &Ctx,
        key: &str,
        cfg: &Map<String, Value>,
    ) -> Res<()> {
        ctx.require("settings", "manage")?;
        let int =
            integration(key).ok_or_else(|| AppError::NotFound("Unknown integration.".into()))?;
        let mut out = Map::new();
        for (k, v) in cfg {
            if !int.config_keys.contains(&k.as_str()) {
                return bad(format!("'{k}' is not a setting of {}.", int.label));
            }
            match v {
                Value::Bool(_) => {}
                Value::String(s) if s.len() <= 200 => {}
                _ => return bad(format!("'{k}' has an invalid value.")),
            }
            out.insert(k.clone(), v.clone());
        }
        let mut tx = self.tx(ctx).await?;
        let n =
            sqlx::query("update integrations set config = $2, updated_at = now() where key = $1")
                .bind(key)
                .bind(Value::Object(out))
                .execute(&mut *tx)
                .await?
                .rows_affected();
        if n == 0 {
            return bad("Connect this provider first.");
        }
        self.audit(
            &mut tx,
            ctx,
            "integration.config",
            "settings",
            key,
            json!({}),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    // ---------- helpers ----------

    pub(crate) fn system_ctx(&self, tenant: Uuid) -> Ctx {
        Ctx {
            tenant,
            user: Uuid::nil(),
            name: "System".into(),
            email: String::new(),
            role: "System".into(),
            perms: shared::perms::all(),
            csrf: String::new(),
        }
    }

    async fn log_integration(&self, ctx: &Ctx, action: &str, key: &str, prov: &str) -> Res<()> {
        let mut tx = self.tx(ctx).await?;
        self.audit(
            &mut tx,
            ctx,
            action,
            "settings",
            key,
            json!({"provider": prov}),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn save_integration(
        &self,
        ctx: &Ctx,
        key: &str,
        prov: &str,
        status: &str,
        account: Option<&str>,
        secret: Option<&Value>,
        message: Option<&str>,
        state_hash: Option<&str>,
    ) -> Res<()> {
        let enc = match secret {
            Some(s) => Some(
                self.crypto
                    .seal(s.to_string().as_bytes(), &aad(ctx.tenant, key))?,
            ),
            None => None,
        };
        let verified = if status == "Connected" {
            Some(Utc::now())
        } else {
            None
        };
        let mut tx = self.tx(ctx).await?;
        sqlx::query("insert into integrations (tenant_id, key, provider, status, account, secret_enc, message, oauth_state, last_verified)
                     values ($1,$2,$3,$4,$5,$6,$7,$8,$9)
                     on conflict (tenant_id, key) do update set
                       provider = excluded.provider, status = excluded.status,
                       account = coalesce(excluded.account, case when excluded.status = 'Connected' then integrations.account end),
                       secret_enc = coalesce(excluded.secret_enc, case when integrations.provider = excluded.provider then integrations.secret_enc end),
                       message = excluded.message, oauth_state = excluded.oauth_state,
                       last_verified = coalesce(excluded.last_verified, integrations.last_verified), updated_at = now(),
                       config = case when integrations.provider = excluded.provider then integrations.config else '{}'::jsonb end")
            .bind(ctx.tenant).bind(key).bind(prov).bind(status).bind(account).bind(enc).bind(message).bind(state_hash).bind(verified)
            .execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Provider id and decrypted credentials of a connected integration (server use only).
    pub async fn load_secret(&self, ctx: &Ctx, key: &str) -> Res<(String, Value)> {
        let mut tx = self.tx(ctx).await?;
        let r: Option<(String, Option<Vec<u8>>)> =
            sqlx::query_as("select provider, secret_enc from integrations where key = $1")
                .bind(key)
                .fetch_optional(&mut *tx)
                .await?;
        tx.commit().await?;
        let Some((prov, Some(enc))) = r else {
            return bad("This integration is not connected.");
        };
        let plain = self.crypto.open(&enc, &aad(ctx.tenant, key))?;
        Ok((
            prov,
            serde_json::from_slice(&plain).map_err(|e| AppError::Internal(e.to_string()))?,
        ))
    }
}

// ---------- using a connected integration ----------
impl App {
    /// Provider id, its decrypted secret, and the integration's saved settings.
    pub(crate) async fn integration_use(
        &self,
        ctx: &Ctx,
        key: &str,
    ) -> Res<(String, Value, Value)> {
        let (prov, sec) = self.load_secret(ctx, key).await?;
        let mut tx = self.tx(ctx).await?;
        let cfg: Option<Value> = sqlx::query_scalar(
            "select config from integrations where key = $1 and status = 'Connected'",
        )
        .bind(key)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        let Some(cfg) = cfg else {
            return bad("This integration is not connected. Connect it in Settings, Integrations.");
        };
        Ok((prov, sec, cfg))
    }

    /// Get a new access token with the saved refresh token and store it (encrypted).
    pub(crate) async fn oauth_refresh(&self, ctx: &Ctx, key: &str) -> Res<(String, Value)> {
        let (prov, mut sec) = self.load_secret(ctx, key).await?;
        let spec = oauth_spec(&prov).ok_or_else(|| {
            AppError::BadRequest("This provider does not use sign-in tokens.".into())
        })?;
        let Some(refresh) = sec
            .get("refresh_token")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
        else {
            return bad("The saved sign-in has no refresh token. Please reconnect.");
        };
        let (cid, csec) = configs::oauth_client(spec.family)
            .ok_or_else(|| AppError::BadRequest("Sign-in is not set up on this server.".into()))?;
        let url = self.urls.base(&format!("{prov}.token"), spec.token);
        let form = [
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.as_str()),
        ];
        let req = self.http.post(&url).header("Accept", "application/json");
        let req = if spec.family == "zoom" {
            req.basic_auth(&cid, Some(&csec)).form(&form)
        } else {
            req.form(&[
                form[0],
                form[1],
                ("client_id", cid.as_str()),
                ("client_secret", csec.as_str()),
            ])
        };
        let resp = req.send().await.map_err(|_| {
            AppError::BadRequest("Could not reach the provider to renew the sign-in.".into())
        })?;
        let ok = resp.status().is_success();
        let body: Value = resp.json().await.unwrap_or(json!({}));
        let Some(access) = body
            .get("access_token")
            .and_then(|v| v.as_str())
            .filter(|_| ok)
        else {
            return bad("The provider did not renew the sign-in. Please reconnect.");
        };
        sec["access_token"] = json!(access);
        if let Some(r) = body.get("refresh_token").and_then(|v| v.as_str()) {
            sec["refresh_token"] = json!(r);
        }
        let enc = self
            .crypto
            .seal(sec.to_string().as_bytes(), &aad(ctx.tenant, key))?;
        let mut tx = self.tx(ctx).await?;
        sqlx::query("update integrations set secret_enc = $2, updated_at = now() where key = $1")
            .bind(key)
            .bind(enc)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok((prov, sec))
    }
}

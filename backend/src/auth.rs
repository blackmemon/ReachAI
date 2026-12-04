//! Sign-up, login, sessions and invites.
//! Passwords: Argon2id. Sessions: random token, only its SHA-256 is stored. Hard limit 24 hours
//! after login, plus an idle limit. Wrong email and wrong password give the same answer.

use std::sync::OnceLock;

use argon2::password_hash::{
    rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
};
use argon2::Argon2;
use chrono::{Duration, Utc};
use serde_json::json;
use shared::perms;
use uuid::Uuid;

use crate::app::{App, Ctx};
use crate::crypto::{random_token, sha256_hex};
use crate::error::{bad, AppError, Res};

pub fn hash_password(pw: &str) -> Res<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(pw.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(e.to_string()))
}

fn verify_password(pw: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|h| Argon2::default().verify_password(pw.as_bytes(), &h).is_ok())
        .unwrap_or(false)
}

fn dummy_hash() -> &'static str {
    static D: OnceLock<String> = OnceLock::new();
    D.get_or_init(|| hash_password("not-a-real-password").expect("hash"))
}

pub fn check_password_rules(pw: &str) -> Res<()> {
    if pw.chars().count() < 10 {
        return bad("The password must have at least 10 characters.");
    }
    if pw.chars().count() > 200 {
        return bad("The password is too long.");
    }
    Ok(())
}

pub struct Signed {
    pub token: String,
    pub ctx: Ctx,
}

impl App {
    pub async fn signup(
        &self,
        company: &str,
        name: &str,
        email: &str,
        password: &str,
    ) -> Res<Signed> {
        let (company, name, email) = (company.trim(), name.trim(), shared::norm_email(email));
        if company.is_empty() || name.is_empty() {
            return bad("Enter the company name and your name.");
        }
        if !shared::valid_email(&email) {
            return bad("Enter a valid email address.");
        }
        check_password_rules(password)?;
        let hash = hash_password(password)?;
        let (tenant, user, account) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let mut tx = database::begin_tenant(&self.pool, tenant).await?;
        sqlx::query("insert into tenants (id, name) values ($1,$2)")
            .bind(tenant)
            .bind(company)
            .execute(&mut *tx)
            .await?;
        let mut owner_role = Uuid::nil();
        for (rname, p) in perms::builtin_roles() {
            let id = Uuid::new_v4();
            if rname == "Owner" {
                owner_role = id;
            }
            sqlx::query(
                "insert into roles (id, tenant_id, name, builtin, perms) values ($1,$2,$3,true,$4)",
            )
            .bind(id)
            .bind(tenant)
            .bind(rname)
            .bind(serde_json::to_value(p).unwrap())
            .execute(&mut *tx)
            .await?;
        }
        // The first user of a company is its owner.
        sqlx::query(
            "insert into users (id, tenant_id, name, email, role_id) values ($1,$2,$3,$4,$5)",
        )
        .bind(user)
        .bind(tenant)
        .bind(name)
        .bind(&email)
        .bind(owner_role)
        .execute(&mut *tx)
        .await?;
        let r = sqlx::query("insert into auth_accounts (id, email, tenant_id, user_id, password_hash) values ($1,$2,$3,$4,$5)")
            .bind(account).bind(&email).bind(tenant).bind(user).bind(&hash).execute(&mut *tx).await;
        if let Err(sqlx::Error::Database(d)) = &r {
            if d.code().as_deref() == Some("23505") {
                return Err(AppError::Conflict(
                    "An account with this email already exists.".into(),
                ));
            }
        }
        r?;
        tx.commit().await?;
        self.new_session(tenant, user).await
    }

    pub async fn login(&self, email: &str, password: &str) -> Res<Signed> {
        let email = shared::norm_email(email);
        let row: Option<(Uuid, Uuid, Uuid, Option<String>, i32, Option<chrono::DateTime<Utc>>)> = sqlx::query_as(
            "select id, tenant_id, user_id, password_hash, failed_attempts, locked_until from auth_accounts where email = $1")
            .bind(&email).fetch_optional(&self.pool).await?;
        let Some((id, tenant, user, hash, failed, locked)) = row else {
            verify_password(password, dummy_hash());
            return Err(AppError::BadLogin);
        };
        let locked_now = locked.map(|l| l > Utc::now()).unwrap_or(false);
        let ok = hash
            .as_deref()
            .map(|h| verify_password(password, h))
            .unwrap_or(false);
        if locked_now || !ok {
            if !locked_now {
                let n = failed + 1;
                let lock = if n >= 5 {
                    Some(Utc::now() + Duration::minutes(1i64 << (n - 5).min(6)))
                } else {
                    None
                };
                sqlx::query("update auth_accounts set failed_attempts = $2, locked_until = $3 where id = $1")
                    .bind(id).bind(n).bind(lock).execute(&self.pool).await?;
            }
            return Err(AppError::BadLogin);
        }
        // Inactive users cannot sign in.
        let active: Option<bool> = {
            let mut tx = database::begin_tenant(&self.pool, tenant).await?;
            let a = sqlx::query_scalar("select active from users where id = $1")
                .bind(user)
                .fetch_optional(&mut *tx)
                .await?;
            tx.commit().await?;
            a
        };
        if active != Some(true) {
            return Err(AppError::BadLogin);
        }
        sqlx::query(
            "update auth_accounts set failed_attempts = 0, locked_until = null where id = $1",
        )
        .bind(id)
        .execute(&self.pool)
        .await?;
        self.new_session(tenant, user).await
    }

    async fn new_session(&self, tenant: Uuid, user: Uuid) -> Res<Signed> {
        let token = random_token();
        let csrf = random_token();
        let exp = Utc::now() + Duration::hours(self.cfg.session_hours);
        sqlx::query("insert into auth_sessions (id, token_hash, tenant_id, user_id, csrf, expires_at) values ($1,$2,$3,$4,$5,$6)")
            .bind(Uuid::new_v4()).bind(sha256_hex(&token)).bind(tenant).bind(user).bind(&csrf).bind(exp)
            .execute(&self.pool).await?;
        let ctx = self.load_ctx(tenant, user, csrf).await?;
        Ok(Signed { token, ctx })
    }

    async fn load_ctx(&self, tenant: Uuid, user: Uuid, csrf: String) -> Res<Ctx> {
        let mut tx = database::begin_tenant(&self.pool, tenant).await?;
        let r: Option<(String, String, String, serde_json::Value, bool)> = sqlx::query_as(
            "select u.name, u.email, r.name, r.perms, u.active from users u join roles r on r.id = u.role_id where u.id = $1")
            .bind(user).fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        let Some((name, email, role, p, active)) = r else {
            return Err(AppError::Unauthorized);
        };
        if !active {
            return Err(AppError::Unauthorized);
        }
        let perms = serde_json::from_value(p).map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(Ctx {
            tenant,
            user,
            name,
            email,
            role,
            perms,
            csrf,
        })
    }

    /// Check a session token. Fails when it is unknown, revoked, older than 24 hours or idle too long.
    pub async fn session(&self, token: &str) -> Res<Ctx> {
        let h = sha256_hex(token);
        let idle = Utc::now() - Duration::minutes(self.cfg.idle_minutes);
        let row: Option<(Uuid, Uuid, String)> = sqlx::query_as(
            "update auth_sessions set last_seen = now() where token_hash = $1 and not revoked and expires_at > now() and last_seen > $2
             returning tenant_id, user_id, csrf")
            .bind(&h).bind(idle).fetch_optional(&self.pool).await?;
        let Some((tenant, user, csrf)) = row else {
            return Err(AppError::Unauthorized);
        };
        self.load_ctx(tenant, user, csrf).await
    }

    pub async fn logout(&self, token: &str) -> Res<()> {
        sqlx::query("update auth_sessions set revoked = true where token_hash = $1")
            .bind(sha256_hex(token))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Admin adds a user. The user gets a one-time invite code that is shown to the admin once.
    pub async fn invite_user(
        &self,
        ctx: &Ctx,
        name: &str,
        email: &str,
        role_id: Uuid,
    ) -> Res<String> {
        ctx.require("settings", "manage")?;
        let (name, email) = (name.trim(), shared::norm_email(email));
        if name.is_empty() || !shared::valid_email(&email) {
            return bad("Enter a name and a valid email address.");
        }
        let user = Uuid::new_v4();
        let code = random_token();
        let mut tx = self.tx(ctx).await?;
        let role_ok: Option<String> = sqlx::query_scalar("select name from roles where id = $1")
            .bind(role_id)
            .fetch_optional(&mut *tx)
            .await?;
        if role_ok.is_none() {
            return bad("That role does not exist.");
        }
        sqlx::query("insert into users (id, tenant_id, name, email, role_id, invite_state) values ($1,$2,$3,$4,$5,'Invited')")
            .bind(user).bind(ctx.tenant).bind(name).bind(&email).bind(role_id).execute(&mut *tx).await
            .map_err(|e| match &e { sqlx::Error::Database(d) if d.code().as_deref() == Some("23505") => AppError::Conflict("A user with this email already exists.".into()), _ => e.into() })?;
        let r = sqlx::query("insert into auth_accounts (id, email, tenant_id, user_id, invite_hash, invite_expires) values ($1,$2,$3,$4,$5,$6)")
            .bind(Uuid::new_v4()).bind(&email).bind(ctx.tenant).bind(user).bind(sha256_hex(&code)).bind(Utc::now() + Duration::days(7))
            .execute(&mut *tx).await;
        if let Err(sqlx::Error::Database(d)) = &r {
            if d.code().as_deref() == Some("23505") {
                return Err(AppError::Conflict(
                    "This email is already used by another company.".into(),
                ));
            }
        }
        r?;
        self.audit(
            &mut tx,
            ctx,
            "user.invite",
            "users",
            &email,
            json!({"role": role_id}),
        )
        .await?;
        tx.commit().await?;
        Ok(code)
    }

    /// New invite code for a person who has not accepted yet (the old code stops working).
    pub async fn resend_invite(&self, ctx: &Ctx, id: Uuid) -> Res<String> {
        ctx.require("settings", "manage")?;
        let code = random_token();
        let mut tx = self.tx(ctx).await?;
        let state: Option<(String, String)> =
            sqlx::query_as("select invite_state, email from users where id = $1")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;
        let Some((state, email)) = state else {
            return Err(AppError::NotFound("This user was not found.".into()));
        };
        if state != "Invited" {
            return bad("This person has already accepted the invitation.");
        }
        sqlx::query(
            "update auth_accounts set invite_hash = $1, invite_expires = $2 where user_id = $3",
        )
        .bind(sha256_hex(&code))
        .bind(Utc::now() + Duration::days(7))
        .bind(id)
        .execute(&mut *tx)
        .await?;
        self.audit(
            &mut tx,
            ctx,
            "user.resend_invite",
            "users",
            &email,
            json!({}),
        )
        .await?;
        tx.commit().await?;
        Ok(code)
    }

    pub async fn accept_invite(&self, email: &str, code: &str, password: &str) -> Res<Signed> {
        check_password_rules(password)?;
        let email = shared::norm_email(email);
        let hash = hash_password(password)?;
        let row: Option<(Uuid, Uuid, Uuid)> = sqlx::query_as(
            "update auth_accounts set password_hash = $3, invite_hash = null, invite_expires = null
             where email = $1 and invite_hash = $2 and invite_expires > now() returning id, tenant_id, user_id")
            .bind(&email).bind(sha256_hex(code)).bind(&hash).fetch_optional(&self.pool).await?;
        let Some((_, tenant, user)) = row else {
            return bad("The invite code is wrong or has expired.");
        };
        let mut tx = database::begin_tenant(&self.pool, tenant).await?;
        sqlx::query("update users set invite_state = 'Accepted' where id = $1")
            .bind(user)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        self.new_session(tenant, user).await
    }

    pub async fn change_password(&self, ctx: &Ctx, current: &str, new: &str) -> Res<()> {
        check_password_rules(new)?;
        let h: Option<String> =
            sqlx::query_scalar("select password_hash from auth_accounts where user_id = $1")
                .bind(ctx.user)
                .fetch_optional(&self.pool)
                .await?;
        if !h
            .as_deref()
            .map(|h| verify_password(current, h))
            .unwrap_or(false)
        {
            return Err(AppError::BadLogin);
        }
        sqlx::query("update auth_accounts set password_hash = $2 where user_id = $1")
            .bind(ctx.user)
            .bind(hash_password(new)?)
            .execute(&self.pool)
            .await?;
        // Sign out every other session of this user.
        sqlx::query("update auth_sessions set revoked = true where user_id = $1 and csrf <> $2")
            .bind(ctx.user)
            .bind(&ctx.csrf)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

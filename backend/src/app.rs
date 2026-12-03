//! The application object and the sign-in context. Services are methods on `App`.

use std::sync::Arc;

use serde_json::json;
use shared::perms::{self, PermMap};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::crypto::Crypto;
use crate::error::{AppError, Res};
use crate::integrations::ProviderUrls;

#[derive(Clone)]
pub struct App {
    pub pool: PgPool,
    pub cfg: Arc<configs::Config>,
    pub crypto: Arc<Crypto>,
    pub http: reqwest::Client,
    pub urls: Arc<ProviderUrls>,
    pub txt: crate::engines::TxtLookup,
}

/// Who is calling. Built from a valid session. Every service call takes one.
#[derive(Clone, Debug)]
pub struct Ctx {
    pub tenant: Uuid,
    pub user: Uuid,
    pub name: String,
    pub email: String,
    pub role: String,
    pub perms: PermMap,
    pub csrf: String,
}

impl Ctx {
    pub fn can(&self, resource: &str, action: &str) -> bool {
        perms::allows(&self.perms, resource, action)
    }
    pub fn require(&self, resource: &str, action: &str) -> Res<()> {
        if self.can(resource, action) {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }
}

impl App {
    pub fn new(pool: PgPool, cfg: configs::Config, urls: ProviderUrls) -> Res<App> {
        let crypto = Crypto::new(&cfg.master_key_hex)?;
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(App {
            pool,
            cfg: Arc::new(cfg),
            crypto: Arc::new(crypto),
            http,
            urls: Arc::new(urls),
            txt: crate::engines::system_txt_lookup(),
        })
    }

    pub async fn tx(&self, ctx: &Ctx) -> Res<Transaction<'static, Postgres>> {
        Ok(database::begin_tenant(&self.pool, ctx.tenant).await?)
    }

    pub async fn audit(
        &self,
        tx: &mut Transaction<'static, Postgres>,
        ctx: &Ctx,
        action: &str,
        resource: &str,
        target: &str,
        detail: serde_json::Value,
    ) -> Res<()> {
        sqlx::query("insert into audit_log (tenant_id, user_id, action, resource, target, detail) values ($1,$2,$3,$4,$5,$6)")
            .bind(ctx.tenant).bind(ctx.user).bind(action).bind(resource).bind(target).bind(detail)
            .execute(&mut **tx).await?;
        Ok(())
    }

    /// Read one settings section (JSON object). Missing = empty object.
    pub async fn setting(&self, ctx: &Ctx, section: &str) -> Res<serde_json::Value> {
        let mut tx = self.tx(ctx).await?;
        let v: Option<serde_json::Value> =
            sqlx::query_scalar("select value from settings where section = $1")
                .bind(section)
                .fetch_optional(&mut *tx)
                .await?;
        tx.commit().await?;
        Ok(v.unwrap_or_else(|| json!({})))
    }
}

impl App {
    /// Readiness check used by the gateway.
    pub async fn ping(&self) -> Res<()> {
        sqlx::query("select 1").execute(&self.pool).await?;
        Ok(())
    }
}

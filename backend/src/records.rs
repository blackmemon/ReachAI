//! Records of every page: list, read, create, edit, delete. One code path for all resources.

use chrono::{DateTime, Utc};
use serde_json::{json, Map, Value};
use shared::registry::{ColKind, Resource};
use shared::{ListQuery, Page, Row};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::app::{App, Ctx};
use crate::error::{bad, AppError, Res};

pub type Data = Map<String, Value>;

pub fn res_of(key: &str) -> Res<&'static Resource> {
    shared::resource(key)
        .ok_or_else(|| AppError::NotFound(format!("There is no page called '{key}'.")))
}

fn is_date(s: &str) -> bool {
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
}
fn is_time(s: &str) -> bool {
    chrono::NaiveTime::parse_from_str(s, "%H:%M").is_ok()
}

/// Check one record against the column table. Returns the cleaned record (all values are text).
/// Errors name the column, so the message can be shown to the user or written to the failed-rows file.
pub fn validate(res: &Resource, input: &Data) -> Result<Data, String> {
    for k in input.keys() {
        if res.col(k).is_none() {
            return Err(format!("'{k}' is not a field of {}", res.label));
        }
    }
    let mut out = Data::new();
    for col in res.cols {
        let raw = match input.get(col.key) {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(s)) => s.trim().to_string(),
            Some(Value::Number(n)) => n.to_string(),
            Some(Value::Bool(b)) => b.to_string(),
            Some(_) => return Err(format!("{} must be text", col.label)),
        };
        let limit = if col.kind == ColKind::Long {
            20_000
        } else {
            2_000
        };
        if raw.chars().count() > limit {
            return Err(format!("{} is too long", col.label));
        }
        if raw.is_empty() {
            if col.required {
                return Err(format!("{} is required", col.label));
            }
            // A new record starts with the first status option.
            if col.kind == ColKind::Select && col.key == "status" && !col.options.is_empty() {
                out.insert(col.key.into(), json!(col.options[0]));
            }
            continue;
        }
        let ok = match col.kind {
            ColKind::Email => shared::valid_email(&raw),
            ColKind::Phone => shared::valid_phone(&raw),
            ColKind::Number => raw.parse::<f64>().is_ok(),
            ColKind::Date => is_date(&raw),
            ColKind::Time => is_time(&raw),
            ColKind::Select => col.options.iter().any(|o| o.eq_ignore_ascii_case(&raw)),
            ColKind::Url => !raw.contains(char::is_whitespace),
            _ => true,
        };
        if !ok {
            return Err(match col.kind {
                ColKind::Email => format!("{} is not a valid email address", col.label),
                ColKind::Phone => format!("{} is not a valid phone number", col.label),
                ColKind::Number => format!("{} must be a number", col.label),
                ColKind::Date => format!("{} must be a date like 2026-12-31", col.label),
                ColKind::Time => format!("{} must be a time like 14:30", col.label),
                ColKind::Select => {
                    format!("{} must be one of: {}", col.label, col.options.join(", "))
                }
                _ => format!("{} is not valid", col.label),
            });
        }
        // Keep the spelling of the allowed option.
        let v = if col.kind == ColKind::Select {
            col.options
                .iter()
                .find(|o| o.eq_ignore_ascii_case(&raw))
                .unwrap()
                .to_string()
        } else {
            raw
        };
        out.insert(col.key.into(), Value::String(v));
    }
    Ok(out)
}

/// Keys used to find duplicates (email or phone for people, name or website for companies).
pub fn dup_keys(res: &Resource, data: &Data) -> Vec<String> {
    let mut keys = vec![];
    for d in res.dup {
        let Some(col) = res.col(d) else { continue };
        let v = data.get(*d).and_then(|v| v.as_str()).unwrap_or("");
        let (prefix, norm) = match col.kind {
            ColKind::Email => ("email", shared::norm_email(v)),
            ColKind::Phone => ("phone", shared::norm_phone(v)),
            ColKind::Url => ("site", shared::norm_site(v)),
            _ => ("name", shared::norm_name(v)),
        };
        if !norm.is_empty() {
            keys.push(format!("{prefix}:{norm}"));
        }
    }
    keys
}

type RowT = (Uuid, Value, i32, DateTime<Utc>, DateTime<Utc>);

fn to_row(r: RowT) -> Row {
    Row {
        id: r.0.to_string(),
        data: r.1.as_object().cloned().unwrap_or_default(),
        row_version: r.2,
        created_at: r.3.to_rfc3339(),
        updated_at: r.4.to_rfc3339(),
    }
}

fn qerr(e: query_engine::QueryError) -> AppError {
    AppError::BadRequest(e.0)
}

impl App {
    pub async fn list(&self, ctx: &Ctx, res_key: &str, q: &ListQuery) -> Res<Page> {
        let res = res_of(res_key)?;
        ctx.require(res.perm, "view")?;
        let mut tx = self.tx(ctx).await?;
        let page = self.list_in(&mut tx, res, q, &[]).await?;
        tx.commit().await?;
        Ok(page)
    }

    pub(crate) async fn list_in(
        &self,
        tx: &mut Transaction<'static, Postgres>,
        res: &Resource,
        q: &ListQuery,
        ids: &[String],
    ) -> Res<Page> {
        let b = query_engine::build(res, q, ids).map_err(qerr)?;
        let count_sql = format!("select count(*) from records where {}", b.where_sql);
        let mut cq = sqlx::query_scalar::<_, i64>(&count_sql);
        for p in &b.params {
            cq = cq.bind(p);
        }
        let total = cq.fetch_one(&mut **tx).await?;
        let n = b.params.len();
        let sql = format!("select id, data, row_version, created_at, updated_at from records where {} order by {} limit ${} offset ${}",
            b.where_sql, b.order_sql, n + 1, n + 2);
        let mut rq = sqlx::query_as::<_, RowT>(&sql);
        for p in &b.params {
            rq = rq.bind(p);
        }
        let rows = rq.bind(b.limit).bind(b.offset).fetch_all(&mut **tx).await?;
        Ok(Page {
            rows: rows.into_iter().map(to_row).collect(),
            total,
            page: b.page,
            page_size: b.page_size,
        })
    }

    pub async fn get(&self, ctx: &Ctx, res_key: &str, id: Uuid) -> Res<Row> {
        let res = res_of(res_key)?;
        ctx.require(res.perm, "view")?;
        let mut tx = self.tx(ctx).await?;
        let r = sqlx::query_as::<_, RowT>("select id, data, row_version, created_at, updated_at from records where id = $1 and resource = $2")
            .bind(id).bind(res.key).fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        r.map(to_row)
            .ok_or_else(|| AppError::NotFound(format!("This {} was not found.", res.one)))
    }

    pub async fn create(&self, ctx: &Ctx, res_key: &str, input: &Data) -> Res<Row> {
        let res = res_of(res_key)?;
        ctx.require(res.perm, "create")?;
        let data = validate(res, input).map_err(AppError::BadRequest)?;
        let mut tx = self.tx(ctx).await?;
        let row = self.insert_in(&mut tx, ctx, res, &data).await?;
        self.audit(&mut tx, ctx, "record.create", res.key, &row.id, json!({}))
            .await?;
        tx.commit().await?;
        Ok(row)
    }

    pub(crate) async fn insert_in(
        &self,
        tx: &mut Transaction<'static, Postgres>,
        ctx: &Ctx,
        res: &Resource,
        data: &Data,
    ) -> Res<Row> {
        let r = sqlx::query_as::<_, RowT>(
            "insert into records (id, tenant_id, resource, data, search_text, dup_keys, created_by) values ($1,$2,$3,$4,$5,$6,$7)
             returning id, data, row_version, created_at, updated_at")
            .bind(Uuid::new_v4()).bind(ctx.tenant).bind(res.key).bind(Value::Object(data.clone()))
            .bind(query_engine::search_text(data)).bind(dup_keys(res, data)).bind(ctx.user)
            .fetch_one(&mut **tx).await?;
        Ok(to_row(r))
    }

    /// Edit with a version check: if someone else saved first, the caller gets a conflict.
    pub async fn update(
        &self,
        ctx: &Ctx,
        res_key: &str,
        id: Uuid,
        input: &Data,
        row_version: i32,
    ) -> Res<Row> {
        let res = res_of(res_key)?;
        ctx.require(res.perm, "edit")?;
        let data = validate(res, input).map_err(AppError::BadRequest)?;
        let mut tx = self.tx(ctx).await?;
        let r = sqlx::query_as::<_, RowT>(
            "update records set data = $3, search_text = $4, dup_keys = $5, row_version = row_version + 1, updated_at = now()
             where id = $1 and resource = $2 and row_version = $6 returning id, data, row_version, created_at, updated_at")
            .bind(id).bind(res.key).bind(Value::Object(data.clone())).bind(query_engine::search_text(&data)).bind(dup_keys(res, &data)).bind(row_version)
            .fetch_optional(&mut *tx).await?;
        let Some(r) = r else {
            let exists: Option<Uuid> =
                sqlx::query_scalar("select id from records where id = $1 and resource = $2")
                    .bind(id)
                    .bind(res.key)
                    .fetch_optional(&mut *tx)
                    .await?;
            return Err(if exists.is_some() {
                AppError::Conflict(
                    "Someone else changed this record. Reload it and try again.".into(),
                )
            } else {
                AppError::NotFound(format!("This {} was not found.", res.one))
            });
        };
        self.audit(
            &mut tx,
            ctx,
            "record.update",
            res.key,
            &id.to_string(),
            json!({}),
        )
        .await?;
        tx.commit().await?;
        Ok(to_row(r))
    }

    pub async fn delete(&self, ctx: &Ctx, res_key: &str, ids: &[Uuid]) -> Res<u64> {
        let res = res_of(res_key)?;
        ctx.require(res.perm, "delete")?;
        if ids.is_empty() {
            return bad("Choose at least one record.");
        }
        let mut tx = self.tx(ctx).await?;
        let n = sqlx::query("delete from records where resource = $1 and id = any($2)")
            .bind(res.key)
            .bind(ids)
            .execute(&mut *tx)
            .await?
            .rows_affected();
        self.audit(
            &mut tx,
            ctx,
            "record.delete",
            res.key,
            &format!("{n} records"),
            json!({"ids": ids}),
        )
        .await?;
        tx.commit().await?;
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn m(v: Value) -> Data {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn validation_messages_name_the_column() {
        let p = shared::resource("people").unwrap();
        assert_eq!(
            validate(p, &m(json!({"name": ""}))).unwrap_err(),
            "Name is required"
        );
        assert_eq!(
            validate(p, &m(json!({"name": "A", "email": "nope"}))).unwrap_err(),
            "Email is not a valid email address"
        );
        assert!(validate(p, &m(json!({"name": "A", "bogus": "x"}))).is_err());
        let ok = validate(p, &m(json!({"name": " Ana ", "status": "replied"}))).unwrap();
        assert_eq!(ok["name"], "Ana");
        assert_eq!(ok["status"], "Replied");
        let d = validate(p, &m(json!({"name": "B"}))).unwrap();
        assert_eq!(d["status"], "Active");
    }

    #[test]
    fn duplicate_keys() {
        let p = shared::resource("people").unwrap();
        let d = validate(
            p,
            &m(json!({"name": "A", "email": "A@X.com", "phone_number": "+1 555 000 0000"})),
        )
        .unwrap();
        assert_eq!(dup_keys(p, &d), vec!["email:a@x.com", "phone:15550000000"]);
        let c = shared::resource("companies").unwrap();
        let d = validate(
            c,
            &m(json!({"company": "Acme  Inc", "website": "https://www.acme.com/"})),
        )
        .unwrap();
        assert_eq!(dup_keys(c, &d), vec!["name:acme inc", "site:acme.com"]);
    }
}

//! Export (CSV and XLSX) for every record table, and job status / download for imports and exports.

use shared::registry::Resource;
use shared::{ExportRequest, JobStatus, ListQuery};
use uuid::Uuid;

use crate::app::{App, Ctx};
use crate::error::{bad, AppError, Res};
use crate::records::res_of;

pub const MAX_EXPORT_ROWS: i64 = 200_000;
const BATCH: i64 = 500;

/// Stop spreadsheet programs from running a cell as a formula when a CSV is opened.
pub fn csv_safe(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some('=') | Some('@') | Some('\t') | Some('\r') => format!("'{s}"),
        Some('+') | Some('-') => {
            let phone_like = s
                .chars()
                .skip(1)
                .all(|ch| ch.is_ascii_digit() || " ().-".contains(ch))
                && s.chars().any(|ch| ch.is_ascii_digit());
            if phone_like {
                s.to_string()
            } else {
                format!("'{s}")
            }
        }
        _ => s.to_string(),
    }
}

fn columns<'a>(res: &'a Resource, req: &ExportRequest) -> Res<Vec<&'a shared::Column>> {
    if req.all_fields {
        return Ok(res.cols.iter().collect());
    }
    if req.columns.is_empty() {
        return Ok(res.table_cols().collect());
    }
    req.columns
        .iter()
        .map(|k| {
            res.col(k).ok_or_else(|| {
                AppError::BadRequest(format!("'{k}' is not a column of {}.", res.label))
            })
        })
        .collect()
}

impl App {
    pub async fn export_start(
        &self,
        ctx: &Ctx,
        res_key: &str,
        req: ExportRequest,
    ) -> Res<JobStatus> {
        let res = res_of(res_key)?;
        ctx.require(res.perm, "export")?;
        if req.format != "csv" && req.format != "xlsx" {
            return bad("Choose CSV or XLSX.");
        }
        let cols: Vec<shared::Column> = columns(res, &req)?.into_iter().cloned().collect();
        let ids: Vec<String> = req.ids.clone();
        // Check the query now so a bad filter is reported at once and not inside the background task.
        query_engine::build(res, &req.query, &ids).map_err(|e| AppError::BadRequest(e.0))?;
        let id = Uuid::new_v4();
        let name = format!(
            "{}-{}.{}",
            res.key,
            chrono::Utc::now().format("%Y%m%d-%H%M%S"),
            req.format
        );
        let mut tx = self.tx(ctx).await?;
        sqlx::query("insert into jobs (id, tenant_id, kind, resource, state, message, result_name, created_by) values ($1,$2,'export',$3,'running','Preparing the file',$4,$5)")
            .bind(id).bind(ctx.tenant).bind(res.key).bind(&name).bind(ctx.user).execute(&mut *tx).await?;
        self.audit(
            &mut tx,
            ctx,
            "export",
            res.key,
            &name,
            serde_json::json!({"format": req.format, "selected": ids.len()}),
        )
        .await?;
        tx.commit().await?;
        let (app, ctx2) = (self.clone(), ctx.clone());
        tokio::spawn(async move {
            let r = app.export_run(&ctx2, res, id, &req, &cols, &ids).await;
            if let Ok(mut tx) = app.tx(&ctx2).await {
                if let Err(e) = r {
                    let _ = sqlx::query("update jobs set state='failed', message=$2 where id=$1")
                        .bind(id)
                        .bind(e.to_string())
                        .execute(&mut *tx)
                        .await;
                }
                let _ = tx.commit().await;
            }
        });
        self.job_status(ctx, id).await
    }

    async fn export_run(
        &self,
        ctx: &Ctx,
        res: &'static Resource,
        job: Uuid,
        req: &ExportRequest,
        cols: &[shared::Column],
        ids: &[String],
    ) -> Res<()> {
        // Count first so progress has a total.
        let mut tx = self.tx(ctx).await?;
        let first = self
            .list_in(
                &mut tx,
                res,
                &ListQuery {
                    page: 1,
                    page_size: 1,
                    ..req.query.clone()
                },
                ids,
            )
            .await?;
        let total = first.total;
        if total > MAX_EXPORT_ROWS {
            return Err(AppError::TooLarge(format!("This export has {total} rows. The limit is {MAX_EXPORT_ROWS}. Add a filter and try again.")));
        }
        sqlx::query("update jobs set total=$2 where id=$1")
            .bind(job)
            .bind(total)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;

        let header: Vec<&str> = cols.iter().map(|c| c.label).collect();
        let mut rows: Vec<Vec<String>> = Vec::with_capacity(total as usize);
        let mut page = 1;
        while (rows.len() as i64) < total {
            let mut tx = self.tx(ctx).await?;
            let p = self
                .list_in(
                    &mut tx,
                    res,
                    &ListQuery {
                        page,
                        page_size: BATCH,
                        ..req.query.clone()
                    },
                    ids,
                )
                .await?;
            tx.commit().await?;
            if p.rows.is_empty() {
                break;
            }
            for r in p.rows {
                rows.push(
                    cols.iter()
                        .map(|c| {
                            r.data
                                .get(c.key)
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string()
                        })
                        .collect(),
                );
            }
            page += 1;
            let mut tx = self.tx(ctx).await?;
            sqlx::query("update jobs set done=$2 where id=$1")
                .bind(job)
                .bind(rows.len() as i64)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
        }
        let (bytes, ctype) = if req.format == "csv" {
            let mut w = csv::Writer::from_writer(vec![]);
            w.write_record(&header)
                .map_err(|e| AppError::Internal(e.to_string()))?;
            for r in &rows {
                w.write_record(r.iter().map(|c| csv_safe(c)))
                    .map_err(|e| AppError::Internal(e.to_string()))?;
            }
            (
                w.into_inner()
                    .map_err(|e| AppError::Internal(e.to_string()))?,
                "text/csv",
            )
        } else {
            (
                build_xlsx(res.label, &header, &rows)?,
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            )
        };
        let mut tx = self.tx(ctx).await?;
        sqlx::query("update jobs set state='done', done=$2, message='Export finished', result=$3, result_type=$4, summary=$5 where id=$1")
            .bind(job).bind(rows.len() as i64).bind(bytes).bind(ctype).bind(serde_json::json!({"rows": rows.len(), "columns": header.len()}))
            .execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn job_status(&self, ctx: &Ctx, id: Uuid) -> Res<JobStatus> {
        let mut tx = self.tx(ctx).await?;
        let r: Option<(String, String, i64, i64, String, serde_json::Value)> =
            sqlx::query_as("select kind, state, done, total, message, summary from jobs where id = $1 and created_by = $2")
                .bind(id).bind(ctx.user).fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        let (kind, state, done, total, message, summary) =
            r.ok_or_else(|| AppError::NotFound("This job was not found.".into()))?;
        Ok(JobStatus {
            id: id.to_string(),
            kind,
            state,
            done,
            total,
            message,
            summary,
        })
    }

    /// File of a finished job: the export, or the failed rows of an import.
    pub async fn job_file(&self, ctx: &Ctx, id: Uuid) -> Res<(String, String, Vec<u8>)> {
        let mut tx = self.tx(ctx).await?;
        let r: Option<(String, String, Option<String>, Option<String>, Option<Vec<u8>>, String)> =
            sqlx::query_as("select kind, resource, result_name, result_type, result, state from jobs where id = $1 and created_by = $2")
                .bind(id).bind(ctx.user).fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        let (kind, resource, name, ctype, data, state) =
            r.ok_or_else(|| AppError::NotFound("This file was not found.".into()))?;
        let res = res_of(&resource)?;
        // Downloading needs the same right as creating the file did.
        ctx.require(res.perm, if kind == "export" { "export" } else { "create" })?;
        if state != "done" {
            return Err(AppError::Conflict("The file is not ready yet.".into()));
        }
        let data = data.ok_or_else(|| AppError::NotFound("This job has no file.".into()))?;
        if kind == "import" {
            return Ok((
                format!(
                    "{}-failed-rows.csv",
                    name.unwrap_or_default()
                        .trim_end_matches(".csv")
                        .trim_end_matches(".xlsx")
                ),
                "text/csv".into(),
                data,
            ));
        }
        Ok((
            name.unwrap_or_else(|| "export".into()),
            ctype.unwrap_or_else(|| "application/octet-stream".into()),
            data,
        ))
    }
}

/// Every cell is written as text so phone numbers and ids are never changed.
fn build_xlsx(sheet: &str, header: &[&str], rows: &[Vec<String>]) -> Res<Vec<u8>> {
    use rust_xlsxwriter::{Format, Workbook};
    let err = |e: rust_xlsxwriter::XlsxError| AppError::Internal(e.to_string());
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    let safe: String = sheet
        .chars()
        .filter(|c| !"[]:*?/\\".contains(*c))
        .take(31)
        .collect();
    ws.set_name(if safe.is_empty() { "Sheet1" } else { &safe })
        .map_err(err)?;
    let bold = Format::new().set_bold();
    for (c, h) in header.iter().enumerate() {
        ws.write_string_with_format(0, c as u16, *h, &bold)
            .map_err(err)?;
    }
    for (r, row) in rows.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            ws.write_string((r + 1) as u32, c as u16, v).map_err(err)?;
        }
    }
    ws.set_freeze_panes(1, 1).map_err(err)?;
    wb.save_to_buffer().map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formulas_are_defused_but_phones_are_kept() {
        assert_eq!(csv_safe("=1+1"), "'=1+1");
        assert_eq!(csv_safe("@SUM(A1)"), "'@SUM(A1)");
        assert_eq!(csv_safe("+1 (555) 000-0000"), "+1 (555) 000-0000");
        assert_eq!(csv_safe("-cmd|' /C calc'!A0"), "'-cmd|' /C calc'!A0");
        assert_eq!(csv_safe("Ana"), "Ana");
    }
    #[test]
    fn xlsx_is_a_zip_file() {
        let b = build_xlsx("People", &["Name"], &[vec!["Ana".into()]]).unwrap();
        assert!(b.starts_with(b"PK"));
    }
}

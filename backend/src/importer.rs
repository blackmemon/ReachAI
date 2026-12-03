//! Import (People and Companies only): upload, column matching, check before saving,
//! duplicate detection, skip or update, validation, progress, summary, failed rows file.

use std::collections::{HashMap, HashSet};
use std::io::Cursor;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shared::registry::Resource;
use shared::JobStatus;
use uuid::Uuid;

use crate::app::{App, Ctx};
use crate::error::{bad, AppError, Res};
use crate::records::{dup_keys, res_of, validate, Data};

pub const MAX_IMPORT_BYTES: usize = 25 * 1024 * 1024;
pub const MAX_IMPORT_ROWS: usize = 50_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parsed {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Serialize)]
pub struct UploadResult {
    pub job_id: String,
    pub filename: String,
    pub headers: Vec<String>,
    pub sample: Vec<Vec<String>>,
    pub total_rows: usize,
    /// For each header: the matched column key, or null.
    pub suggested: Vec<Option<String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ImportOptions {
    /// One entry per file column: a column key or null to ignore the column.
    pub mapping: Vec<Option<String>>,
    /// "skip" or "update" for rows that already exist
    pub on_duplicate: String,
}

#[derive(Debug, Serialize, Default, Clone)]
pub struct Summary {
    pub total: usize,
    pub created: usize,
    pub updated: usize,
    pub skipped: usize,
    pub failed: usize,
    /// first problems (row number starts at 2 for a file with a header row)
    pub issues: Vec<Issue>,
}
#[derive(Debug, Serialize, Clone)]
pub struct Issue {
    pub row: usize,
    pub result: String,
    pub reason: String,
}

// ---------- file reading ----------

pub fn parse_file(name: &str, bytes: &[u8]) -> Res<Parsed> {
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err(AppError::TooLarge("The file is larger than 25 MB.".into()));
    }
    let lower = name.to_lowercase();
    let is_zip = bytes.starts_with(b"PK");
    let parsed = if lower.ends_with(".xlsx")
        || lower.ends_with(".xlsm")
        || (is_zip && !lower.ends_with(".csv"))
    {
        parse_xlsx(bytes)?
    } else if lower.ends_with(".csv") || lower.ends_with(".txt") {
        parse_csv(bytes)?
    } else {
        return bad("Use a CSV or XLSX file.");
    };
    if parsed.headers.is_empty() {
        return bad("The file has no header row.");
    }
    if parsed.headers.len() > 100 {
        return bad("The file has more than 100 columns.");
    }
    if parsed.rows.len() > MAX_IMPORT_ROWS {
        return Err(AppError::TooLarge(format!(
            "The file has more than {MAX_IMPORT_ROWS} rows. Split it into smaller files."
        )));
    }
    if parsed.rows.is_empty() {
        return bad("The file has a header row but no data rows.");
    }
    Ok(parsed)
}

fn parse_csv(bytes: &[u8]) -> Res<Parsed> {
    let text = std::str::from_utf8(bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes))
        .map_err(|_| AppError::BadRequest("The CSV file must be saved as UTF-8.".into()))?;
    let first = text.lines().next().unwrap_or("");
    let delim = [b',', b';', b'\t']
        .into_iter()
        .max_by_key(|d| first.bytes().filter(|b| b == d).count())
        .unwrap_or(b',');
    let mut rd = csv::ReaderBuilder::new()
        .delimiter(delim)
        .flexible(true)
        .has_headers(false)
        .from_reader(text.as_bytes());
    let mut all: Vec<Vec<String>> = vec![];
    for rec in rd.records() {
        let rec =
            rec.map_err(|e| AppError::BadRequest(format!("The CSV file could not be read: {e}")))?;
        let row: Vec<String> = rec.iter().map(|c| c.trim().to_string()).collect();
        if row.iter().all(|c| c.is_empty()) {
            continue;
        }
        all.push(row);
        if all.len() > MAX_IMPORT_ROWS + 1 {
            break;
        }
    }
    split_header(all)
}

fn parse_xlsx(bytes: &[u8]) -> Res<Parsed> {
    use calamine::{Data as Cell, Reader};
    let mut wb = calamine::open_workbook_auto_from_rs(Cursor::new(bytes.to_vec()))
        .map_err(|_| AppError::BadRequest("The XLSX file could not be opened.".into()))?;
    let name = wb
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| AppError::BadRequest("The workbook has no sheets.".into()))?;
    let range = wb
        .worksheet_range(&name)
        .map_err(|_| AppError::BadRequest("The first sheet could not be read.".into()))?;
    let mut all = vec![];
    for r in range.rows() {
        let row: Vec<String> = r
            .iter()
            .map(|c| match c {
                Cell::String(s) => s.trim().to_string(),
                Cell::Float(f) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{}", *f as i64),
                Cell::Float(f) => f.to_string(),
                Cell::Int(i) => i.to_string(),
                Cell::Bool(b) => b.to_string(),
                Cell::Empty => String::new(),
                other => other.to_string(),
            })
            .collect();
        if row.iter().all(|c| c.is_empty()) {
            continue;
        }
        all.push(row);
        if all.len() > MAX_IMPORT_ROWS + 1 {
            break;
        }
    }
    split_header(all)
}

fn split_header(mut all: Vec<Vec<String>>) -> Res<Parsed> {
    if all.is_empty() {
        return bad("The file is empty.");
    }
    let headers = all.remove(0);
    let width = headers.len();
    for r in all.iter_mut() {
        r.resize(width, String::new());
    }
    Ok(Parsed { headers, rows: all })
}

// ---------- column matching ----------

fn squash(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

pub fn suggest_mapping(res: &Resource, headers: &[String]) -> Vec<Option<String>> {
    let aliases: &[(&str, &str)] = &[
        ("phone", "phone_number"),
        ("telephone", "phone_number"),
        ("mobile", "phone_number"),
        ("title", "job_title"),
        ("position", "job_title"),
        ("organization", "company"),
        ("organisation", "company"),
        ("companyname", "company"),
        ("emailaddress", "email"),
        ("mail", "email"),
        ("url", "website"),
        ("web", "website"),
        ("domain", "website"),
        ("city", "location"),
        ("size", "company_size"),
        ("employees", "company_size"),
        ("fullname", "name"),
        ("contact", "name"),
        ("sector", "industry"),
    ];
    let mut used: HashSet<&str> = HashSet::new();
    headers
        .iter()
        .map(|h| {
            let s = squash(h);
            let hit = res
                .cols
                .iter()
                .find(|c| squash(c.label) == s || squash(c.key) == s)
                .map(|c| c.key)
                .or_else(|| {
                    aliases
                        .iter()
                        .find(|(a, k)| *a == s && res.col(k).is_some())
                        .map(|(_, k)| *k)
                });
            match hit {
                Some(k) if used.insert(k) => Some(k.to_string()),
                _ => None,
            }
        })
        .collect()
}

fn check_mapping(res: &Resource, headers: usize, o: &ImportOptions) -> Res<()> {
    if o.mapping.len() != headers {
        return bad("The column matching does not fit the file.");
    }
    let mut seen = HashSet::new();
    for k in o.mapping.iter().flatten() {
        if res.col(k).is_none() {
            return bad(format!("'{k}' is not a column of {}.", res.label));
        }
        if !seen.insert(k) {
            return bad(format!("Two file columns are matched to '{k}'."));
        }
    }
    for c in res.cols.iter().filter(|c| c.required) {
        if !seen.contains(&c.key.to_string()) {
            return bad(format!(
                "Match a file column to {}. It is required.",
                c.label
            ));
        }
    }
    if o.on_duplicate != "skip" && o.on_duplicate != "update" {
        return bad("Choose skip or update for duplicates.");
    }
    Ok(())
}

// ---------- processing ----------

struct Outcome {
    summary: Summary,
    failed_csv: Vec<u8>,
}

impl App {
    fn import_res(&self, ctx: &Ctx, key: &str) -> Res<&'static Resource> {
        let res = res_of(key)?;
        if !res.import {
            return bad(format!("Import is not available for {}.", res.label));
        }
        ctx.require(res.perm, "create")?;
        Ok(res)
    }

    pub async fn import_upload(
        &self,
        ctx: &Ctx,
        res_key: &str,
        filename: &str,
        bytes: Vec<u8>,
    ) -> Res<UploadResult> {
        let res = self.import_res(ctx, res_key)?;
        let parsed = parse_file(filename, &bytes)?;
        let id = Uuid::new_v4();
        let mut tx = self.tx(ctx).await?;
        sqlx::query("insert into jobs (id, tenant_id, kind, resource, state, total, payload, result_name, created_by) values ($1,$2,'import',$3,'queued',$4,$5,$6,$7)")
            .bind(id).bind(ctx.tenant).bind(res.key).bind(parsed.rows.len() as i64).bind(&bytes).bind(filename).bind(ctx.user)
            .execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(UploadResult {
            job_id: id.to_string(),
            filename: filename.to_string(),
            suggested: suggest_mapping(res, &parsed.headers),
            sample: parsed.rows.iter().take(5).cloned().collect(),
            total_rows: parsed.rows.len(),
            headers: parsed.headers,
        })
    }

    async fn load_import(&self, ctx: &Ctx, job: Uuid) -> Res<(&'static Resource, String, Vec<u8>)> {
        let mut tx = self.tx(ctx).await?;
        let r: Option<(String, String, Option<Vec<u8>>, String)> = sqlx::query_as("select resource, coalesce(result_name,''), payload, state from jobs where id = $1 and kind = 'import'")
            .bind(job).fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        let Some((rk, name, payload, state)) = r else {
            return Err(AppError::NotFound("This import was not found.".into()));
        };
        if state != "queued" {
            return Err(AppError::Conflict(
                "This import has already been started.".into(),
            ));
        }
        let res = self.import_res(ctx, &rk)?;
        Ok((res, name, payload.unwrap_or_default()))
    }

    /// Check before saving: nothing is written.
    pub async fn import_check(&self, ctx: &Ctx, job: Uuid, o: &ImportOptions) -> Res<Summary> {
        let (res, name, bytes) = self.load_import(ctx, job).await?;
        let parsed = parse_file(&name, &bytes)?;
        check_mapping(res, parsed.headers.len(), o)?;
        let mut tx = self.tx(ctx).await?;
        let out = self
            .process(&mut tx, ctx, res, &parsed, o, true, None)
            .await?;
        tx.rollback().await?;
        Ok(out.summary)
    }

    /// Save. Runs in the background; poll `job_status`.
    pub async fn import_run(&self, ctx: &Ctx, job: Uuid, o: ImportOptions) -> Res<JobStatus> {
        let (res, name, bytes) = self.load_import(ctx, job).await?;
        let parsed = parse_file(&name, &bytes)?;
        check_mapping(res, parsed.headers.len(), &o)?;
        let mut tx = self.tx(ctx).await?;
        sqlx::query("update jobs set state = 'running', message = 'Importing' where id = $1")
            .bind(job)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        let (app, ctx2) = (self.clone(), ctx.clone());
        tokio::spawn(async move {
            let r = async {
                let mut tx = app.tx(&ctx2).await?;
                let out = app.process(&mut tx, &ctx2, res, &parsed, &o, false, Some(job)).await?;
                app.audit(&mut tx, &ctx2, "import", res.key, &job.to_string(), json!({"created": out.summary.created, "updated": out.summary.updated, "failed": out.summary.failed})).await?;
                tx.commit().await?;
                Ok::<_, AppError>(out)
            }.await;
            let mut tx = match app.tx(&ctx2).await {
                Ok(t) => t,
                Err(_) => return,
            };
            match r {
                Ok(out) => {
                    let n = out.summary.total as i64;
                    let _ = sqlx::query("update jobs set state='done', done=$2, message='Import finished', summary=$3, result=$4, result_type='text/csv', payload=null where id=$1")
                        .bind(job).bind(n).bind(serde_json::to_value(&out.summary).unwrap()).bind(out.failed_csv).execute(&mut *tx).await;
                }
                Err(e) => {
                    let _ = sqlx::query("update jobs set state='failed', message=$2 where id=$1")
                        .bind(job)
                        .bind(format!("Nothing was saved. {e}"))
                        .execute(&mut *tx)
                        .await;
                }
            }
            let _ = tx.commit().await;
        });
        self.job_status(ctx, job).await
    }

    async fn process(
        &self,
        tx: &mut sqlx::Transaction<'static, sqlx::Postgres>,
        ctx: &Ctx,
        res: &'static Resource,
        p: &Parsed,
        o: &ImportOptions,
        dry: bool,
        job: Option<Uuid>,
    ) -> Res<Outcome> {
        let mut sum = Summary {
            total: p.rows.len(),
            ..Default::default()
        };
        let mut failed_rows: Vec<(usize, &str, String, &Vec<String>)> = vec![];
        let mut seen_in_file: HashMap<String, usize> = HashMap::new();
        let note = |sum: &mut Summary, row: usize, result: &str, reason: String| {
            if sum.issues.len() < 100 {
                sum.issues.push(Issue {
                    row,
                    result: result.into(),
                    reason,
                });
            }
        };
        for (i, row) in p.rows.iter().enumerate() {
            let line = i + 2;
            let mut data = Data::new();
            for (ci, cell) in row.iter().enumerate() {
                if let Some(Some(key)) = o.mapping.get(ci) {
                    if !cell.is_empty() {
                        data.insert(key.clone(), Value::String(cell.clone()));
                    }
                }
            }
            let clean = match validate(res, &data) {
                Ok(d) => d,
                Err(reason) => {
                    sum.failed += 1;
                    note(&mut sum, line, "Failed", reason.clone());
                    failed_rows.push((line, "Failed", reason, row));
                    continue;
                }
            };
            let keys = dup_keys(res, &clean);
            // duplicate inside the same file
            if let Some(k) = keys.iter().find(|k| seen_in_file.contains_key(*k)) {
                let reason = format!("Duplicate of row {} in this file ({k})", seen_in_file[k]);
                sum.skipped += 1;
                note(&mut sum, line, "Skipped", reason.clone());
                failed_rows.push((line, "Skipped", reason, row));
                continue;
            }
            for k in &keys {
                seen_in_file.insert(k.clone(), line);
            }
            // duplicate in the database
            let existing: Option<(Uuid, Value, i32)> = if keys.is_empty() {
                None
            } else {
                sqlx::query_as("select id, data, row_version from records where resource = $1 and dup_keys && $2 limit 1")
                    .bind(res.key).bind(&keys).fetch_optional(&mut **tx).await?
            };
            match existing {
                Some((id, old, _)) if o.on_duplicate == "update" => {
                    let mut merged = old.as_object().cloned().unwrap_or_default();
                    for (k, v) in &clean {
                        if data.contains_key(k) {
                            merged.insert(k.clone(), v.clone());
                        }
                    }
                    let merged = match validate(res, &merged) {
                        Ok(m) => m,
                        Err(r) => {
                            sum.failed += 1;
                            note(&mut sum, line, "Failed", r.clone());
                            failed_rows.push((line, "Failed", r, row));
                            continue;
                        }
                    };
                    if !dry {
                        sqlx::query("update records set data=$2, search_text=$3, dup_keys=$4, row_version=row_version+1, updated_at=now() where id=$1")
                            .bind(id).bind(Value::Object(merged.clone())).bind(query_engine::search_text(&merged)).bind(dup_keys(res, &merged)).execute(&mut **tx).await?;
                    }
                    sum.updated += 1;
                }
                Some(_) => {
                    let reason = format!("Already exists ({})", keys.join(", "));
                    sum.skipped += 1;
                    note(&mut sum, line, "Skipped", reason.clone());
                    failed_rows.push((line, "Skipped", reason, row));
                }
                None => {
                    if !dry {
                        self.insert_in(tx, ctx, res, &clean).await?;
                    }
                    sum.created += 1;
                }
            }
            if let (Some(job), false) = (job, dry) {
                if (i + 1) % 200 == 0 {
                    // progress goes through another connection so the page can poll while the import is still open
                    if let Ok(mut t2) = self.tx(ctx).await {
                        let _ = sqlx::query("update jobs set done=$2 where id=$1")
                            .bind(job)
                            .bind((i + 1) as i64)
                            .execute(&mut *t2)
                            .await;
                        let _ = t2.commit().await;
                    }
                }
            }
        }
        let mut w = csv::Writer::from_writer(vec![]);
        let mut head: Vec<String> = vec!["File row".into(), "Result".into(), "Reason".into()];
        head.extend(p.headers.iter().cloned());
        w.write_record(&head)
            .map_err(|e| AppError::Internal(e.to_string()))?;
        for (line, result, reason, row) in &failed_rows {
            let mut rec = vec![line.to_string(), result.to_string(), reason.clone()];
            rec.extend(row.iter().map(|c| crate::exporter::csv_safe(c)));
            w.write_record(&rec)
                .map_err(|e| AppError::Internal(e.to_string()))?;
        }
        let failed_csv = w
            .into_inner()
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(Outcome {
            summary: sum,
            failed_csv,
        })
    }

    /// Template CSV with one header per column, ready to fill in and upload.
    pub fn import_template(&self, res_key: &str) -> Res<Vec<u8>> {
        let res = res_of(res_key)?;
        if !res.import {
            return bad(format!("Import is not available for {}.", res.label));
        }
        let mut w = csv::Writer::from_writer(vec![]);
        w.write_record(res.cols.iter().map(|c| c.label))
            .map_err(|e| AppError::Internal(e.to_string()))?;
        w.into_inner()
            .map_err(|e| AppError::Internal(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn csv_with_bom_semicolons_and_blank_lines() {
        let p = parse_file(
            "a.csv",
            b"\xEF\xBB\xBFName;Email\nAna;a@x.com\n\n;;\nBo;b@x.com\n",
        )
        .unwrap();
        assert_eq!(p.headers, vec!["Name", "Email"]);
        assert_eq!(p.rows.len(), 2);
    }
    #[test]
    fn bad_files_are_rejected_with_clear_messages() {
        assert!(parse_file("a.pdf", b"x").is_err());
        assert!(parse_file("a.csv", b"Name,Email\n").is_err());
        assert!(parse_file("a.csv", b"").is_err());
        assert!(parse_file("a.csv", &[0xff, 0xfe, 0x00]).is_err());
    }
    #[test]
    fn column_matching_uses_labels_and_aliases_once() {
        let r = shared::resource("people").unwrap();
        let h: Vec<String> = [
            "Full Name",
            "E-mail",
            "Phone",
            "Job title",
            "Phone Number",
            "Junk",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let m = suggest_mapping(r, &h);
        assert_eq!(
            m,
            vec![
                Some("name".into()),
                Some("email".into()),
                Some("phone_number".into()),
                Some("job_title".into()),
                None,
                None
            ]
        );
    }
}

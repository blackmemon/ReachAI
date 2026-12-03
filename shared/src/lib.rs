//! Types and tables used by the server, the command line and the Iced frontend.
//! Resource names, column names and wording come from the ReachAI design artifact.

use serde::{Deserialize, Serialize};

pub mod integrations;
pub mod perms;
pub mod registry;

pub use registry::{resource, ColKind, Column, Resource, RESOURCES};

/// Error body sent by the server for every failed request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    pub error: String,
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Filter {
    pub col: String,
    /// eq, neq, contains, starts, gt, lt, in, empty, not_empty
    pub op: String,
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SortKey {
    pub col: String,
    #[serde(default)]
    pub desc: bool,
}

/// One list request: search, filters, sort and page. Used by the table, the export and the CLI.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListQuery {
    #[serde(default)]
    pub search: String,
    #[serde(default)]
    pub filters: Vec<Filter>,
    #[serde(default)]
    pub sort: Vec<SortKey>,
    #[serde(default)]
    pub page: i64,
    #[serde(default)]
    pub page_size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Row {
    pub id: String,
    pub data: serde_json::Map<String, serde_json::Value>,
    pub row_version: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub rows: Vec<Row>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Me {
    pub user_id: String,
    pub name: String,
    pub email: String,
    pub role: String,
    #[serde(default)]
    pub tenant: String,
    pub perms: perms::PermMap,
    pub csrf: String,
}

/// Export request. `ids` empty means all rows that match the query.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportRequest {
    pub format: String, // csv | xlsx
    #[serde(default)]
    pub ids: Vec<String>,
    #[serde(default)]
    pub query: ListQuery,
    /// true = every field, false = the visible columns in `columns`
    #[serde(default)]
    pub all_fields: bool,
    #[serde(default)]
    pub columns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobStatus {
    pub id: String,
    pub kind: String,
    pub state: String, // queued | running | done | failed
    pub done: i64,
    pub total: i64,
    pub message: String,
    #[serde(default)]
    pub summary: serde_json::Value,
}

/// Normalise a phone number for duplicate checks: keep digits only.
pub fn norm_phone(s: &str) -> String {
    let d: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    if d.len() < 7 {
        String::new()
    } else {
        d
    }
}

/// Normalise an email for duplicate checks.
pub fn norm_email(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Normalise a website: no scheme, no www, no trailing slash, lower case.
pub fn norm_site(s: &str) -> String {
    let mut t = s.trim().to_lowercase();
    for p in ["https://", "http://"] {
        if let Some(r) = t.strip_prefix(p) {
            t = r.to_string();
        }
    }
    if let Some(r) = t.strip_prefix("www.") {
        t = r.to_string();
    }
    t.trim_end_matches('/').to_string()
}

pub fn norm_name(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn valid_email(s: &str) -> bool {
    let s = s.trim();
    let mut parts = s.split('@');
    let (Some(a), Some(b), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !a.is_empty()
        && b.contains('.')
        && !b.starts_with('.')
        && !b.ends_with('.')
        && !s.contains(char::is_whitespace)
}

pub fn valid_phone(s: &str) -> bool {
    let t = s.trim();
    let digits = t.chars().filter(|c| c.is_ascii_digit()).count();
    t.chars()
        .all(|c| c.is_ascii_digit() || " +().-".contains(c))
        && (7..=15).contains(&digits)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalisers() {
        assert_eq!(norm_site("HTTPS://www.Example.com/"), "example.com");
        assert_eq!(norm_phone("+1 (555) 010-0000"), "15550100000");
        assert_eq!(norm_phone("12"), "");
        assert!(valid_email("a@b.co") && !valid_email("a@b") && !valid_email("a b@c.com"));
        assert!(valid_phone("+1 555 000 0000") && !valid_phone("abc"));
    }
}

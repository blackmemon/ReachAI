//! Universal Data Query Engine: one place that turns search, filters, sort and paging into SQL.
//! Used by the tables, the exports and the command line, so all three give the same rows.
//! Column keys are checked against the registry and never come from the client unchecked.
//! Values are always passed as bind parameters (all as text, cast inside the SQL).

use shared::registry::{ColKind, Resource};
use shared::ListQuery;

#[derive(Debug, PartialEq)]
pub struct Built {
    pub where_sql: String,
    /// $1 is always the resource key; the rest follow in order.
    pub params: Vec<String>,
    pub order_sql: String,
    pub limit: i64,
    pub offset: i64,
    pub page: i64,
    pub page_size: i64,
}

#[derive(Debug, PartialEq)]
pub struct QueryError(pub String);

pub const MAX_PAGE_SIZE: i64 = 200;
pub const DEFAULT_PAGE_SIZE: i64 = 25;

fn like_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

fn expr(key: &str) -> String {
    format!("(data->>'{key}')")
}

pub fn build(res: &Resource, q: &ListQuery, ids: &[String]) -> Result<Built, QueryError> {
    let mut params: Vec<String> = vec![res.key.to_string()];
    let mut w: Vec<String> = vec!["resource = $1".to_string()];

    let push = |params: &mut Vec<String>, v: String| -> usize {
        params.push(v);
        params.len()
    };

    if !ids.is_empty() {
        for id in ids {
            if id.len() != 36 || !id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
                return Err(QueryError(format!("'{id}' is not a valid record id")));
            }
        }
        let n = push(&mut params, ids.join(","));
        w.push(format!("id = any(string_to_array(${n}, ',')::uuid[])"));
    }

    let search = q.search.trim();
    if !search.is_empty() {
        let n = push(&mut params, like_escape(&search.to_lowercase()));
        w.push(format!("search_text like '%' || ${n} || '%' escape '\\'"));
    }

    for f in &q.filters {
        let col = res
            .col(&f.col)
            .ok_or_else(|| QueryError(format!("'{}' is not a column of {}", f.col, res.label)))?;
        let e = expr(col.key);
        let v = f.value.trim().to_string();
        let numeric = col.kind == ColKind::Number;
        let cond = match f.op.as_str() {
            "empty" => format!("coalesce({e}, '') = ''"),
            "not_empty" => format!("coalesce({e}, '') <> ''"),
            "eq" | "neq" => {
                let n = push(&mut params, v.to_lowercase());
                let op = if f.op == "eq" { "=" } else { "<>" };
                format!("lower(coalesce({e}, '')) {op} ${n}")
            }
            "contains" => {
                let n = push(&mut params, like_escape(&v.to_lowercase()));
                format!("lower(coalesce({e}, '')) like '%' || ${n} || '%' escape '\\'")
            }
            "starts" => {
                let n = push(&mut params, like_escape(&v.to_lowercase()));
                format!("lower(coalesce({e}, '')) like ${n} || '%' escape '\\'")
            }
            "gt" | "lt" => {
                let op = if f.op == "gt" { ">" } else { "<" };
                if numeric {
                    v.parse::<f64>()
                        .map_err(|_| QueryError(format!("'{v}' is not a number")))?;
                    let n = push(&mut params, v);
                    format!("nullif({e}, '')::numeric {op} (${n}::text)::numeric")
                } else {
                    let n = push(&mut params, v);
                    format!("coalesce({e}, '') {op} ${n}")
                }
            }
            "in" => {
                let n = push(&mut params, v.to_lowercase());
                format!("lower(coalesce({e}, '')) = any(string_to_array(${n}, ','))")
            }
            other => return Err(QueryError(format!("unknown filter '{other}'"))),
        };
        w.push(cond);
    }

    let mut order: Vec<String> = vec![];
    for s in &q.sort {
        let col = res
            .col(&s.col)
            .ok_or_else(|| QueryError(format!("cannot sort by '{}'", s.col)))?;
        let e = expr(col.key);
        let dir = if s.desc { "desc" } else { "asc" };
        if col.kind == ColKind::Number {
            order.push(format!("nullif({e}, '')::numeric {dir} nulls last"));
        } else {
            order.push(format!("lower(coalesce({e}, '')) {dir}"));
        }
    }
    if order.is_empty() {
        order.push("created_at desc".into());
    }
    order.push("id".into());

    let page_size = if q.page_size <= 0 {
        DEFAULT_PAGE_SIZE
    } else {
        q.page_size.min(MAX_PAGE_SIZE)
    };
    let page = q.page.max(1);
    Ok(Built {
        where_sql: w.join(" and "),
        params,
        order_sql: order.join(", "),
        limit: page_size,
        offset: (page - 1) * page_size,
        page,
        page_size,
    })
}

/// Text stored for search: every value of the record, lower case.
pub fn search_text(data: &serde_json::Map<String, serde_json::Value>) -> String {
    data.values()
        .filter_map(|v| v.as_str())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::{resource, Filter, SortKey};

    fn people() -> &'static Resource {
        resource("people").unwrap()
    }

    #[test]
    fn default_query_is_newest_first_with_paging() {
        let b = build(people(), &ListQuery::default(), &[]).unwrap();
        assert_eq!(b.where_sql, "resource = $1");
        assert_eq!(b.order_sql, "created_at desc, id");
        assert_eq!((b.limit, b.offset), (25, 0));
    }

    #[test]
    fn search_and_filters_use_bind_parameters_only() {
        let q = ListQuery {
            search: "O'Brien; drop table records".into(),
            filters: vec![Filter {
                col: "status".into(),
                op: "eq".into(),
                value: "Active".into(),
            }],
            sort: vec![SortKey {
                col: "name".into(),
                desc: true,
            }],
            page: 3,
            page_size: 10,
        };
        let b = build(people(), &q, &[]).unwrap();
        assert!(!b.where_sql.contains("drop"));
        assert_eq!(b.params.len(), 3);
        assert_eq!(b.offset, 20);
        assert!(b
            .order_sql
            .starts_with("lower(coalesce((data->>'name'), '')) desc"));
    }

    #[test]
    fn unknown_columns_and_bad_ops_are_rejected() {
        let bad = ListQuery {
            filters: vec![Filter {
                col: "x') or 1=1 --".into(),
                op: "eq".into(),
                value: "a".into(),
            }],
            ..Default::default()
        };
        assert!(build(people(), &bad, &[]).is_err());
        let bad_op = ListQuery {
            filters: vec![Filter {
                col: "name".into(),
                op: "like".into(),
                value: "a".into(),
            }],
            ..Default::default()
        };
        assert!(build(people(), &bad_op, &[]).is_err());
        let bad_sort = ListQuery {
            sort: vec![SortKey {
                col: "nope".into(),
                desc: false,
            }],
            ..Default::default()
        };
        assert!(build(people(), &bad_sort, &[]).is_err());
        assert!(build(people(), &ListQuery::default(), &["not-an-id".to_string()]).is_err());
    }

    #[test]
    fn numeric_filter_needs_a_number_and_page_size_is_capped() {
        let r = resource("companies").unwrap();
        let q = ListQuery {
            filters: vec![Filter {
                col: "people".into(),
                op: "gt".into(),
                value: "abc".into(),
            }],
            ..Default::default()
        };
        assert!(build(r, &q, &[]).is_err());
        let q = ListQuery {
            page_size: 100000,
            page: -4,
            ..Default::default()
        };
        let b = build(r, &q, &[]).unwrap();
        assert_eq!((b.page, b.page_size), (1, 200));
    }
}

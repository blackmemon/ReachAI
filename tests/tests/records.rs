use serde_json::{json, Value};
use tests::*;

/// A valid record for any resource: fills only the required columns.
fn minimal(res: &shared::Resource) -> Value {
    let mut m = serde_json::Map::new();
    for c in res.cols.iter().filter(|c| c.required) {
        let v = match c.kind {
            shared::ColKind::Email => "a@example.com".to_string(),
            _ => format!("{} sample", c.label),
        };
        m.insert(c.key.into(), json!(v));
    }
    Value::Object(m)
}

#[tokio::test]
async fn every_page_supports_create_read_update_list_delete() {
    let h = Harness::new().await;
    let u = h.signup("crud").await;
    for res in shared::RESOURCES {
        let id = u.make(res.key, minimal(res)).await;
        let got = u.get(&format!("/api/records/{}/{id}", res.key)).await;
        assert_eq!(got.status, 200, "{}", res.key);
        let name_key = res
            .cols
            .iter()
            .find(|c| c.kind == shared::ColKind::Text)
            .unwrap()
            .key;
        let mut data = got.body["data"].clone();
        data[name_key] = json!("sample edited");
        let up = u
            .put(
                &format!("/api/records/{}/{id}", res.key),
                json!({"data": data, "row_version": got.body["row_version"]}),
            )
            .await;
        assert_eq!(up.status, 200, "{} {:?}", res.key, up.body);
        assert_eq!(up.body["row_version"], 2);
        let list = u.get(&format!("/api/records/{}", res.key)).await;
        assert_eq!(list.body["total"], 1, "{}", res.key);
        assert!(list.body["rows"][0]["data"][name_key]
            .as_str()
            .unwrap()
            .ends_with("edited"));
        assert_eq!(
            u.delete(&format!("/api/records/{}/{id}", res.key))
                .await
                .status,
            200
        );
        assert_eq!(
            u.get(&format!("/api/records/{}/{id}", res.key))
                .await
                .status,
            404
        );
    }
}

#[tokio::test]
async fn validation_errors_name_the_column() {
    let h = Harness::new().await;
    let u = h.signup("val").await;
    let r = u
        .post(
            "/api/records/people",
            json!({"name": "Ana", "email": "bad"}),
        )
        .await;
    assert_eq!(r.status, 400);
    assert_eq!(r.body["error"], "Email is not a valid email address");
    assert_eq!(
        u.post("/api/records/people", json!({"email": "a@b.co"}))
            .await
            .body["error"],
        "Name is required"
    );
    assert_eq!(
        u.post(
            "/api/records/meetings",
            json!({"meeting": "x", "with": "y", "date": "31/12/2026"})
        )
        .await
        .status,
        400
    );
    assert_eq!(
        u.post(
            "/api/records/people",
            json!({"name": "A", "status": "Banana"})
        )
        .await
        .status,
        400
    );
    assert_eq!(u.post("/api/records/nope", json!({})).await.status, 404);
    assert_eq!(
        u.post(
            "/api/records/people",
            json!({"name": "A", "unknown_field": "x"})
        )
        .await
        .status,
        400
    );
}

#[tokio::test]
async fn search_filter_sort_and_paging() {
    let h = Harness::new().await;
    let u = h.signup("query").await;
    for (n, co, st) in [
        ("Charlie", "Zeta", "Active"),
        ("alice", "Acme", "Replied"),
        ("Bob", "Acme", "Active"),
        ("Dana", "Beta", "Active"),
        ("Eve", "Acme", "Active"),
    ] {
        u.make("people", json!({"name": n, "company": co, "status": st, "email": format!("{}@x.com", n.to_lowercase())})).await;
    }
    let q = |s: &str| format!("/api/records/people{s}");
    assert_eq!(u.get(&q("?search=ACME")).await.body["total"], 3);
    assert_eq!(
        u.get(&q("?search=o%27brien%3B%20drop")).await.body["total"],
        0
    );
    assert_eq!(
        u.get(&q("?filter=status:eq:Replied")).await.body["total"],
        1
    );
    assert_eq!(
        u.get(&q("?filter=company:eq:acme&filter=status:eq:active"))
            .await
            .body["total"],
        2
    );
    assert_eq!(u.get(&q("?filter=name:starts:b")).await.body["total"], 1);
    assert_eq!(u.get(&q("?filter=website:empty:")).await.body["total"], 5);
    assert_eq!(u.get(&q("?filter=email:not_empty:")).await.body["total"], 5);
    let sorted = u.get(&q("?sort=name")).await;
    let names: Vec<&str> = sorted.body["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["data"]["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        vec!["alice", "Bob", "Charlie", "Dana", "Eve"],
        "sort ignores case"
    );
    let desc = u.get(&q("?sort=name:desc&page_size=2&page=2")).await;
    assert_eq!(desc.body["total"], 5);
    assert_eq!(desc.body["rows"].as_array().unwrap().len(), 2);
    assert_eq!(desc.body["rows"][0]["data"]["name"], "Charlie");
    // bad column, bad operator and bad number
    assert_eq!(u.get(&q("?filter=x:eq:1")).await.status, 400);
    assert_eq!(u.get(&q("?filter=name:like:1")).await.status, 400);
    assert_eq!(u.get(&q("?sort=hack%27")).await.status, 400);
    u.make("companies", json!({"company": "N1", "people": "5"}))
        .await;
    u.make("companies", json!({"company": "N2", "people": "30"}))
        .await;
    assert_eq!(
        u.get("/api/records/companies?filter=people:gt:10")
            .await
            .body["total"],
        1,
        "numbers compare as numbers, not text"
    );
    let by_num = u.get("/api/records/companies?sort=people:desc").await;
    assert_eq!(by_num.body["rows"][0]["data"]["company"], "N2");
    assert_eq!(
        u.get("/api/records/companies?filter=people:gt:abc")
            .await
            .status,
        400
    );
    // POST query form used by the command line
    let p = u
        .post(
            "/api/records/people/query",
            json!({"search": "dana", "page": 1, "page_size": 10}),
        )
        .await;
    assert_eq!(p.body["total"], 1);
}

#[tokio::test]
async fn edits_check_the_version_number() {
    let h = Harness::new().await;
    let u = h.signup("ver").await;
    let id = u.make("people", json!({"name": "Ana"})).await;
    let r = u.get(&format!("/api/records/people/{id}")).await;
    let ok = u
        .put(
            &format!("/api/records/people/{id}"),
            json!({"data": {"name": "Ana B"}, "row_version": r.body["row_version"]}),
        )
        .await;
    assert_eq!(ok.status, 200);
    let stale = u
        .put(
            &format!("/api/records/people/{id}"),
            json!({"data": {"name": "Ana C"}, "row_version": r.body["row_version"]}),
        )
        .await;
    assert_eq!(stale.status, 409);
    assert_eq!(
        u.put(
            &format!("/api/records/people/{id}"),
            json!({"data": {"name": "X"}})
        )
        .await
        .status,
        400
    );
}

#[tokio::test]
async fn permissions_apply_to_every_action() {
    let h = Harness::new().await;
    let owner = h.signup("perm").await;
    let id = owner.make("people", json!({"name": "Ana"})).await;
    let member = owner.add_user(&h, "Member", "m").await;
    let viewer = owner.add_user(&h, "Viewer", "w").await;
    // Member: view, create, edit, export. Not delete, not settings.
    assert_eq!(member.get("/api/records/people").await.status, 200);
    assert_eq!(
        member
            .post("/api/records/people", json!({"name": "Bo"}))
            .await
            .status,
        201
    );
    assert_eq!(
        member
            .delete(&format!("/api/records/people/{id}"))
            .await
            .status,
        403
    );
    assert_eq!(member.get("/api/settings/company").await.status, 403);
    assert_eq!(member.get("/api/integrations").await.status, 403);
    assert_eq!(member.get("/api/users").await.status, 403);
    // Viewer: view only
    assert_eq!(viewer.get("/api/records/people").await.status, 200);
    assert_eq!(
        viewer
            .post("/api/records/people", json!({"name": "Cy"}))
            .await
            .status,
        403
    );
    assert_eq!(
        viewer
            .put(
                &format!("/api/records/people/{id}"),
                json!({"data": {"name": "Z"}, "row_version": 1})
            )
            .await
            .status,
        403
    );
    assert_eq!(
        viewer
            .post("/api/records/people/export", json!({"format": "csv"}))
            .await
            .status,
        403
    );
    assert_eq!(
        viewer
            .upload(
                "/api/records/people/import/upload",
                "a.csv",
                b"Name\nA\n".to_vec()
            )
            .await
            .status,
        403
    );
    // The page list only has pages the role may view
    assert!(
        viewer.get("/api/meta").await.body["resources"]
            .as_array()
            .unwrap()
            .len()
            > 10
    );
    // A custom role: may view Follow-ups and Tasks only. People are hidden and denied.
    let role = owner
        .post(
            "/api/roles",
            json!({"name": "Contractor", "perms": {"followups": ["view"]}}),
        )
        .await;
    assert_eq!(role.status, 200, "{:?}", role.body);
    let c = owner.add_user(&h, "Contractor", "c").await;
    assert_eq!(c.get("/api/records/tasks").await.status, 200);
    assert_eq!(c.get("/api/records/people").await.status, 403);
    let pages = c.get("/api/meta").await.body["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["key"].as_str().unwrap().to_string())
        .collect::<Vec<_>>();
    assert!(pages.contains(&"tasks".to_string()) && !pages.contains(&"people".to_string()));
    // roles in use cannot be deleted; the Owner role cannot be edited
    let rid = role.body["id"].as_str().unwrap().to_string();
    assert_eq!(owner.delete(&format!("/api/roles/{rid}")).await.status, 409);
    let roles = owner.get("/api/roles").await;
    let owner_role = roles.body["roles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == "Owner")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        owner
            .put(
                &format!("/api/roles/{owner_role}"),
                json!({"name": "Owner", "perms": {}})
            )
            .await
            .status,
        400
    );
    // the last Owner cannot be removed or switched off
    let me = owner.get("/api/users").await;
    let my_id = me
        .body
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["email"] == owner.email)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        owner
            .send(
                "PATCH",
                &format!("/api/users/{my_id}"),
                Some(json!({"active": false}))
            )
            .await
            .status,
        400
    );
}

#[tokio::test]
async fn dashboard_counts_real_records_and_hides_pages_without_view_right() {
    let h = Harness::new().await;
    let o = h.signup("dash").await;
    o.make("people", json!({"name": "A"})).await;
    o.make("people", json!({"name": "B"})).await;
    o.make("tasks", json!({"task": "t1", "status": "Open"}))
        .await;
    o.make("tasks", json!({"task": "t2", "status": "Done"}))
        .await;
    o.make(
        "meetings",
        json!({"meeting": "m", "with": "x", "date": "2999-01-01"}),
    )
    .await;
    let d = o.get("/api/dashboard").await.body;
    assert_eq!(d["counts"]["people"], 2);
    assert_eq!(d["open_tasks"], 1);
    assert_eq!(d["upcoming_meetings"], 1);
    let empty = h.signup("dash2").await.get("/api/dashboard").await.body;
    assert_eq!(
        empty["counts"]["people"], 0,
        "a new company starts with no data"
    );
}

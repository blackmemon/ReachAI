use serde_json::json;
use tests::*;
use uuid::Uuid;

#[tokio::test]
async fn one_company_never_sees_another_companys_data() {
    let h = Harness::new().await;
    let a = h.signup("tenA").await;
    let b = h.signup("tenB").await;
    let id_a = a
        .make(
            "people",
            json!({"name": "Secret Person", "email": "secret@a.com"}),
        )
        .await;
    let id_b = b.make("people", json!({"name": "B Person"})).await;
    // list, search, get, update, delete and bulk delete: all blind to the other company
    assert_eq!(b.get("/api/records/people").await.body["total"], 1);
    assert_eq!(
        b.get("/api/records/people?search=secret").await.body["total"],
        0
    );
    assert_eq!(
        b.get(&format!("/api/records/people/{id_a}")).await.status,
        404
    );
    assert_eq!(
        b.put(
            &format!("/api/records/people/{id_a}"),
            json!({"data": {"name": "Hacked"}, "row_version": 1})
        )
        .await
        .status,
        404
    );
    assert_eq!(
        b.delete(&format!("/api/records/people/{id_a}")).await.body["deleted"],
        0
    );
    assert_eq!(
        b.post("/api/records/people/delete", json!({"ids": [id_a]}))
            .await
            .body["deleted"],
        0
    );
    assert_eq!(
        a.get(&format!("/api/records/people/{id_a}")).await.body["data"]["name"],
        "Secret Person"
    );
    // exports only contain the caller's rows, and the other company cannot fetch the file
    let ex = a
        .post("/api/records/people/export", json!({"format": "csv"}))
        .await;
    let job = ex.body["id"].as_str().unwrap().to_string();
    for _ in 0..40 {
        if a.get(&format!("/api/jobs/{job}")).await.body["state"] == "done" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(b.get(&format!("/api/jobs/{job}")).await.status, 404);
    assert_eq!(b.get(&format!("/api/jobs/{job}/file")).await.status, 404);
    let bex = b
        .post("/api/records/people/export", json!({"format": "csv"}))
        .await;
    let bjob = bex.body["id"].as_str().unwrap().to_string();
    for _ in 0..40 {
        if b.get(&format!("/api/jobs/{bjob}")).await.body["state"] == "done" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let file = String::from_utf8(b.get(&format!("/api/jobs/{bjob}/file")).await.raw).unwrap();
    assert!(file.contains("B Person") && !file.contains("Secret"));
    let _ = id_b;
    // settings, users, roles and integrations are separate too
    a.put("/api/settings/company", json!({"name": "Company A"}))
        .await;
    assert_eq!(b.get("/api/settings/company").await.body, json!({}));
    assert!(!b
        .get("/api/users")
        .await
        .body
        .to_string()
        .contains(&a.email));
    // the same unique role names exist in both companies without clashing
    assert_eq!(
        b.get("/api/roles").await.body["roles"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
}

#[tokio::test]
async fn database_level_row_security_blocks_even_raw_queries() {
    let h = Harness::new().await;
    let a = h.signup("rlsA").await;
    let b = h.signup("rlsB").await;
    a.make("people", json!({"name": "A1"})).await;
    a.make("people", json!({"name": "A2"})).await;
    b.make("people", json!({"name": "B1"})).await;
    let tenant_of = |u: &User| {
        let p = h.app.pool.clone();
        let uid: Uuid = u.id.parse().unwrap();
        async move {
            sqlx::query_scalar::<_, Uuid>("select tenant_id from auth_accounts where user_id = $1")
                .bind(uid)
                .fetch_one(&p)
                .await
                .unwrap()
        }
    };
    let (ta, tb) = (tenant_of(&a).await, tenant_of(&b).await);
    // a bare "select *" with tenant A set sees only A rows, even without any WHERE
    let mut tx = database::begin_tenant(&h.app.pool, ta).await.unwrap();
    let n: i64 = sqlx::query_scalar("select count(*) from records")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(n, 2);
    // trying to write a row for tenant B while acting as A is refused by the database
    let r = sqlx::query(
        "insert into records (id, tenant_id, resource, data) values ($1,$2,'people','{}')",
    )
    .bind(Uuid::new_v4())
    .bind(tb)
    .execute(&mut *tx)
    .await;
    assert!(r.is_err(), "cross-tenant insert must fail");
    drop(tx);
    // with no tenant set the app role sees nothing at all
    let n: i64 = sqlx::query_scalar("select count(*) from records")
        .fetch_one(&h.app.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
    for t in [
        "users",
        "roles",
        "settings",
        "integrations",
        "jobs",
        "audit_log",
        "tenants",
    ] {
        let n: i64 = sqlx::query_scalar(&format!("select count(*) from {t}"))
            .fetch_one(&h.app.pool)
            .await
            .unwrap();
        assert_eq!(n, 0, "{t} must be hidden without a tenant");
    }
}

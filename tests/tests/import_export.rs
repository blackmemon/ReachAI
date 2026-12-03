use serde_json::{json, Value};
use tests::*;

async fn wait(u: &User, job: &str) -> Value {
    for _ in 0..100 {
        let j = u.get(&format!("/api/jobs/{job}")).await.body;
        if j["state"] == "done" || j["state"] == "failed" {
            return j;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("job did not finish");
}

async fn do_import(u: &User, res: &str, file: &str, bytes: Vec<u8>, dup: &str) -> (Value, String) {
    let up = u
        .upload(&format!("/api/records/{res}/import/upload"), file, bytes)
        .await;
    assert_eq!(up.status, 200, "{:?}", up.body);
    let job = up.body["job_id"].as_str().unwrap().to_string();
    let opts = json!({"mapping": up.body["suggested"], "on_duplicate": dup});
    let r = u.post(&format!("/api/imports/{job}/run"), opts).await;
    assert_eq!(r.status, 202, "{:?}", r.body);
    (wait(u, &job).await, job)
}

#[tokio::test]
async fn csv_import_creates_rows_and_detects_duplicates_by_email_or_phone() {
    let h = Harness::new().await;
    let u = h.signup("imp1").await;
    u.make(
        "people",
        json!({"name": "Existing Ed", "email": "ed@x.com"}),
    )
    .await;
    u.make(
        "people",
        json!({"name": "Phone Pat", "phone_number": "+1 555 010 0000"}),
    )
    .await;
    let csv = "Name,Company,Email,Phone\n\
        New Ann,Acme,ann@x.com,\n\
        Ed Again,Acme,ED@X.COM,\n\
        Pat Again,Beta,,(1) 555-010-0000\n\
        Dup In File,Acme,ann@x.com,\n\
        Bad Mail,Acme,not-an-email,\n\
        ,Acme,noname@x.com,\n\
        Fresh Fay,Gamma,fay@x.com,+44 20 7946 0958\n";
    let (job, id) = do_import(&u, "people", "p.csv", csv.as_bytes().to_vec(), "skip").await;
    assert_eq!(job["state"], "done", "{job}");
    let s = &job["summary"];
    assert_eq!(
        (
            s["total"].as_i64(),
            s["created"].as_i64(),
            s["skipped"].as_i64(),
            s["failed"].as_i64(),
            s["updated"].as_i64()
        ),
        (Some(7), Some(2), Some(3), Some(2), Some(0)),
        "{s}"
    );
    assert_eq!(u.get("/api/records/people").await.body["total"], 4);
    // failed rows file lists the reason for every row that was not saved
    let f = String::from_utf8(u.get(&format!("/api/jobs/{id}/file")).await.raw).unwrap();
    assert!(
        f.starts_with("File row,Result,Reason,Name,Company,Email,Phone"),
        "{f}"
    );
    assert!(f.contains("Email is not a valid email address"));
    assert!(f.contains("Name is required"));
    assert!(f.contains("Already exists"));
    assert!(f.contains("Duplicate of row 2 in this file"));
    assert_eq!(f.lines().count(), 1 + 5);
}

#[tokio::test]
async fn update_mode_fills_existing_rows_without_blanking_other_fields() {
    let h = Harness::new().await;
    let u = h.signup("imp2").await;
    let id = u.make("people", json!({"name": "Old Name", "email": "same@x.com", "location": "Paris", "job_title": "CTO"})).await;
    let csv = "Name,Email,Job Title\nNew Name,same@x.com,\n";
    let (job, _) = do_import(&u, "people", "p.csv", csv.as_bytes().to_vec(), "update").await;
    assert_eq!(job["summary"]["updated"], 1);
    let r = u.get(&format!("/api/records/people/{id}")).await.body;
    assert_eq!(r["data"]["name"], "New Name");
    assert_eq!(
        r["data"]["location"], "Paris",
        "fields not in the file are kept"
    );
    assert_eq!(
        r["data"]["job_title"], "CTO",
        "an empty cell does not erase a value"
    );
    assert_eq!(r["row_version"], 2);
    assert_eq!(u.get("/api/records/people").await.body["total"], 1);
}

#[tokio::test]
async fn check_before_saving_writes_nothing_and_mapping_is_validated() {
    let h = Harness::new().await;
    let u = h.signup("imp3").await;
    let csv = "Full Name,E-mail,Mobile,Extra\nAna,ana@x.com,+1 555 000 0001,zzz\nBo,bo@x.com,+1 555 000 0002,zzz\n";
    let up = u
        .upload(
            "/api/records/people/import/upload",
            "p.csv",
            csv.as_bytes().to_vec(),
        )
        .await;
    assert_eq!(
        up.body["headers"],
        json!(["Full Name", "E-mail", "Mobile", "Extra"])
    );
    assert_eq!(
        up.body["suggested"],
        json!(["name", "email", "phone_number", null]),
        "columns are matched by name and by common alternatives"
    );
    assert_eq!(up.body["total_rows"], 2);
    let job = up.body["job_id"].as_str().unwrap();
    let chk = u
        .post(
            &format!("/api/imports/{job}/check"),
            json!({"mapping": up.body["suggested"], "on_duplicate": "skip"}),
        )
        .await;
    assert_eq!(chk.status, 200);
    assert_eq!(chk.body["created"], 2);
    assert_eq!(
        u.get("/api/records/people").await.body["total"],
        0,
        "check must not save"
    );
    // wrong mappings
    for bad in [
        json!({"mapping": [null, "email", null, null], "on_duplicate": "skip"}),
        json!({"mapping": ["name", "name", null, null], "on_duplicate": "skip"}),
        json!({"mapping": ["name", "bogus", null, null], "on_duplicate": "skip"}),
        json!({"mapping": ["name"], "on_duplicate": "skip"}),
        json!({"mapping": ["name", null, null, null], "on_duplicate": "merge"}),
    ] {
        assert_eq!(
            u.post(&format!("/api/imports/{job}/check"), bad)
                .await
                .status,
            400
        );
    }
    // a custom mapping from the user is used
    let chk = u
        .post(
            &format!("/api/imports/{job}/check"),
            json!({"mapping": ["name", null, "phone_number", null], "on_duplicate": "skip"}),
        )
        .await;
    assert_eq!(chk.body["created"], 2);
    // run once; running again is refused
    assert_eq!(
        u.post(
            &format!("/api/imports/{job}/run"),
            json!({"mapping": ["name", "email", null, null], "on_duplicate": "skip"})
        )
        .await
        .status,
        202
    );
    wait(&u, job).await;
    assert_eq!(
        u.post(
            &format!("/api/imports/{job}/run"),
            json!({"mapping": ["name", "email", null, null], "on_duplicate": "skip"})
        )
        .await
        .status,
        409
    );
    assert_eq!(u.get("/api/records/people").await.body["total"], 2);
}

#[tokio::test]
async fn xlsx_import_and_company_duplicates_by_name_or_website() {
    let h = Harness::new().await;
    let u = h.signup("imp4").await;
    u.make(
        "companies",
        json!({"company": "Acme Inc", "website": "acme.com"}),
    )
    .await;
    let mut wb = rust_xlsxwriter::Workbook::new();
    let ws = wb.add_worksheet();
    for (c, t) in ["Company", "Website", "Industry"].iter().enumerate() {
        ws.write_string(0, c as u16, *t).unwrap();
    }
    for (r, row) in [
        ["acme   inc", "other.com", "X"],
        ["Different", "https://www.ACME.com/", "Y"],
        ["Brand New", "brandnew.io", "Z"],
    ]
    .iter()
    .enumerate()
    {
        for (c, t) in row.iter().enumerate() {
            ws.write_string(r as u32 + 1, c as u16, *t).unwrap();
        }
    }
    let bytes = wb.save_to_buffer().unwrap();
    let (job, _) = do_import(&u, "companies", "c.xlsx", bytes, "skip").await;
    let s = &job["summary"];
    assert_eq!(
        (s["created"].as_i64(), s["skipped"].as_i64()),
        (Some(1), Some(2)),
        "{s}"
    );
    assert_eq!(u.get("/api/records/companies").await.body["total"], 2);
}

#[tokio::test]
async fn import_is_only_for_people_and_companies_and_rejects_bad_files() {
    let h = Harness::new().await;
    let u = h.signup("imp5").await;
    for res in ["tasks", "emails", "calls", "contracts", "r_comp"] {
        assert_eq!(
            u.upload(
                &format!("/api/records/{res}/import/upload"),
                "a.csv",
                b"Task\nx\n".to_vec()
            )
            .await
            .status,
            400,
            "{res}"
        );
        assert_eq!(
            u.get(&format!("/api/records/{res}/import/template"))
                .await
                .status,
            400
        );
    }
    assert_eq!(
        u.upload(
            "/api/records/people/import/upload",
            "a.pdf",
            b"%PDF".to_vec()
        )
        .await
        .status,
        400
    );
    assert_eq!(
        u.upload(
            "/api/records/people/import/upload",
            "a.csv",
            b"Name\n".to_vec()
        )
        .await
        .status,
        400
    );
    assert_eq!(
        u.upload(
            "/api/records/people/import/upload",
            "a.xlsx",
            b"PK not a workbook".to_vec()
        )
        .await
        .status,
        400
    );
    let big = vec![b'a'; 27 * 1024 * 1024];
    assert_eq!(
        u.upload("/api/records/people/import/upload", "a.csv", big)
            .await
            .status,
        413
    );
    let t = u.get("/api/records/people/import/template").await;
    assert_eq!(
        String::from_utf8(t.raw).unwrap().trim(),
        "Name,Company,Job Title,Phone Number,Email,Links,Website,Location,Status,Industry"
    );
    // somebody else's upload cannot be checked
    let up = u
        .upload(
            "/api/records/people/import/upload",
            "a.csv",
            b"Name\nA\n".to_vec(),
        )
        .await;
    let other = h.signup("imp5b").await;
    assert_eq!(
        other
            .post(
                &format!("/api/imports/{}/check", up.body["job_id"].as_str().unwrap()),
                json!({"mapping": ["name"], "on_duplicate": "skip"})
            )
            .await
            .status,
        404
    );
}

#[tokio::test]
async fn export_csv_and_xlsx_with_selection_filters_columns_and_all_fields() {
    let h = Harness::new().await;
    let u = h.signup("exp1").await;
    let a = u.make("people", json!({"name": "Ann", "company": "Acme", "phone_number": "+1 555 000 0001", "industry": "Tech"})).await;
    u.make(
        "people",
        json!({"name": "=HYPERLINK(\"http://evil\")", "company": "Beta"}),
    )
    .await;
    u.make("people", json!({"name": "Cy", "company": "Acme"}))
        .await;
    let run = |body: Value| {
        let u = &u;
        async move {
            let r = u.post("/api/records/people/export", body).await;
            assert_eq!(r.status, 202, "{:?}", r.body);
            let id = r.body["id"].as_str().unwrap().to_string();
            let j = wait(u, &id).await;
            assert_eq!(j["state"], "done", "{j}");
            (j, u.get(&format!("/api/jobs/{id}/file")).await.raw)
        }
    };
    // all rows, visible columns
    let (j, raw) = run(json!({"format": "csv"})).await;
    assert_eq!(j["summary"]["rows"], 3);
    let t = String::from_utf8(raw).unwrap();
    assert!(
        t.starts_with("Name,Company,Job Title,Phone Number,Email,Links,Website,Location,Status\n"),
        "{t}"
    );
    assert!(t.contains("'=HYPERLINK"), "formulas are defused: {t}");
    assert!(
        t.contains("+1 555 000 0001"),
        "phone numbers stay unchanged"
    );
    // current search + filter + sort are used
    let (_, raw) = run(json!({"format": "csv", "query": {"search": "acme", "sort": [{"col": "name", "desc": true}], "filters": [{"col": "company", "op": "eq", "value": "Acme"}]}, "columns": ["name"]})).await;
    assert_eq!(String::from_utf8(raw).unwrap(), "Name\nCy\nAnn\n");
    // selected rows only
    let (j, raw) = run(json!({"format": "csv", "ids": [a], "columns": ["name", "email"]})).await;
    assert_eq!(j["summary"]["rows"], 1);
    assert_eq!(String::from_utf8(raw).unwrap(), "Name,Email\nAnn,\n");
    // all fields includes the extra Industry field
    let (_, raw) = run(json!({"format": "csv", "all_fields": true, "ids": [a]})).await;
    let t = String::from_utf8(raw).unwrap();
    assert!(t.lines().next().unwrap().ends_with(",Industry") && t.contains("Tech"));
    // xlsx opens as a real workbook and keeps text as text
    let (_, raw) =
        run(json!({"format": "xlsx", "columns": ["name", "phone_number"], "ids": [a]})).await;
    use calamine::Reader;
    let mut wb = calamine::open_workbook_auto_from_rs(std::io::Cursor::new(raw)).unwrap();
    let name = wb.sheet_names()[0].clone();
    let rows: Vec<Vec<String>> = wb
        .worksheet_range(&name)
        .unwrap()
        .rows()
        .map(|r| r.iter().map(|c| c.to_string()).collect())
        .collect();
    assert_eq!(
        rows,
        vec![vec!["Name", "Phone Number"], vec!["Ann", "+1 555 000 0001"]]
    );
}

#[tokio::test]
async fn export_works_on_every_record_table_and_reports_clear_errors() {
    let h = Harness::new().await;
    let u = h.signup("exp2").await;
    for res in shared::RESOURCES {
        let r = u
            .post(
                &format!("/api/records/{}/export", res.key),
                json!({"format": "xlsx"}),
            )
            .await;
        assert_eq!(r.status, 202, "{}", res.key);
        assert_eq!(
            wait(&u, r.body["id"].as_str().unwrap()).await["state"],
            "done",
            "{}",
            res.key
        );
    }
    assert_eq!(
        u.post("/api/records/people/export", json!({"format": "pdf"}))
            .await
            .status,
        400
    );
    assert_eq!(
        u.post(
            "/api/records/people/export",
            json!({"format": "csv", "columns": ["nope"]})
        )
        .await
        .status,
        400
    );
    assert_eq!(u.post("/api/records/people/export", json!({"format": "csv", "query": {"filters": [{"col": "nope", "op": "eq", "value": "x"}]}})).await.status, 400);
    assert_eq!(
        u.post(
            "/api/records/people/export",
            json!({"format": "csv", "ids": ["not-an-id"]})
        )
        .await
        .status,
        400
    );
    // the file of an unfinished or foreign job is not served
    assert_eq!(
        u.get("/api/jobs/00000000-0000-0000-0000-000000000000/file")
            .await
            .status,
        404
    );
    // a role without the export right cannot export or download
    let owner = h.signup("exp3").await;
    owner
        .post(
            "/api/roles",
            json!({"name": "NoExport", "perms": {"people": ["view"]}}),
        )
        .await;
    let w = owner.add_user(&h, "NoExport", "ne").await;
    assert_eq!(
        w.post("/api/records/people/export", json!({"format": "csv"}))
            .await
            .status,
        403
    );
}

#[tokio::test]
async fn import_formats_text_shows_a_preview_and_keeps_the_users_corrections() {
    let h = Harness::new().await;
    let u = h.signup("imp6").await;
    let csv = "Name,Company,Job Title,Industry,Location,Email,Website\n\
        \"  AbBy RoZEnberg \",MICROSOFT CORPORATION,CHIEF EXECUTIVE OFFICER,IT; healthcare | FINANCE,\"NEW YORK, USA\",John@Example.COM,WWW.Example.COM/Some/Path\n\
        dAVID miller,google llc,,,,DAVID@GOOGLE.COM,\n";
    let up = u
        .upload(
            "/api/records/people/import/upload",
            "m.csv",
            csv.as_bytes().to_vec(),
        )
        .await;
    assert_eq!(up.status, 200, "{:?}", up.body);
    let job = up.body["job_id"].as_str().unwrap().to_string();
    let mapping = up.body["suggested"].clone();

    // the preview shows the file value and the formatted value, and saves nothing
    let pv = u
        .post(
            &format!("/api/imports/{job}/preview"),
            json!({ "mapping": mapping }),
        )
        .await;
    assert_eq!(pv.status, 200, "{:?}", pv.body);
    let cells = pv.body["rows"][0]["cells"].as_array().unwrap();
    let get = |k: &str| cells.iter().find(|c| c["key"] == k).unwrap().clone();
    assert_eq!(get("name")["formatted"], "Abby Rozenberg");
    assert_eq!(get("name")["original"], "AbBy RoZEnberg");
    assert_eq!(get("industry")["formatted"], "IT; Healthcare; Finance");
    assert_eq!(get("email")["formatted"], "john@example.com");
    assert_eq!(get("website")["formatted"], "www.example.com/Some/Path");
    assert_eq!(get("location")["formatted"], "New York, USA");
    assert_eq!(u.get("/api/records/people").await.body["total"], 0);

    // a value the user corrected in the preview wins over the automatic formatting
    let opts = json!({"mapping": mapping, "on_duplicate": "skip",
        "overrides": [{"row": 3, "key": "company", "value": "Google LLC (edited)"}]});
    let r = u.post(&format!("/api/imports/{job}/run"), opts).await;
    assert_eq!(r.status, 202, "{:?}", r.body);
    assert_eq!(wait(&u, &job).await["state"], "done");
    let list = u.get("/api/records/people").await.body;
    let rows = list["rows"].as_array().unwrap();
    let find = |n: &str| {
        rows.iter()
            .find(|r| r["data"]["name"] == n)
            .unwrap()
            .clone()
    };
    let abby = find("Abby Rozenberg");
    assert_eq!(abby["data"]["company"], "Microsoft Corporation");
    assert_eq!(abby["data"]["job_title"], "Chief Executive Officer");
    assert_eq!(abby["data"]["email"], "john@example.com");
    let david = find("David Miller");
    assert_eq!(david["data"]["company"], "Google LLC (edited)");
    assert_eq!(david["data"]["email"], "david@google.com");
}

#[tokio::test]
async fn xlsx_import_is_formatted_like_csv() {
    let h = Harness::new().await;
    let u = h.signup("imp7").await;
    let mut wb = rust_xlsxwriter::Workbook::new();
    let ws = wb.add_worksheet();
    for (c, t) in ["Company", "Industry", "Website", "Email"]
        .iter()
        .enumerate()
    {
        ws.write_string(0, c as u16, *t).unwrap();
    }
    for (c, t) in [
        "MICROSOFT CORPORATION",
        "INFORMATION TECHNOLOGY; finance",
        "WWW.Example.COM",
        "Sales@Example.COM",
    ]
    .iter()
    .enumerate()
    {
        ws.write_string(1, c as u16, *t).unwrap();
    }
    let bytes = wb.save_to_buffer().unwrap();
    let (job, _) = do_import(&u, "companies", "c.xlsx", bytes, "skip").await;
    assert_eq!(job["summary"]["created"], 1, "{job}");
    let list = u.get("/api/records/companies").await.body;
    let d = &list["rows"][0]["data"];
    assert_eq!(d["company"], "Microsoft Corporation");
    assert_eq!(d["industry"], "Information Technology; Finance");
    assert_eq!(d["website"], "www.example.com");
    assert_eq!(d["email"], "sales@example.com");
}

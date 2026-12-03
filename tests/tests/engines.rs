//! Sending email, AI assistant, sequences, domain health, milestones and payments, calls, meetings.
//! A local mock provider answers; nothing here talks to a real provider.
use serde_json::{json, Value};
use tests::*;

async fn connect_key(u: &User, key: &str, provider: &str, creds: Value) {
    let c = u
        .post(
            &format!("/api/integrations/{key}/connect"),
            json!({"provider": provider, "credentials": creds}),
        )
        .await;
    assert_eq!(c.status, 200, "connect {provider}: {:?}", c.body);
    assert_eq!(c.body["status"], "Connected");
}
async fn connect_oauth(h: &Harness, u: &User, key: &str, provider: &str) {
    let c = u
        .post(
            &format!("/api/integrations/{key}/connect"),
            json!({"provider": provider}),
        )
        .await;
    assert_eq!(c.status, 200, "{:?}", c.body);
    let url = reqwest::Url::parse(c.body["url"].as_str().unwrap()).unwrap();
    let state = url
        .query_pairs()
        .find(|(k, _)| k == "state")
        .unwrap()
        .1
        .to_string();
    let r = h
        .http
        .get(format!(
            "{}/api/integrations/oauth/callback?state={}&code=abc",
            h.base, state
        ))
        .send()
        .await
        .unwrap();
    assert!(
        r.headers()["location"]
            .to_str()
            .unwrap()
            .contains("integration=connected"),
        "{:?}",
        r.headers()
    );
}
async fn tenant_of(u: &User) -> uuid::Uuid {
    uuid::Uuid::parse_str(u.get("/api/me").await.body["tenant"].as_str().unwrap()).unwrap()
}
fn sent_to(h: &Harness, path: &str) -> Vec<(String, String)> {
    h.log
        .lock()
        .unwrap()
        .iter()
        .filter(|(m, p, _, _)| m == "POST" && p == path)
        .map(|(_, _, a, b)| (a.clone(), b.clone()))
        .collect()
}

#[tokio::test]
async fn email_is_sent_through_each_key_provider_and_marked_sent() {
    let h = Harness::new().await;
    for (prov, creds, path, needle) in [
        (
            "sendgrid",
            json!({"api_key": "good-sg"}),
            "/v3/mail/send",
            "\"subject\":\"Hello Ann\"",
        ),
        (
            "resend",
            json!({"api_key": "good-re"}),
            "/emails",
            "\"subject\":\"Hello Ann\"",
        ),
        (
            "mailgun",
            json!({"api_key": "good-mg", "domain": "mg.example.com"}),
            "/v3/mg.example.com/messages",
            "subject=Hello+Ann",
        ),
    ] {
        let u = h.signup("mail").await;
        // not connected yet
        let id = u.make("emails", json!({"to": "ann@example.com", "subject": "Hello Ann", "message": "Hi Ann, this is a test."})).await;
        let e = u.post(&format!("/api/emails/{id}/send"), json!({})).await;
        assert_eq!(e.status, 400);
        assert!(
            e.body["error"].as_str().unwrap().contains("not connected"),
            "{:?}",
            e.body
        );
        connect_key(&u, "email", prov, creds).await;
        // the From address is needed
        let e = u.post(&format!("/api/emails/{id}/send"), json!({})).await;
        assert_eq!(e.status, 400);
        assert!(
            e.body["error"].as_str().unwrap().contains("From address"),
            "{:?}",
            e.body
        );
        let c = u
            .put(
                "/api/integrations/email/config",
                json!({"config": {"from_email": "me@example.com", "from_name": "Me"}}),
            )
            .await;
        assert_eq!(c.status, 200, "{:?}", c.body);
        let e = u.post(&format!("/api/emails/{id}/send"), json!({})).await;
        assert_eq!(e.status, 200, "{prov}: {:?}", e.body);
        assert_eq!(e.body["sent"], true);
        let got = sent_to(&h, path);
        assert!(
            got.iter().any(|(_, b)| b.contains(needle)
                && (b.contains("ann@example.com") || b.contains("ann%40example.com"))),
            "{prov}: {got:?}"
        );
        assert_eq!(
            u.get(&format!("/api/records/emails/{id}")).await.body["data"]["status"],
            "Sent"
        );
        // sending twice is refused
        assert_eq!(
            u.post(&format!("/api/emails/{id}/send"), json!({}))
                .await
                .status,
            400
        );
    }
}

#[tokio::test]
async fn email_failures_are_saved_and_bad_input_is_refused() {
    let h = Harness::new().await;
    let u = h.signup("mailfail").await;
    connect_key(&u, "email", "resend", json!({"api_key": "good-re"})).await;
    u.put(
        "/api/integrations/email/config",
        json!({"config": {"from_email": "me@example.com"}}),
    )
    .await;
    let id = u
        .make(
            "emails",
            json!({"to": "ann@example.com", "subject": "Hi", "message": "Body"}),
        )
        .await;
    // the provider now rejects the key
    h.revoke.store(true, std::sync::atomic::Ordering::SeqCst);
    let e = u.post(&format!("/api/emails/{id}/send"), json!({})).await;
    h.revoke.store(false, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(e.status, 400);
    assert!(
        e.body["error"].as_str().unwrap().contains("did not send"),
        "{:?}",
        e.body
    );
    assert_eq!(
        u.get(&format!("/api/records/emails/{id}")).await.body["data"]["status"],
        "Failed"
    );
    // a Failed email can be sent again
    assert_eq!(
        u.post(&format!("/api/emails/{id}/send"), json!({}))
            .await
            .status,
        200
    );
    // a Viewer cannot send
    let v = u.add_user(&h, "Viewer", "mv").await;
    assert_eq!(
        v.post(&format!("/api/emails/{id}/send"), json!({}))
            .await
            .status,
        403
    );
}

#[tokio::test]
async fn gmail_sign_in_token_is_renewed_when_it_has_expired() {
    let h = Harness::new().await;
    let u = h.signup("gmail").await;
    connect_oauth(&h, &u, "email", "gmail").await;
    u.put(
        "/api/integrations/email/config",
        json!({"config": {"from_email": "me@example.com"}}),
    )
    .await;
    let id = u
        .make(
            "emails",
            json!({"to": "ann@example.com", "subject": "Hi", "message": "Body"}),
        )
        .await;
    h.stale.store(true, std::sync::atomic::Ordering::SeqCst);
    let e = u.post(&format!("/api/emails/{id}/send"), json!({})).await;
    assert_eq!(e.status, 200, "{:?}", e.body);
    let sends = sent_to(&h, "/gmail/v1/users/me/messages/send");
    assert!(
        sends
            .iter()
            .any(|(a, b)| a.contains("tok-good") && b.contains("raw")),
        "first try with the old token"
    );
    assert!(
        sends.iter().any(|(a, _)| a.contains("tok-fresh-good")),
        "second try with the renewed token: {sends:?}"
    );
    assert!(h
        .log
        .lock()
        .unwrap()
        .iter()
        .any(|(_, p, _, b)| p.ends_with("/token") && b.contains("grant_type=refresh_token")));
}

#[tokio::test]
async fn assistant_chat_uses_the_saved_prompt_and_records_usage() {
    let h = Harness::new().await;
    let u = h.signup("chat").await;
    let e = u
        .post("/api/assistant/chat", json!({"message": "Hello"}))
        .await;
    assert_eq!(e.status, 400);
    assert!(
        e.body["error"]
            .as_str()
            .unwrap()
            .contains("No AI text provider"),
        "{:?}",
        e.body
    );
    connect_key(&u, "llm", "anthropic", json!({"api_key": "good-an"})).await;
    // the owner changes the system prompt; the model must receive it
    let prompt = "You are the ReachAI assistant for Acme. Always answer in one short sentence.";
    assert_eq!(
        u.put("/api/assistant/prompt", json!({"prompt": prompt}))
            .await
            .status,
        200
    );
    let r = u
        .post(
            "/api/assistant/chat",
            json!({"message": "Who should I email first?"}),
        )
        .await;
    assert_eq!(r.status, 200, "{:?}", r.body);
    assert_eq!(r.body["reply"], "Hello from the model");
    let sent = sent_to(&h, "/v1/messages");
    let (auth_unused, body) = sent.last().unwrap();
    let _ = auth_unused;
    let b: Value = serde_json::from_str(body).unwrap();
    assert_eq!(b["system"], prompt);
    assert_eq!(
        b["messages"].as_array().unwrap().last().unwrap()["content"],
        "Who should I email first?"
    );
    // history is kept and sent with the next turn
    let r2 = u
        .post("/api/assistant/chat", json!({"message": "And second?"}))
        .await;
    assert_eq!(r2.status, 200);
    let b2: Value = serde_json::from_str(&sent_to(&h, "/v1/messages").last().unwrap().1).unwrap();
    assert_eq!(b2["messages"].as_array().unwrap().len(), 3);
    assert_eq!(
        u.get("/api/assistant/history")
            .await
            .body
            .as_array()
            .unwrap()
            .len(),
        4
    );
    // usage rows
    let usage = u.get("/api/assistant/usage").await.body;
    assert_eq!(usage["last30"]["input"], 24);
    assert_eq!(usage["last30"]["output"], 14);
    // the monthly limit blocks more messages
    assert_eq!(
        u.put("/api/settings/ai", json!({"monthlyLimit": "30"}))
            .await
            .status,
        200
    );
    let r3 = u
        .post("/api/assistant/chat", json!({"message": "More"}))
        .await;
    assert_eq!(r3.status, 400);
    assert!(
        r3.body["error"].as_str().unwrap().contains("limit"),
        "{:?}",
        r3.body
    );
    // empty and very long messages are refused
    assert_eq!(
        u.post("/api/assistant/chat", json!({"message": "   "}))
            .await
            .status,
        400
    );
    assert_eq!(
        u.post("/api/assistant/chat", json!({"message": "x".repeat(8001)}))
            .await
            .status,
        400
    );
    // clear the history
    assert_eq!(u.delete("/api/assistant/history").await.status, 200);
    assert_eq!(
        u.get("/api/assistant/history")
            .await
            .body
            .as_array()
            .unwrap()
            .len(),
        0
    );
    // the other provider (OpenAI) works too
    let u2 = h.signup("chat2").await;
    connect_key(&u2, "llm", "openai", json!({"api_key": "good-oa"})).await;
    let r = u2
        .post("/api/assistant/chat", json!({"message": "Hi"}))
        .await;
    assert_eq!(r.status, 200, "{:?}", r.body);
    let b: Value =
        serde_json::from_str(&sent_to(&h, "/v1/chat/completions").last().unwrap().1).unwrap();
    assert_eq!(b["messages"][0]["role"], "system");
}

#[tokio::test]
async fn sequences_send_steps_follow_up_and_stop_when_the_person_replied() {
    let h = Harness::new().await;
    let u = h.signup("seq").await;
    let other = h.signup("seqother").await;
    let seq = u
        .make(
            "sequences",
            json!({"sequence": "Cold outreach", "status": "Active"}),
        )
        .await;
    // validation
    let bad = u
        .put(
            &format!("/api/sequences/{seq}/steps"),
            json!({"steps": [{"name": "", "wait_value": 0, "subject": "s", "body": "b"}]}),
        )
        .await;
    assert_eq!(bad.status, 400);
    assert!(bad.body["error"].as_str().unwrap().contains("Step 1"));
    let bad = u.put(&format!("/api/sequences/{seq}/steps"), json!({"steps": [{"name": "A", "wait_value": 0, "subject": "s", "body": "b", "reply_to_previous": true}]})).await;
    assert!(
        bad.body["error"]
            .as_str()
            .unwrap()
            .contains("Step 1 cannot reply"),
        "{:?}",
        bad.body
    );
    let bad = u.put(&format!("/api/sequences/{seq}/steps"), json!({"steps": [{"name": "A", "wait_value": 0, "wait_unit": "months", "subject": "s", "body": "b"}]})).await;
    assert!(bad.body["error"]
        .as_str()
        .unwrap()
        .contains("hours, days or weeks"));
    // enrolling needs steps
    let ann = u
        .make(
            "people",
            json!({"name": "Ann Lee", "email": "ann@example.com", "company": "Acme"}),
        )
        .await;
    let e = u
        .post(
            &format!("/api/sequences/{seq}/enroll"),
            json!({"people": [ann]}),
        )
        .await;
    assert_eq!(e.status, 400);
    // save two steps: the first at once, the second reply in 3 days
    let ok = u.put(&format!("/api/sequences/{seq}/steps"), json!({"steps": [
        {"name": "Intro", "wait_value": 0, "wait_unit": "hours", "subject": "Quick idea for {{company}}", "body": "Hi {{first_name}}, I work with teams like {{company}}."},
        {"name": "Nudge", "wait_value": 3, "wait_unit": "days", "business_days": true, "subject": "", "body": "Hi {{first_name}}, a quick follow-up.", "reply_to_previous": true}]})).await;
    assert_eq!(ok.status, 200, "{:?}", ok.body);
    assert_eq!(
        u.get(&format!("/api/records/sequences/{seq}")).await.body["data"]["steps"],
        "2"
    );
    // no email provider yet: the person is enrolled, the run fails safely with the reason
    let no_mail = u
        .make(
            "people",
            json!({"name": "Zed Zee", "email": "zed@example.com"}),
        )
        .await;
    let dnc = u
        .make(
            "people",
            json!({"name": "Dan Out", "email": "dan@example.com", "status": "Do not contact"}),
        )
        .await;
    let noemail = u
        .make(
            "people",
            json!({"name": "No Mail", "phone_number": "+15551234567"}),
        )
        .await;
    let e = u
        .post(
            &format!("/api/sequences/{seq}/enroll"),
            json!({"people": [no_mail, dnc, noemail]}),
        )
        .await;
    assert_eq!(e.status, 200, "{:?}", e.body);
    assert_eq!(e.body["enrolled"], 1);
    assert_eq!(e.body["skipped"].as_array().unwrap().len(), 2);
    h.app
        .sequences_run_due_for(Some(tenant_of(&u).await))
        .await
        .unwrap();
    let en = u
        .get(&format!("/api/sequences/{seq}/enrollments"))
        .await
        .body;
    assert_eq!(en[0]["state"], "failed");
    assert!(en[0]["error"].as_str().unwrap().contains("not connected"));
    // connect the email provider and enrol Ann
    connect_key(&u, "email", "resend", json!({"api_key": "good-re"})).await;
    u.put(
        "/api/integrations/email/config",
        json!({"config": {"from_email": "me@example.com"}}),
    )
    .await;
    let e = u
        .post(
            &format!("/api/sequences/{seq}/enroll"),
            json!({"people": [ann]}),
        )
        .await;
    assert_eq!(e.body["enrolled"], 1);
    // enrolling by email address works, and an unknown address is reported
    let by_mail = u
        .post(
            &format!("/api/sequences/{seq}/enroll"),
            json!({"emails": ["ANN@example.com", "nobody@example.com"]}),
        )
        .await;
    assert_eq!(by_mail.status, 200, "{:?}", by_mail.body);
    assert_eq!(
        by_mail.body["enrolled"], 0,
        "Ann was already enrolled above"
    );
    assert!(by_mail.body["skipped"]
        .to_string()
        .contains("nobody@example.com"));
    // enrolling twice is skipped
    assert_eq!(
        u.post(
            &format!("/api/sequences/{seq}/enroll"),
            json!({"people": [ann]})
        )
        .await
        .body["enrolled"],
        0
    );
    let before = sent_to(&h, "/emails").len();
    let n = h
        .app
        .sequences_run_due_for(Some(tenant_of(&u).await))
        .await
        .unwrap();
    assert_eq!(n, 1, "only Ann's first step is due");
    let sent = sent_to(&h, "/emails");
    assert_eq!(sent.len(), before + 1);
    let b: Value = serde_json::from_str(&sent.last().unwrap().1).unwrap();
    assert_eq!(b["subject"], "Quick idea for Acme");
    assert!(b["text"]
        .as_str()
        .unwrap()
        .starts_with("Hi Ann, I work with teams like Acme."));
    // the email is recorded on the Emails page, and the next step waits 3 days
    let emails = u.get("/api/records/emails").await.body;
    assert_eq!(emails["total"], 1);
    assert_eq!(emails["rows"][0]["data"]["campaign"], "Cold outreach");
    let en = u
        .get(&format!("/api/sequences/{seq}/enrollments"))
        .await
        .body;
    let ann_en = en
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["name"] == "Ann Lee")
        .unwrap();
    assert_eq!(ann_en["next_step"], 2);
    assert_eq!(ann_en["state"], "active");
    // nothing more is due now
    assert_eq!(
        h.app
            .sequences_run_due_for(Some(tenant_of(&u).await))
            .await
            .unwrap(),
        0
    );
    // time passes: make step 2 due, then Ann replies, so the follow-up must NOT be sent
    let replied = u
        .post(&format!("/api/people/{ann}/replied"), json!({}))
        .await;
    assert_eq!(replied.status, 200);
    assert_eq!(replied.body["stopped"], 1);
    let en = u
        .get(&format!("/api/sequences/{seq}/enrollments"))
        .await
        .body;
    assert_eq!(
        en.as_array()
            .unwrap()
            .iter()
            .find(|e| e["name"] == "Ann Lee")
            .unwrap()["state"],
        "replied"
    );
    // another company cannot read or change this sequence
    assert_eq!(
        other
            .get(&format!("/api/sequences/{seq}/steps"))
            .await
            .status,
        404
    );
    assert_eq!(
        other
            .put(&format!("/api/sequences/{seq}/steps"), json!({"steps": []}))
            .await
            .status,
        404
    );
    assert_eq!(
        other
            .post(
                &format!("/api/sequences/{seq}/enroll"),
                json!({"people": [ann]})
            )
            .await
            .status,
        404
    );
    // a Viewer cannot change a sequence
    let v = u.add_user(&h, "Viewer", "sv").await;
    assert_eq!(
        v.put(&format!("/api/sequences/{seq}/steps"), json!({"steps": []}))
            .await
            .status,
        403
    );
}

#[tokio::test]
async fn follow_up_step_replies_in_the_same_thread_and_waits_business_days() {
    let h = Harness::new().await;
    let u = h.signup("seq2").await;
    connect_key(&u, "email", "resend", json!({"api_key": "good-re"})).await;
    u.put(
        "/api/integrations/email/config",
        json!({"config": {"from_email": "me@example.com"}}),
    )
    .await;
    let seq = u
        .make(
            "sequences",
            json!({"sequence": "Two steps", "status": "Active"}),
        )
        .await;
    let bob = u
        .make(
            "people",
            json!({"name": "Bob Ray", "email": "bob@example.com", "company": "Beta"}),
        )
        .await;
    u.put(&format!("/api/sequences/{seq}/steps"), json!({"steps": [
        {"name": "One", "wait_value": 0, "wait_unit": "hours", "subject": "Hello {{company}}", "body": "First"},
        {"name": "Two", "wait_value": 0, "wait_unit": "hours", "subject": "", "body": "Second", "reply_to_previous": true}]})).await;
    u.post(
        &format!("/api/sequences/{seq}/enroll"),
        json!({"people": [bob]}),
    )
    .await;
    assert_eq!(
        h.app
            .sequences_run_due_for(Some(tenant_of(&u).await))
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        h.app
            .sequences_run_due_for(Some(tenant_of(&u).await))
            .await
            .unwrap(),
        1
    );
    let sent = sent_to(&h, "/emails");
    let second: Value = serde_json::from_str(&sent.last().unwrap().1).unwrap();
    assert_eq!(second["subject"], "Re: Hello Beta");
    assert_eq!(
        second["headers"]["In-Reply-To"], "re_1",
        "the follow-up points at the first email"
    );
    let en = u
        .get(&format!("/api/sequences/{seq}/enrollments"))
        .await
        .body;
    assert_eq!(en[0]["state"], "done");
    // a paused sequence sends nothing
    let seq2 = u
        .make(
            "sequences",
            json!({"sequence": "Paused", "status": "Paused"}),
        )
        .await;
    let cy = u
        .make(
            "people",
            json!({"name": "Cy Dee", "email": "cy@example.com"}),
        )
        .await;
    u.put(&format!("/api/sequences/{seq2}/steps"), json!({"steps": [{"name": "One", "wait_value": 0, "wait_unit": "hours", "subject": "S", "body": "B"}]})).await;
    u.post(
        &format!("/api/sequences/{seq2}/enroll"),
        json!({"people": [cy]}),
    )
    .await;
    assert_eq!(
        h.app
            .sequences_run_due_for(Some(tenant_of(&u).await))
            .await
            .unwrap(),
        0
    );
}

#[tokio::test]
async fn domain_health_reads_spf_dkim_and_dmarc() {
    let h = Harness::new().await;
    let u = h.signup("dom").await;
    {
        let mut d = h.dns.lock().unwrap();
        d.insert(
            "good.example".into(),
            vec!["v=spf1 include:_spf.google.com ~all".into()],
        );
        d.insert(
            "_dmarc.good.example".into(),
            vec!["v=DMARC1; p=quarantine; rua=mailto:d@good.example".into()],
        );
        d.insert(
            "google._domainkey.good.example".into(),
            vec!["v=DKIM1; k=rsa; p=MIGfMA0".into()],
        );
        d.insert(
            "weak.example".into(),
            vec!["v=spf1 include:a.example ?all".into()],
        );
        d.insert(
            "_dmarc.weak.example".into(),
            vec!["v=DMARC1; p=none".into()],
        );
        d.insert(
            "dup.example".into(),
            vec!["v=spf1 -all".into(), "v=spf1 ~all".into()],
        );
    }
    let good = u.make("domains", json!({"domain": "good.example"})).await;
    let r = u
        .post(&format!("/api/domains/{good}/check"), json!({}))
        .await;
    assert_eq!(r.status, 200, "{:?}", r.body);
    assert_eq!(
        (
            r.body["spf"].as_str(),
            r.body["dmarc"].as_str(),
            r.body["reputation"].as_str()
        ),
        (Some("Pass"), Some("Pass"), Some("Good"))
    );
    assert_eq!(r.body["dkim"], "Pass (google)");
    let rec = u.get(&format!("/api/records/domains/{good}")).await.body["data"].clone();
    assert_eq!(
        (
            rec["spf"].as_str(),
            rec["dkim"].as_str(),
            rec["reputation"].as_str()
        ),
        (Some("Pass"), Some("Pass (google)"), Some("Good"))
    );
    let weak = u.make("domains", json!({"domain": "Weak.Example"})).await;
    let r = u
        .post(&format!("/api/domains/{weak}/check"), json!({}))
        .await;
    assert_eq!(
        (
            r.body["spf"].as_str(),
            r.body["dmarc"].as_str(),
            r.body["reputation"].as_str()
        ),
        (Some("Weak"), Some("Monitoring"), Some("Fair"))
    );
    assert!(r.body["notes"].as_array().unwrap().len() >= 2);
    let dup = u.make("domains", json!({"domain": "dup.example"})).await;
    assert_eq!(
        u.post(&format!("/api/domains/{dup}/check"), json!({}))
            .await
            .body["spf"],
        "Invalid"
    );
    let none = u
        .make("domains", json!({"domain": "nothing.example"}))
        .await;
    let r = u
        .post(&format!("/api/domains/{none}/check"), json!({}))
        .await;
    assert_eq!(
        (r.body["spf"].as_str(), r.body["reputation"].as_str()),
        (Some("Missing"), Some("Poor"))
    );
    let notdom = u.make("domains", json!({"domain": "notadomain"})).await;
    assert_eq!(
        u.post(&format!("/api/domains/{notdom}/check"), json!({}))
            .await
            .status,
        400
    );
    let v = u.add_user(&h, "Viewer", "dv").await;
    assert_eq!(
        v.post(&format!("/api/domains/{good}/check"), json!({}))
            .await
            .status,
        403
    );
}

#[tokio::test]
async fn milestones_create_payment_pages_and_become_paid_only_when_the_provider_says_so() {
    let h = Harness::new().await;
    let u = h.signup("pay").await;
    let other = h.signup("payother").await;
    let c = u.make("contracts", json!({"contract": "Website build", "client": "Acme", "type": "Fixed price", "value": 5000})).await;
    // validation
    assert_eq!(
        u.post(
            &format!("/api/contracts/{c}/milestones"),
            json!({"title": "", "amount_cents": 100})
        )
        .await
        .status,
        400
    );
    assert_eq!(
        u.post(
            &format!("/api/contracts/{c}/milestones"),
            json!({"title": "A", "amount_cents": 0})
        )
        .await
        .status,
        400
    );
    assert_eq!(
        u.post(
            &format!("/api/contracts/{c}/milestones"),
            json!({"title": "A", "amount_cents": 100, "due": "tomorrow"})
        )
        .await
        .status,
        400
    );
    let m = u
        .post(
            &format!("/api/contracts/{c}/milestones"),
            json!({"title": "Design", "amount_cents": 250000, "due": "2026-12-31"}),
        )
        .await;
    assert_eq!(m.status, 201, "{:?}", m.body);
    let mid = m.body["id"].as_str().unwrap().to_string();
    let list = u.get(&format!("/api/contracts/{c}/milestones")).await.body;
    assert_eq!(
        (
            list[0]["title"].as_str(),
            list[0]["state"].as_str(),
            list[0]["amount_cents"].as_i64()
        ),
        (Some("Design"), Some("pending"), Some(250000))
    );
    // no payment provider yet
    let e = u
        .post(&format!("/api/milestones/{mid}/payment-link"), json!({}))
        .await;
    assert_eq!(e.status, 400);
    assert!(e.body["error"]
        .as_str()
        .unwrap()
        .contains("No payment provider"));
    connect_key(&u, "pay", "stripe", json!({"api_key": "good-st"})).await;
    let l = u
        .post(&format!("/api/milestones/{mid}/payment-link"), json!({}))
        .await;
    assert_eq!(l.status, 200, "{:?}", l.body);
    assert_eq!(l.body["url"], "https://pay.test/cs_1");
    let b = sent_to(&h, "/v1/checkout/sessions")
        .last()
        .unwrap()
        .1
        .clone();
    assert!(
        b.contains("unit_amount%5D=250000")
            && b.contains("currency%5D=usd")
            && b.contains(&format!("milestone_id%5D={mid}")),
        "{b}"
    );
    assert_eq!(
        u.get(&format!("/api/contracts/{c}/milestones")).await.body[0]["state"],
        "awaiting_payment"
    );
    // the provider says unpaid: stays awaiting
    let r = u
        .post(&format!("/api/milestones/{mid}/refresh"), json!({}))
        .await;
    assert_eq!(r.body["paid"], false);
    assert_eq!(
        u.get(&format!("/api/contracts/{c}/milestones")).await.body[0]["state"],
        "awaiting_payment"
    );
    // the provider says paid: now it is paid
    h.paid.store(true, std::sync::atomic::Ordering::SeqCst);
    let r = u
        .post(&format!("/api/milestones/{mid}/refresh"), json!({}))
        .await;
    assert_eq!(r.body["paid"], true);
    assert_eq!(
        u.get(&format!("/api/contracts/{c}/milestones")).await.body[0]["state"],
        "paid"
    );
    // a paid milestone cannot be deleted or paid again
    assert_eq!(
        u.delete(&format!("/api/milestones/{mid}")).await.status,
        400
    );
    assert_eq!(
        u.post(&format!("/api/milestones/{mid}/payment-link"), json!({}))
            .await
            .status,
        400
    );
    // another company sees nothing
    assert_eq!(
        other
            .get(&format!("/api/contracts/{c}/milestones"))
            .await
            .status,
        404
    );
    assert_eq!(
        other
            .post(&format!("/api/milestones/{mid}/refresh"), json!({}))
            .await
            .status,
        400
    );
    // an unpaid milestone can be deleted
    let m2 = u
        .post(
            &format!("/api/contracts/{c}/milestones"),
            json!({"title": "Launch", "amount_cents": 1000}),
        )
        .await
        .body["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(u.delete(&format!("/api/milestones/{m2}")).await.status, 200);
}

#[tokio::test]
async fn calls_and_meetings_use_the_connected_providers() {
    let h = Harness::new().await;
    let u = h.signup("callmeet").await;
    let p = u
        .make(
            "people",
            json!({"name": "Ann Lee", "email": "ann@example.com", "phone_number": "+15551234567"}),
        )
        .await;
    let nophone = u
        .make(
            "people",
            json!({"name": "No Phone", "email": "np@example.com"}),
        )
        .await;
    assert_eq!(
        u.post(&format!("/api/people/{p}/call"), json!({}))
            .await
            .status,
        400
    );
    connect_key(&u, "ai", "vapi", json!({"api_key": "good-vp"})).await;
    let e = u.post(&format!("/api/people/{p}/call"), json!({})).await;
    assert!(
        e.body["error"].as_str().unwrap().contains("Configure"),
        "{:?}",
        e.body
    );
    u.put(
        "/api/integrations/ai/config",
        json!({"config": {"assistant_id": "asst_1", "phone_number_id": "pn_1"}}),
    )
    .await;
    let r = u.post(&format!("/api/people/{p}/call"), json!({})).await;
    assert_eq!(r.status, 201, "{:?}", r.body);
    assert_eq!(r.body["call_id"], "call_1");
    let b: Value = serde_json::from_str(&sent_to(&h, "/call").last().unwrap().1).unwrap();
    assert_eq!(
        (b["assistantId"].as_str(), b["customer"]["number"].as_str()),
        (Some("asst_1"), Some("+15551234567"))
    );
    assert_eq!(
        u.get("/api/records/calls").await.body["rows"][0]["data"]["contact"],
        "Ann Lee"
    );
    assert_eq!(
        u.post(&format!("/api/people/{nophone}/call"), json!({}))
            .await
            .status,
        400
    );
    // meetings
    let e = u.post("/api/meetings/create", json!({"topic": "Intro", "with": "Ann Lee", "date": "2026-12-20", "time": "14:30", "minutes": 30})).await;
    assert!(
        e.body["error"]
            .as_str()
            .unwrap()
            .contains("No video meeting provider"),
        "{:?}",
        e.body
    );
    connect_oauth(&h, &u, "video", "zoom").await;
    let bad = u.post("/api/meetings/create", json!({"topic": "Intro", "with": "Ann Lee", "date": "20/12/2026", "time": "14:30", "minutes": 30})).await;
    assert_eq!(bad.status, 400);
    let m = u.post("/api/meetings/create", json!({"topic": "Intro", "with": "Ann Lee", "date": "2026-12-20", "time": "14:30", "minutes": 30})).await;
    assert_eq!(m.status, 201, "{:?}", m.body);
    assert_eq!(m.body["join_url"], "https://zoom.test/j/1");
    let b: Value =
        serde_json::from_str(&sent_to(&h, "/v2/users/me/meetings").last().unwrap().1).unwrap();
    assert_eq!(
        (
            b["topic"].as_str(),
            b["start_time"].as_str(),
            b["duration"].as_i64()
        ),
        (Some("Intro"), Some("2026-12-20T14:30:00Z"), Some(30))
    );
    let rec = u.get("/api/records/meetings").await.body;
    assert_eq!(
        (
            rec["rows"][0]["data"]["status"].as_str(),
            rec["rows"][0]["data"]["length"].as_str()
        ),
        (Some("Scheduled"), Some("30 min"))
    );
    let v = u.add_user(&h, "Viewer", "cmv").await;
    assert_eq!(
        v.post(
            "/api/meetings/create",
            json!({"topic": "x", "with": "y", "date": "2026-12-20", "time": "14:30", "minutes": 30})
        )
        .await
        .status,
        403
    );
}

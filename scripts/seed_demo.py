#!/usr/bin/env python3
"""Seed fake demo data through the normal API. Safe to run twice (skips records that exist).
Usage: python scripts/seed_demo.py [base_url]     (default http://127.0.0.1:8080)
Demo data only: fake names, example.com emails, fake phone numbers."""
import json, sys, urllib.request, urllib.error
import os, re
def demo_login():
    """Demo login comes from docs/design-map.md (line starting 'demo user (local only):') or DEMO_EMAIL / DEMO_PASSWORD."""
    if os.environ.get("DEMO_PASSWORD"):
        return os.environ.get("DEMO_EMAIL", "demo@example.com"), os.environ["DEMO_PASSWORD"]
    md = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "design-map.md")
    m = re.search(r"demo user \(local only\): `([^`]+)` / `([^`]+)`", open(md, encoding="utf-8").read())
    if not m:
        raise SystemExit("demo login not found in docs/design-map.md")
    return m.group(1), m.group(2)
from datetime import date, timedelta

BASE = (sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:8080").rstrip("/")
EMAIL, PASSWORD = demo_login()
TODAY = date.today()


def d(n):
    return (TODAY + timedelta(days=n)).isoformat()


def call(method, path, body=None, token=None):
    req = urllib.request.Request(
        BASE + path, method=method,
        data=None if body is None else json.dumps(body).encode(),
        headers={"content-type": "application/json", "x-client": "cli",
                 **({"authorization": "Bearer " + token} if token else {})})
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            raw = r.read()
            return r.status, (json.loads(raw) if raw else {})
    except urllib.error.HTTPError as e:
        raw = e.read()
        try:
            return e.code, json.loads(raw)
        except Exception:
            return e.code, {"error": raw.decode(errors="replace")}


st, me = call("POST", "/api/auth/signup", {"company": "Demo Co", "name": "Demo Admin", "email": EMAIL, "password": PASSWORD})
if st != 200:
    st, me = call("POST", "/api/auth/login", {"email": EMAIL, "password": PASSWORD})
if st != 200:
    sys.exit(f"cannot sign in: {st} {me}")
T = me["token"]


def rows_of(resp):
    if isinstance(resp, list):
        return resp
    for k in ("rows", "items", "data", "records"):
        if isinstance(resp.get(k), list):
            return resp[k]
    return []


def existing(res, key):
    st, r = call("POST", f"/api/records/{res}/query", {"page_size": 500, "limit": 500}, T)
    out = {}
    for row in rows_of(r):
        data = row.get("data", row)
        out[str(data.get(key, "")).lower()] = row.get("id")
    return out


def seed(res, key, items):
    # lists are shown newest first, so these are created in reverse to show in the order written here
    if res in ("contracts", "campaigns", "schedule", "reports"):
        items = list(reversed(items))
    have = existing(res, key)
    ids = {}
    for it in items:
        k = str(it[key]).lower()
        if k in have:
            ids[it[key]] = have[k]
            continue
        st, r = call("POST", f"/api/records/{res}", it, T)
        if st not in (200, 201):
            print("FAIL", res, it[key], st, r)
        else:
            ids[it[key]] = r.get("id") or r.get("record", {}).get("id")
    print(res, len(items), "ok")
    return ids


PEOPLE = [
    ("Ava Thompson", "Northwind Labs", "VP Sales", "Software", "Active"),
    ("Liam Carter", "Bluefin Logistics", "Head of Ops", "Logistics", "Replied"),
    ("Sofia Rossi", "Greenleaf Foods", "Marketing Director", "Food", "Meeting booked"),
    ("Noah Kim", "Summit Health", "CTO", "Healthcare", "Active"),
    ("Mia Johansson", "Northwind Labs", "Product Manager", "Software", "Active"),
    ("Ethan Walker", "Pixel Forge", "Founder", "Media", "Not interested"),
    ("Isla Brown", "Bluefin Logistics", "Procurement Lead", "Logistics", "Active"),
    ("Lucas Meyer", "Summit Health", "Operations Manager", "Healthcare", "Replied"),
]
COMPANIES = [
    ("Northwind Labs", "Software", "51-200", "Austin, US"), ("Bluefin Logistics", "Logistics", "201-500", "Rotterdam, NL"),
    ("Greenleaf Foods", "Food", "11-50", "Portland, US"), ("Summit Health", "Healthcare", "501-1000", "Denver, US"),
    ("Pixel Forge", "Media", "1-10", "London, UK"),
]
slug = lambda s: s.lower().replace(" ", "")

seed("people", "name", [
    {"name": n, "company": c, "job_title": j, "industry": i, "status": s, "email": f"{n.split()[0].lower()}@{slug(c)}.example.com",
     "phone_number": f"+1 555 010{k}", "location": "Remote", "website": f"https://{slug(c)}.example.com"}
    for k, (n, c, j, i, s) in enumerate(PEOPLE)])
seed("companies", "company", [
    {"company": c, "industry": i, "company_size": z, "location": l, "status": "Active", "email": f"hello@{slug(c)}.example.com",
     "phone_number": f"+1 555 020{k}", "website": f"https://{slug(c)}.example.com"} for k, (c, i, z, l) in enumerate(COMPANIES)])

seed("tasks", "task", [
    {"task": t, "type": ty, "contact": c, "owner": "Demo Admin", "priority": p, "due": d(n), "status": s, "company": co, "created_by": "Demo Admin"}
    for t, ty, c, p, n, s, co in [
        ("Send proposal to Northwind", "Email", "Ava Thompson", "High", 1, "Open", "Northwind Labs"),
        ("Call Bluefin about pricing", "Call", "Liam Carter", "Medium", 2, "In progress", "Bluefin Logistics"),
        ("Prepare demo for Summit", "Meeting", "Noah Kim", "High", -2, "Open", "Summit Health"),
        ("Update CRM notes", "Admin", "Mia Johansson", "Low", 5, "Open", "Northwind Labs"),
        ("Follow up with Greenleaf", "Email", "Sofia Rossi", "Medium", 3, "Open", "Greenleaf Foods"),
        ("Send contract draft", "Email", "Lucas Meyer", "High", -1, "In progress", "Summit Health"),
        ("Research Pixel Forge", "Research", "Ethan Walker", "Low", 7, "Done", "Pixel Forge"),
        ("Book onboarding call", "Call", "Isla Brown", "Medium", 4, "Done", "Bluefin Logistics")]])

seed("emails", "subject", [
    {"to": to, "subject": sub, "message": "Hi, this is demo content.", "campaign": "Q4 Outreach", "date": d(n), "status": s}
    for to, sub, n, s in [
        ("ava@northwindlabs.example.com", "Quick intro from ReachAI", -6, "Sent"), ("liam@bluefinlogistics.example.com", "Re: Pricing question", -4, "Replied"),
        ("sofia@greenleaffoods.example.com", "Meeting follow-up", -2, "Sent"), ("noah@summithealth.example.com", "Demo next week?", 0, "Draft"),
        ("mia@northwindlabs.example.com", "Case study you asked for", -1, "Replied"), ("isla@bluefinlogistics.example.com", "Proposal draft", 1, "Draft")]])

seed("templates", "template", [
    {"template": t, "category": c, "subject": s, "used_in": u, "updated": d(-n), "status": "Active"}
    for t, c, s, u, n in [("Cold intro", "Outreach", "Quick intro", 2, 5), ("Follow-up 1", "Follow-up", "Following up", 3, 9),
                          ("Meeting recap", "Sales", "Thanks for your time", 1, 3), ("Break-up email", "Follow-up", "Should I close your file?", 1, 12)]])

seqs = seed("sequences", "sequence", [
    {"sequence": n, "steps": s, "enrolled": e, "active": a, "replied": r, "status": st_, "reply_rate": rr}
    for n, s, e, a, r, st_, rr in [("Cold outreach Q4", 3, 24, 18, 5, "Active", "20.8%"), ("Warm leads nurture", 2, 12, 9, 3, "Active", "25.0%"),
                                    ("Event follow-up", 2, 8, 0, 1, "Paused", "12.5%")]])
sid = seqs.get("Cold outreach Q4")
if sid:
    call("PUT", f"/api/sequences/{sid}/steps", {"steps": [
        {"name": "Intro email", "wait_value": 0, "wait_unit": "days", "run_when": "always", "subject": "Quick intro", "body": "Hi {{first_name}}, ...", "reply_to_previous": False},
        {"name": "Follow-up", "wait_value": 3, "wait_unit": "days", "business_days": True, "run_when": "no_reply", "subject": "", "body": "Just checking in.", "reply_to_previous": True},
        {"name": "Last nudge", "wait_value": 5, "wait_unit": "days", "business_days": True, "run_when": "no_reply", "subject": "", "body": "Last note from me.", "reply_to_previous": True}]}, T)

seed("domains", "domain", [
    {"domain": "mail.demo-co.example.com", "spf": "Pass", "dkim": "Pass", "reputation": "Good", "status": "Active"},
    {"domain": "outreach.demo-co.example.com", "spf": "Pass", "dkim": "Missing", "reputation": "Fair", "status": "Paused"}])

seed("calls", "contact", [
    {"contact": c, "direction": di, "duration": du, "date": d(n), "outcome": o}
    for c, di, du, n, o in [("Ava Thompson", "Outbound", "04:12", -5, "Interested"), ("Liam Carter", "Inbound", "02:40", -4, "Meeting Booked"),
                            ("Sofia Rossi", "Outbound", "00:00", -3, "No Answer"), ("Noah Kim", "Outbound", "06:05", -2, "Follow-up Required"),
                            ("Ethan Walker", "Outbound", "01:10", -1, "Not Interested")]])

seed("conversations", "contact", [
    {"contact": c, "company": co, "channel": ch, "status": s}
    for c, co, ch, s in [("Ava Thompson", "Northwind Labs", "Email", "Active"), ("Liam Carter", "Bluefin Logistics", "Phone", "Active"),
                         ("Sofia Rossi", "Greenleaf Foods", "Chat", "Paused"), ("Noah Kim", "Summit Health", "Email", "Active"),
                         ("Isla Brown", "Bluefin Logistics", "Text", "Archived")]])

seed("meetings", "meeting", [
    {"meeting": m, "with": w, "date": d(n), "time": t, "length": "30 min", "status": s, "host": "Demo Admin", "calendar": "Google Calendar"}
    for m, w, n, t, s in [("Intro call", "Ava Thompson", -7, "10:00", "Held"), ("Pricing review", "Liam Carter", -2, "14:30", "Held"),
                          ("Product demo", "Noah Kim", 2, "11:00", "Scheduled"), ("Kickoff", "Sofia Rossi", 6, "09:30", "Scheduled"),
                          ("Contract walkthrough", "Lucas Meyer", 11, "16:00", "Scheduled"), ("QBR planning", "Mia Johansson", 18, "13:00", "Scheduled")]])

contracts = seed("contracts", "contract", [
    {"contract": c, "client": cl, "person": p, "type": ty, "status": st_, "value": v, "start": a, "end": b}
    for c, cl, p, ty, st_, v, a, b in [("Northwind rollout", "Northwind Traders", "Olivia Martin", "Fixed price", "Active", 18000, "2026-11-20", "2027-02-28"),
                                      ("Fernhill pilot", "Fernhill", "Isabella Nguyen", "Fixed price", "Offer sent", 4500, "2026-12-15", "2027-03-15"),
                                      ("Brightlane support hours", "Brightlane", "Jackson Lee", "Hourly", "Active", 990, "2026-11-16", "2027-01-31"),
                                      ("Brightlane team plan", "Brightlane", "Emma Clarke", "Fixed price", "Closed", 9800, "2026-09-01", "2026-11-28")]])
cid = contracts.get("Northwind rollout")
if cid:
    st, ms = call("GET", f"/api/contracts/{cid}/milestones", None, T)
    if not (rows_of(ms) if not isinstance(ms, list) else ms):
        for title, cents, due in [("Setup and training", 600000, "2026-12-05"), ("Pilot campaign", 700000, "2026-12-20"), ("Full rollout", 500000, "2027-02-15")]:
            call("POST", f"/api/contracts/{cid}/milestones", {"title": title, "amount_cents": cents, "due": due}, T)

seed("followups", "contact", [
    {"contact": c, "company": co, "sequence": sq, "current_step": cs, "status": s, "next_action": d(n), "engagement": en, "replied": r, "last_activity": d(-l)}
    for c, co, sq, cs, s, n, en, r, l in [("Ava Thompson", "Northwind Labs", "Cold outreach Q4", "Step 2", "Active", 1, "High", "No", 2),
        ("Liam Carter", "Bluefin Logistics", "Warm leads nurture", "Step 1", "Completed", 3, "High", "Yes", 4),
        ("Sofia Rossi", "Greenleaf Foods", "Cold outreach Q4", "Step 3", "Active", 2, "Medium", "No", 1),
        ("Noah Kim", "Summit Health", "Event follow-up", "Step 1", "Paused", 5, "Low", "No", 6),
        ("Mia Johansson", "Northwind Labs", "Warm leads nurture", "Step 2", "Active", 4, "Medium", "No", 3),
        ("Isla Brown", "Bluefin Logistics", "Cold outreach Q4", "Step 1", "Active", 1, "Low", "No", 0)]])

seed("lists", "list", [
    {"list": n, "contacts": c, "campaign": "Q4 Outreach", "industry": i, "location": "US", "market": "SMB", "access": "Owner", "shared": sh,
     "updated": d(-u), "type": ty, "status": "Active", "description": "Demo list"}
    for n, c, i, sh, u, ty in [("Hot leads", 12, "Software", "Team", 2, "Contacts"), ("Logistics targets", 20, "Logistics", "Private", 6, "Companies"),
                               ("Event attendees", 35, "Healthcare", "Team", 10, "Contacts")]])

seed("enrichment", "record", [
    {"record": r, "company": co, "job_title": j, "missing": m, "fields_found": f, "kind": k, "status": "Active", "source": "Manual", "last_run": d(-2)}
    for r, co, j, m, f, k in [("Ethan Walker", "Pixel Forge", "Founder", "Phone, Location", 4, "People"), ("Pixel Forge", "", "", "Size, Website", 3, "Companies"),
                              ("Isla Brown", "Bluefin Logistics", "Procurement Lead", "Email", 6, "People")]])

seed("r_ai", "company", [
    {"company": c, "industry": i, "company_size": z, "location": l, "website": f"https://{slug(c)}.example.com", "email": f"info@{slug(c)}.example.com",
     "phone": "+1 555 0300", "contacts": n, "progress": p, "status": "Active"}
    for c, i, z, l, n, p in [("Orbit Analytics", "Software", "51-200", "Berlin, DE", 4, 80), ("Harbor Freight Co", "Logistics", "201-500", "Boston, US", 2, 55),
                             ("Clearwater Clinics", "Healthcare", "51-200", "Seattle, US", 6, 30)]])
seed("r_comp", "competitor", [
    {"competitor": c, "industry": "Sales software", "website": f"https://{slug(c)}.example.com", "location": "US", "company_size": z,
     "target_market": "SMB", "threat_level": t, "status": "Active"}
    for c, z, t in [("LeadRocket", "51-200", "High"), ("OutboundOne", "11-50", "Medium"), ("ProspectPal", "201-500", "Low")]])
seed("r_data", "collection", [
    {"collection": c, "source": s, "records": r, "created": d(-n), "complete": cp, "status": st_}
    for c, s, r, n, cp, st_ in [("US SaaS companies", "Public web", 240, 14, "100%", "Completed"), ("EU logistics contacts", "Directory", 85, 3, "60%", "Active")]])

seed("campaigns", "campaign", [
    {"campaign": c, "audience": a, "sent": sn, "replies": r, "status": st_, "note": nt}
    for c, a, sn, r, st_, nt in [("Q4 Outreach", "Decision Makers", 3120, 262, "Active", "Started Nov 10"), ("Retail Push", "Retail Leads", 1840, 112, "Active", "Started Nov 17"),
                                  ("Logistics Push", "Cold Leads", 960, 70, "Active", "Started Nov 20"), ("Event Follow-up", "Event Attendees", 384, 43, "Completed", "Started Nov 3"),
                                  ("Win-back", "Past Customers", 0, 0, "Draft", "Not started")]])
seed("schedule", "campaign", [
    {"campaign": c, "start_date": d_, "time": t_, "time_zone": "Device time zone", "status": st_, "note": nt}
    for c, d_, t_, st_, nt in [("Q4 Outreach", "2026-11-10", "09:00", "Active", "Daily send"), ("Retail Push", "2026-11-17", "10:00", "Active", "Daily send"),
                               ("Logistics Push", "2026-11-20", "11:00", "Active", "Daily send"), ("Win-back", "2026-12-10", "09:30", "Draft", "One time"),
                               ("Event Follow-up", "2026-11-03", "09:00", "Completed", "One time")]])
seed("reports", "report", [
    {"report": r, "type": ty, "period": pe, "created": cr, "status": st_, "note": ty}
    for r, ty, pe, cr, st_ in [("Weekly summary", "Overview", "Nov 24 - Nov 30", "2026-12-01", "Completed"), ("Campaign results", "Campaigns", "November", "2026-12-01", "Completed"),
                               ("Meetings booked", "Sales", "November", "2026-12-01", "Completed"), ("Contract pipeline", "Sales", "Q4 2026", "2026-11-28", "Completed"),
                               ("Domain health", "Outreach", "November", "2026-11-28", "Draft")]])
print("done. demo login is listed in docs/design-map.md")

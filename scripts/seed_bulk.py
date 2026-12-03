#!/usr/bin/env python3
"""Add 520 fake people through the API for speed tests (safe to run twice).
Usage: python scripts/seed_bulk.py [base_url]. Also writes scripts/_import_477.csv (477 fake rows) for the Import test."""
import json, os, re, sys, urllib.request

BASE = (sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:8080").rstrip("/")
md = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "design-map.md")
EMAIL, PASSWORD = re.search(r"demo user \(local only\): `([^`]+)` / `([^`]+)`", open(md, encoding="utf-8").read()).groups()


def call(method, path, body=None, token=None):
    r = urllib.request.Request(
        BASE + path, method=method, data=None if body is None else json.dumps(body).encode(),
        headers={"content-type": "application/json", "x-client": "cli", **({"authorization": "Bearer " + token} if token else {})})
    return json.load(urllib.request.urlopen(r, timeout=30))


t = call("POST", "/api/auth/login", {"email": EMAIL, "password": PASSWORD})["token"]
have = call("POST", "/api/records/people/query", {"page_size": 1}, t)["total"]
made = 0
for i in range(1, 521 - have + 1 if have < 520 else 1):
    call("POST", "/api/records/people", {
        "name": f"Bulk Person {i:03d}", "company": f"Company {i % 40}", "job_title": "Manager", "industry": "Software",
        "email": f"bulk{i:03d}@example.com", "phone_number": f"+1 555 02{i:04d}", "location": "Remote", "status": "Active"}, t)
    made += 1
print("people before:", have, "created:", made)

csv = os.path.join(os.path.dirname(os.path.abspath(__file__)), "_import_477.csv")
with open(csv, "w", encoding="utf-8", newline="") as f:
    f.write("Name,Company,Job Title,Phone Number,Email\n")
    for i in range(1, 478):
        f.write(f"Import Person {i:03d},Import Co {i % 30},Analyst,+1 555 09{i:04d},import{i:03d}@example.com\n")

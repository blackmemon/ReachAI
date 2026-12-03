#!/usr/bin/env python3
"""Speed test in headless Chrome (software renderer), medians of N runs (default 5).
Usage: BASE=http://127.0.0.1:8080 RUNS=5 python scripts/perf.py LABEL
Per case: "first" = median ms from the input event to the next canvas repaint; "busy" = main-thread long-task ms.
The app draws to a canvas with putImageData, so that call is timed (init script). Needs 500+ people (scripts/seed_bulk.py)."""
import os, re, sys, json, statistics, time
from playwright.sync_api import sync_playwright

BASE = os.environ.get("BASE", "http://127.0.0.1:8080")
RUNS = int(os.environ.get("RUNS", "5"))
LABEL = sys.argv[1] if len(sys.argv) > 1 else "run"
HERE = os.path.dirname(os.path.abspath(__file__))
CSV = os.path.join(HERE, "_import_477.csv")
md = os.path.join(HERE, "..", "docs", "design-map.md")
EMAIL, PW = re.search(r"demo user \(local only\): `([^`]+)` / `([^`]+)`", open(md, encoding="utf-8").read()).groups()
INIT = """
window.__p=[]; window.__e=[]; window.__lt=[];
const o=CanvasRenderingContext2D.prototype.putImageData;
CanvasRenderingContext2D.prototype.putImageData=function(){window.__p.push(performance.now());return o.apply(this,arguments)};
for (const t of ['keydown','pointerdown','wheel']) window.addEventListener(t,()=>window.__e.push(performance.now()),true);
try{new PerformanceObserver(l=>{for(const x of l.getEntries())window.__lt.push([x.startTime,x.duration])}).observe({entryTypes:['longtask']})}catch(e){}
"""
samples = {}

def measure(page, name, action, settle=700):
    page.evaluate("window.__p=[];window.__e=[];window.__lt=[]")
    action()
    page.wait_for_timeout(settle)
    d = page.evaluate("({p:window.__p,e:window.__e,lt:window.__lt})")
    lat = []
    for t in d["e"]:
        nxt = [x for x in d["p"] if x >= t]
        if nxt: lat.append(nxt[0] - t)
    s = samples.setdefault(name, {"first": [], "busy": [], "settled": []})
    if lat: s["first"].append(statistics.median(lat))
    if d["e"] and d["p"]: s["settled"].append(max(d["p"]) - d["e"][0])
    s["busy"].append(sum(x[1] for x in d["lt"]))

with sync_playwright() as p:
    b = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
    ctx = b.new_context(viewport={"width": 1440, "height": 900})
    ctx.add_init_script(INIT)
    assert ctx.request.post(BASE + "/api/auth/login", data={"email": EMAIL, "password": PW}).ok
    page = ctx.new_page()
    page.goto(BASE + "/app/")
    while page.evaluate("window.__p.length") == 0: page.wait_for_timeout(100)
    page.wait_for_timeout(2500)
    m, k = page.mouse, page.keyboard
    def to(y):
        m.click(130, 124); page.wait_for_timeout(700); m.click(130, y); page.wait_for_timeout(2300)
        m.move(1000, 140); m.wheel(0, -3000); page.wait_for_timeout(400)   # page back to the top (older builds scroll the page)
    for run in range(RUNS):
        measure(page, "open_page_people", lambda: (m.click(130, 124), page.wait_for_timeout(700), page.evaluate("window.__p=[];window.__e=[];window.__lt=[]"), m.click(130, 230)), 2000)
        page.wait_for_timeout(1500)
        def typ():
            m.click(480, 257); page.wait_for_timeout(300)
            page.evaluate("window.__p=[];window.__e=[];window.__lt=[]")
            for ch in "bulk 1": k.type(ch); page.wait_for_timeout(150)
        measure(page, "type_6_chars_in_search", typ, 600)
        k.press("Control+a"); k.press("Delete"); k.press("Enter"); page.wait_for_timeout(1500)
        to(230)
        measure(page, "open_add_person_drawer", lambda: m.click(1351, 200), 1000)
        k.press("Escape"); page.wait_for_timeout(600)
        measure(page, "open_import_dialog", lambda: m.click(1262, 200), 1200)
        k.press("Escape"); page.wait_for_timeout(600)
        to(230)
        def scroll():
            m.move(800, 500)
            for _ in range(10): m.wheel(0, 300); page.wait_for_timeout(120)
        measure(page, "scroll_table_10_steps", scroll, 800)
        print("run", run + 1, "done", flush=True)
    b.close()
out = {}
for n, s in samples.items():
    out[n] = {"first_ms_min": round(min(s["first"])) if s["first"] else None, "first_ms_max": round(max(s["first"])) if s["first"] else None,
              "first_ms_median": round(statistics.median(s["first"])) if s["first"] else None,
              "settled_ms_median": round(statistics.median(s["settled"])) if s["settled"] else None,
              "busy_ms_median": round(statistics.median(s["busy"])), "runs": len(s["busy"])}
    print(f"{n:28s} first {out[n]['first_ms_median']} (range {out[n]['first_ms_min']} to {out[n]['first_ms_max']})  settled {out[n]['settled_ms_median']}  busy {out[n]['busy_ms_median']}  (n={out[n]['runs']})")
json.dump(out, open(os.path.join(HERE, f"_perf_{LABEL}.json"), "w"), indent=1)

#!/usr/bin/env python3
"""Speed test in headless Chrome (software renderer). Measures, per action, the time from the input event to the
first and to the last canvas repaint, and the main-thread long tasks. Usage: BASE=http://127.0.0.1:8080 python scripts/perf.py LABEL
The app draws to a canvas with putImageData, so that call is timed (init script)."""
import os, re, sys, json, statistics, time
from playwright.sync_api import sync_playwright

BASE = os.environ.get("BASE", "http://127.0.0.1:8080")
LABEL = sys.argv[1] if len(sys.argv) > 1 else "run"
CSV = os.path.join(os.path.dirname(os.path.abspath(__file__)), "_import_477.csv")
md = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "design-map.md")
EMAIL, PW = re.search(r"demo user \(local only\): `([^`]+)` / `([^`]+)`", open(md, encoding="utf-8").read()).groups()
INIT = """
window.__p=[]; window.__e=[]; window.__lt=[];
const o=CanvasRenderingContext2D.prototype.putImageData;
CanvasRenderingContext2D.prototype.putImageData=function(){window.__p.push(performance.now());return o.apply(this,arguments)};
const d0=CanvasRenderingContext2D.prototype.drawImage;
CanvasRenderingContext2D.prototype.drawImage=function(){window.__p.push(performance.now());return d0.apply(this,arguments)};
for (const T of [OffscreenCanvasRenderingContext2D]) { try{const q=T.prototype.putImageData; T.prototype.putImageData=function(){window.__p.push(performance.now());return q.apply(this,arguments)}}catch(e){} }
for (const t of ['keydown','mousedown','wheel']) window.addEventListener(t,()=>window.__e.push(performance.now()),true);
try{new PerformanceObserver(l=>{for(const x of l.getEntries())window.__lt.push([x.startTime,x.duration])}).observe({entryTypes:['longtask']})}catch(e){}
"""
results = {}

def measure(page, name, action, settle=700):
    page.evaluate("window.__p=[];window.__e=[];window.__lt=[];window.__t0=performance.now()")
    action()
    page.wait_for_timeout(settle)
    d = page.evaluate("({p:window.__p,e:window.__e,lt:window.__lt,t0:window.__t0})")
    ev = d["e"] or [d["t0"]]
    lat = []
    for t in ev:
        nxt = [x for x in d["p"] if x >= t]
        if nxt:
            lat.append(nxt[0] - t)
    last = (max(d["p"]) - ev[0]) if d["p"] else None
    busy = sum(x[1] for x in d["lt"])
    results[name] = {"events": len(ev), "repaints": len(d["p"]),
                     "first_paint_ms_median": round(statistics.median(lat)) if lat else None,
                     "first_paint_ms_max": round(max(lat)) if lat else None,
                     "until_last_paint_ms": round(last) if last else None, "long_task_ms": round(busy)}
    print(name, results[name], flush=True)

with sync_playwright() as p:
    b = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
    ctx = b.new_context(viewport={"width": 1440, "height": 900})
    ctx.add_init_script(INIT)
    assert ctx.request.post(BASE + "/api/auth/login", data={"email": EMAIL, "password": PW}).ok
    page = ctx.new_page()
    t0 = time.time(); page.goto(BASE + "/app/"); 
    while page.evaluate("window.__p.length") == 0:
        page.wait_for_timeout(100)
    print("first paint after load (s):", round(time.time() - t0, 2)); results["load_to_first_paint_s"] = round(time.time() - t0, 2)
    page.wait_for_timeout(2500)
    m, k = page.mouse, page.keyboard
    measure(page, "open_page_people(520 rows)", lambda: m.click(130, 230), 2500)
    measure(page, "open_page_tasks", lambda: m.click(130, 162), 1500)
    m.click(130, 230); page.wait_for_timeout(2500)
    def fresh():
        m.click(130, 124); page.wait_for_timeout(800); m.click(130, 230); page.wait_for_timeout(2500)
    fresh()
    def type_search():
        m.click(480, 257); page.wait_for_timeout(300)
        page.evaluate("window.__p=[];window.__e=[];window.__lt=[]")
        for ch in "bulk 1":
            k.type(ch); page.wait_for_timeout(150)
    measure(page, "type_in_search_6_chars", type_search, 800)
    k.press("Control+a"); k.press("Delete"); k.press("Enter"); page.wait_for_timeout(1500)
    fresh()
    measure(page, "open_add_person_drawer", lambda: m.click(1351, 200), 1200)
    measure(page, "close_drawer_escape", lambda: k.press("Escape"), 800)
    k.press("Escape"); fresh()
    measure(page, "open_import_dialog", lambda: m.click(1262, 200), 1500)
    page.screenshot(path=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "design-referrence", "shots", f"perf-import-open-{LABEL}.png"))
    # choose the 477-row file: the dialog opens a file chooser
    try:
        with page.expect_file_chooser(timeout=4000) as fc:
            btns = [(680, 471)]
            for (x, y) in btns:
                m.click(x, y); page.wait_for_timeout(300)
        fc.value.set_files(CSV)
        measure(page, "import_upload_and_map_step", lambda: page.wait_for_timeout(100), 6000)
        page.screenshot(path=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "design-referrence", "shots", f"perf-import-map-{LABEL}.png"))
        measure(page, "import_check_file_477_rows", lambda: m.click(490, 648), 5000)
        page.screenshot(path=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "design-referrence", "shots", f"perf-import-check-{LABEL}.png"))
        measure(page, "import_dialog_scroll_10_steps", lambda: [(m.move(720, 450), m.wheel(0, 250), page.wait_for_timeout(150)) for _ in range(10)], 800)
        page.screenshot(path=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "design-referrence", "shots", f"perf-import-scrolled-{LABEL}.png"))
    except Exception as e:
        print("import file step not reached:", str(e)[:120])
    page.keyboard.press("Escape"); page.wait_for_timeout(500)
    m.click(130, 124); page.wait_for_timeout(800); m.click(130, 230); page.wait_for_timeout(2500)
    def hover():
        for i in range(30):
            m.move(700 + (i % 5) * 20, 350 + i * 16); page.wait_for_timeout(40)
    measure(page, "mouse_move_30_steps_over_rows", hover, 600)
    m.click(130, 124); page.wait_for_timeout(800); m.click(130, 230); page.wait_for_timeout(2500)
    def scroll():
        m.move(800, 500)
        for _ in range(10):
            m.wheel(0, 300); page.wait_for_timeout(120)
    measure(page, "scroll_table_10_wheel_steps", scroll, 800)
    b.close()
json.dump(results, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), f"_perf_{LABEL}.json"), "w"), indent=1)

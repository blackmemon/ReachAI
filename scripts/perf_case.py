#!/usr/bin/env python3
"""One case in a fresh browser each run (15 runs): the time from the click to the first and to the last repaint.
Usage: BASE=http://127.0.0.1:8080 RUNS=15 CASE=drawer|import python scripts/perf_case.py"""
import os, re, sys, statistics
from playwright.sync_api import sync_playwright
BASE = os.environ.get("BASE", "http://127.0.0.1:8080"); RUNS = int(os.environ.get("RUNS", "15")); CASE = os.environ.get("CASE", "drawer")
HERE = os.path.dirname(os.path.abspath(__file__))
EMAIL, PW = re.search(r"demo user \(local only\): `([^`]+)` / `([^`]+)`", open(os.path.join(HERE, "..", "docs", "design-map.md"), encoding="utf-8").read()).groups()
INIT = """window.__p=[];window.__e=[];
const o=CanvasRenderingContext2D.prototype.putImageData;
CanvasRenderingContext2D.prototype.putImageData=function(){window.__p.push(performance.now());return o.apply(this,arguments)};
for (const t of ['keydown','pointerdown','wheel']) window.addEventListener(t,()=>window.__e.push(performance.now()),true);"""
XY = {"drawer": (1351, 200), "import": (1262, 200)}[CASE]
first, last = [], []
with sync_playwright() as p:
    b = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
    for i in range(RUNS):
        ctx = b.new_context(viewport={"width": 1440, "height": 900}); ctx.add_init_script(INIT)
        ctx.request.post(BASE + "/api/auth/login", data={"email": EMAIL, "password": PW})
        pg = ctx.new_page(); pg.goto(BASE + "/app/")
        while pg.evaluate("window.__p.length") == 0: pg.wait_for_timeout(100)
        pg.wait_for_timeout(2000); pg.mouse.click(130, 230); pg.wait_for_timeout(2500)
        pg.evaluate("window.__p=[];window.__e=[]")
        pg.mouse.click(*XY); pg.wait_for_timeout(2000)
        d = pg.evaluate("({p:window.__p,e:window.__e})"); e0 = d["e"][0]; nxt = [x - e0 for x in d["p"] if x >= e0]
        first.append(nxt[0]); last.append(nxt[-1]); ctx.close()
    b.close()
f = lambda v: f"median {statistics.median(v):.0f}, range {min(v):.0f} to {max(v):.0f} ms"
print(CASE, "first repaint:", f(first), "| last repaint:", f(last))

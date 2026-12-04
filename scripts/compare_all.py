#!/usr/bin/env python3
"""Automatic reference-vs-app comparison.

For every state below (page, tab, drawer, dialog) and four views (1440 light, 1440 dark, 768/820 dark, 390 dark):
  1. captures the reference (python -m http.server 8099 in docs/design-referrence) and the app (127.0.0.1:8080),
  2. writes ONE side-by-side image (reference left, app right, labelled) to docs/compare/pairs/<id>__<view>.png,
  3. writes a difference image to docs/compare/diff/ and a number: the percentage of changed pixels after both images are
     blurred and reduced (text that differs only because the data differs mostly disappears, layout boxes stay),
  4. writes docs/compare-report.md: every pair with its number, worst first, and every pair that could not be captured.

Usage: python scripts/compare_all.py [--only TEXT] [--views 1440-dark,390-dark] [--recapture-ref] [--skip-ref] [--skip-app] [--skip-compare]
One browser at a time; each browser is closed before the next one starts."""
import argparse, json, os, re, sys, time
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
OUT = os.path.join(ROOT, "docs", "compare")
for d in ("ref", "app", "pairs", "diff", "top"):
    os.makedirs(os.path.join(OUT, d), exist_ok=True)
COORDS_FILE = os.path.join(OUT, "ref_coords.json")
FAIL_FILE = os.path.join(OUT, "failures.json")
THRESHOLD = 15.0   # pairs above this many changed pixels (percent) must be opened and checked
REF_URL = "http://127.0.0.1:8099/ReachAI.html"
APP = os.environ.get("BASE", "http://127.0.0.1:8080")
md = open(os.path.join(ROOT, "docs", "design-map.md"), encoding="utf-8").read()
EMAIL, PW = re.search(r"demo user \(local only\): `([^`]+)` / `([^`]+)`", md).groups()

# view id -> (reference frame index, reference width, app viewport, mode)
VIEWS = {
    "1440-light": (1, 1440, (1440, 900), "light"),
    "1440-dark": (1, 1440, (1440, 900), "dark"),
    "768-dark": (2, 820, (768, 1024), "dark"),
    "390-dark": (3, 390, (390, 844), "dark"),
}
# distance of the theme button from the right edge of each reference frame
THEME_X = {1: 128, 2: 120, 3: 23}
# page key -> (sidebar text, which match, app sidebar: ("top"|"bot", y at 1440x900))
PAGES = {
    "dashboard": ("Dashboard", 0, ("top", 124)), "tasks": ("Tasks", 0, ("top", 162)), "people": ("People", 0, ("top", 230)),
    "companies": ("Companies", 0, ("top", 268)), "lists": ("Lists", 0, ("top", 306)), "enrichment": ("Enrichment", 0, ("top", 344)),
    "emails": ("Emails", 0, ("top", 412)), "templates": ("Templates", 0, ("top", 450)), "sequences": ("Sequences", 0, ("top", 488)),
    "domains": ("Domain Health", 0, ("top", 526)), "calls": ("Calls", 0, ("top", 564)), "conversations": ("Conversations", 0, ("top", 633)),
    "meetings": ("Meetings", 0, ("top", 671)), "contracts": ("Contracts", 0, ("top", 709)), "followups": ("Follow-ups", 0, ("top", 747)),
    "research": ("Research", 1, ("bot", 564)), "campaigns": ("All Campaigns", 0, ("bot", 632)), "schedule": ("Schedule", 0, ("bot", 670)),
    "reports": ("Reports", 0, ("bot", 739)), "settings": ("Settings", 0, ("bot", 777)), "help": ("Help", 0, ("bot", 815)),
}
# state id -> (page key, steps). A step is (kind, text): tab (regex at the start, last match), row (first match), btn (last match)
S = []
for k in PAGES:
    S.append((k, k, []))
S += [
    ("lists-companies", "lists", [("tab", "Company lists")]),
    ("enrichment-companies", "enrichment", [("tab", "Companies")]),
    ("domains-history", "domains", [("tab", "History")]), ("domains-domains", "domains", [("tab", "Domains")]),
    ("calls-agents", "calls", [("tab", "AI agents")]), ("calls-campaigns", "calls", [("tab", "AI campaigns")]), ("calls-log", "calls", [("tab", "Call log")]),
    ("meetings-meetings", "meetings", [("tab", "Meetings")]), ("meetings-booking", "meetings", [("tab", "Booking links")]),
    ("meetings-inbound", "meetings", [("tab", "Inbound routing")]), ("meetings-analytics", "meetings", [("tab", "Analytics")]),
    ("meetings-integrations", "meetings", [("tab", "Integrations")]),
    ("followups-sequences", "followups", [("tab", "Sequences")]), ("followups-tasks", "followups", [("tab", "Tasks")]),
    ("followups-rules", "followups", [("tab", "Automation Rules")]), ("followups-analytics", "followups", [("tab", "Analytics")]),
    ("contracts-detail", "contracts", [("row", "Northwind rollout")]),
    ("contracts-milestones", "contracts", [("row", "Northwind rollout"), ("tab", "Milestones")]),
    ("contracts-diary", "contracts", [("row", "Northwind rollout"), ("tab", "Work diary")]),
    ("contracts-payments", "contracts", [("row", "Northwind rollout"), ("tab", "Payments")]),
    ("contracts-feedback", "contracts", [("row", "Northwind rollout"), ("tab", "Feedback")]),
    ("contracts-activity", "contracts", [("row", "Northwind rollout"), ("tab", "Activity")]),
    ("research-competitors", "research", [("tab", "Competitors")]), ("research-data", "research", [("tab", "Data Collections")]),
]
SET_TABS = ["Company Details", "Users", "AI Assistant", "AI Usage", "Roles", "Permissions", "Profile", "Notifications", "Data Grid", "Help & Support", "Integrations"]
for i, t in enumerate(SET_TABS[1:], 1):
    S.append((f"settings-{re.sub('[^a-z]+', '-', t.lower()).strip('-')}", "settings", [("stab", t)]))
S += [
    ("people-add-drawer", "people", [("btn", "Add person")]), ("people-import-dialog", "people", [("btn", "Import")]),
    ("people-filter-drawer", "people", [("btn", "Filter")]), ("tasks-new-drawer", "tasks", [("btn", "New task")]),
    ("contracts-new-drawer", "contracts", [("btn", "New contract")]), ("companies-add-drawer", "companies", [("btn", "Add company")]),
]
STATES = {sid: (page, steps) for sid, page, steps in S}
CONTRACT_IDS = ["contracts-detail", "contracts-milestones", "contracts-diary", "contracts-payments", "contracts-feedback", "contracts-activity"]
# click positions in the APP for states whose layout differs from the reference (measured on app screenshots), by (state, width)
APP_CLICKS = {}
for _sid, _xs in (("calls-agents", 0), ("calls-campaigns", 1), ("calls-log", 2)):
    APP_CLICKS[(_sid, 1440)] = [([398, 494, 584][_xs], 312)]
    APP_CLICKS[(_sid, 768)] = [([138, 235, 325][_xs], 317)]
    APP_CLICKS[(_sid, 390)] = [([139, 221, 326][_xs], 431)]
for _sid, _i in (("followups-sequences", 0), ("followups-tasks", 1), ("followups-rules", 2), ("followups-analytics", 3)):
    APP_CLICKS[(_sid, 1440)] = [([438, 516, 616, 726][_i], 544)]
    APP_CLICKS[(_sid, 768)] = [([178, 257, 356, 466][_i], 554)]
    APP_CLICKS[(_sid, 390)] = None    # the tab bar is far below the first screen
for _w, _pts in ((1440, {"add": (1351, 200), "imp": (1262, 200), "flt": (1371, 257)}), (768, {"add": (679, 203), "imp": (589, 203), "flt": (697, 257)}), (390, {"add": (302, 198), "imp": (212, 198), "flt": (329, 303)})):
    APP_CLICKS[("people-add-drawer", _w)] = [_pts["add"]]
    APP_CLICKS[("people-import-dialog", _w)] = [_pts["imp"]]
    APP_CLICKS[("people-filter-drawer", _w)] = [_pts["flt"]]
APP_CLICKS[("companies-add-drawer", 1440)] = [(1351, 200)]
APP_CLICKS[("companies-add-drawer", 768)] = [(683, 203)]
APP_CLICKS[("companies-add-drawer", 390)] = [(300, 198)]
APP_CLICKS[("tasks-new-drawer", 390)] = None
APP_CLICKS[("contracts-new-drawer", 390)] = None
APP_CLICKS[("tasks-new-drawer", 1440)] = [(1356, 204)]
APP_CLICKS[("tasks-new-drawer", 768)] = [(685, 204)]
SETTINGS_IDX = {sid: SET_TABS.index(t) for sid, (page, steps) in STATES.items() if page == "settings" and steps for _, t in steps[:1]}
Y_SET = [174, 208, 242, 277, 311, 345, 379, 413, 447, 481, 515]
W390 = [118, 60, 86, 70, 55, 82, 60, 86, 76, 102, 86]
E390 = []
_x = 15
for _w in W390:
    E390.append((_x, _x + _w)); _x += _w + 4


def load(p, default):
    try:
        return json.load(open(p, encoding="utf-8"))
    except Exception:
        return default


def pick(f, kind, text, nth0=None):
    from playwright.sync_api import Locator  # noqa
    if kind == "tab":
        return f.get_by_text(re.compile(r"^" + re.escape(text))).last
    if kind == "stab":   # a Settings tab: its list comes before the page content, so the first match is the tab
        return f.get_by_text(re.compile(r"^" + re.escape(text) + "$")).first
    if kind == "row":
        return f.get_by_text(text, exact=True).first
    if kind == "btn":
        return f.get_by_text(text, exact=True).last
    raise ValueError(kind)


def capture_ref(only, views, fails):
    from playwright.sync_api import sync_playwright
    coords = load(COORDS_FILE, {})
    with sync_playwright() as p:
        b = p.chromium.launch(); pg = b.new_page(viewport={"width": 1700, "height": 1400})
        pg.goto(REF_URL); pg.wait_for_timeout(6000)
        for fi in (1, 2, 3):
            f = pg.frames[fi]
            todo = {v: c for v, c in VIEWS.items() if c[0] == fi and (not views or v in views)}
            if not todo: continue
            # modes of this frame, dark first; the theme button is the first icon button right of the search box
            for mode in ("dark", "light"):
                vs = [v for v, c in todo.items() if c[3] == mode]
                if not vs: continue
                if mode == "light":
                    pg.goto(REF_URL); pg.wait_for_timeout(6000); f = pg.frames[fi]   # clean page: no drawer left open
                    box = f.locator("body").bounding_box()
                    pg.mouse.click(box["x"] + VIEWS[vs[0]][1] - THEME_X[fi], box["y"] + 32); f.wait_for_timeout(600)
                for sid, (page, steps) in STATES.items():
                    if only and only not in sid: continue
                    v = vs[0]
                    out = os.path.join(OUT, "ref", f"{sid}__{v}.png")
                    if os.path.exists(out) and not ARGS.recapture_ref: continue
                    try:
                        if steps and steps[0][0] == "btn":
                            # a drawer or dialog of the reference cannot always be closed: start these from a fresh page
                            pg.goto(REF_URL); pg.wait_for_timeout(6000); f = pg.frames[fi]
                            if mode == "light":
                                fb = f.locator("body").bounding_box()
                                pg.mouse.click(fb["x"] + VIEWS[vs[0]][1] - THEME_X[fi], fb["y"] + 32); f.wait_for_timeout(600)
                        pg.keyboard.press("Escape"); pg.keyboard.press("Escape")   # close a drawer or dialog left open by the state before
                        sbox = f.locator("body").bounding_box()
                        if fi in (2, 3):   # narrow: open the menu first
                            f.locator("body").evaluate("e => e.scrollIntoView()"); sbox = f.locator("body").bounding_box()
                            pg.mouse.click(sbox["x"] + 25, sbox["y"] + 32); f.wait_for_timeout(500)
                        txt, nth, _ = PAGES[page]
                        f.get_by_text(txt, exact=True).nth(nth).click(timeout=4000); f.wait_for_timeout(900)
                        cs = []
                        for kind, text in steps:
                            loc = pick(f, kind, text)
                            loc.scroll_into_view_if_needed(timeout=3000)
                            bb = loc.bounding_box(); sbox = f.locator("body").bounding_box()
                            cs.append([bb["x"] + bb["width"] / 2 - sbox["x"], bb["y"] + bb["height"] / 2 - sbox["y"]])
                            loc.click(timeout=4000); f.wait_for_timeout(900)
                        coords.setdefault(sid, {})[v] = cs
                        f.locator("body").screenshot(path=out)
                    except Exception as e:
                        fails[f"{sid}__{v}"] = "reference: " + str(e).split("\n")[0][:120]
                if mode == "light":
                    pg.mouse.click(box["x"] + VIEWS[vs[0]][1] - THEME_X[fi], box["y"] + 32); f.wait_for_timeout(400)
        b.close()
    json.dump(coords, open(COORDS_FILE, "w"), indent=0)


def capture_app(only, views, fails):
    from playwright.sync_api import sync_playwright
    coords = load(COORDS_FILE, {})
    with sync_playwright() as p:
        b = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
        for v, (fi, rw, (w, h), mode) in VIEWS.items():
            if views and v not in views: continue
            ctx = b.new_context(viewport={"width": w, "height": h})
            if mode == "light": ctx.add_init_script("localStorage.setItem('theme','light')")
            assert ctx.request.post(APP + "/api/auth/login", data={"email": EMAIL, "password": PW}).ok
            pg = ctx.new_page(); m = pg.mouse; narrow = w < 1000
            for sid, (page, steps) in STATES.items():
                if only and only not in sid: continue
                out = os.path.join(OUT, "app", f"{sid}__{v}.png")
                try:
                    pg.goto(APP + "/app/"); pg.wait_for_timeout(3500)
                    if narrow: m.click(38, 31); pg.wait_for_timeout(500)
                    where, y = PAGES[page][2]
                    if where == "bot":
                        m.move(130, 500); m.wheel(0, 3000); pg.wait_for_timeout(300); y = y + (h - 900)
                    m.click(130, y); pg.wait_for_timeout(2300)
                    cs = coords.get(sid, {}).get(v, [])
                    if sid in SETTINGS_IDX:
                        i = SETTINGS_IDX[sid]
                        if w == 390:
                            cx = (E390[i][0] + E390[i][1]) / 2; sc = min(max(0, cx - 195), 561)
                            if sc: m.move(200, 175); m.wheel(sc, 0); pg.wait_for_timeout(500)
                            m.click(cx - sc, 175)
                        else:
                            m.click(380 if w == 1440 else 100, Y_SET[i])
                        pg.wait_for_timeout(1500)
                    elif (sid, w) in APP_CLICKS:
                        if APP_CLICKS[(sid, w)] is None:
                            raise RuntimeError("the tab bar is below the first screen: not automated")
                        for x, yy in APP_CLICKS[(sid, w)]:
                            m.click(x, yy); pg.wait_for_timeout(1500)
                    elif sid in CONTRACT_IDS and w != 390:
                        idx = CONTRACT_IDS.index(sid)
                        m.click(357, 538) if w == 1440 else m.click(95, 631); pg.wait_for_timeout(2000)
                        if idx:
                            tx, ty = ([None, 408, 502, 592, 680, 761], 320) if w == 1440 else ([59, 148, 242, 333, 420, 501], 545)
                            m.click(tx[idx], ty); pg.wait_for_timeout(1500)
                    elif steps and w == 390 and sid in ("contracts-detail", "contracts-milestones", "contracts-diary", "contracts-payments", "contracts-feedback", "contracts-activity"):
                        idx = ["contracts-detail", "contracts-milestones", "contracts-diary", "contracts-payments", "contracts-feedback", "contracts-activity"].index(sid)
                        m.move(200, 500); m.wheel(0, 400); pg.wait_for_timeout(600)
                        m.click(80, 567); pg.wait_for_timeout(2000)
                        # the six tabs wrap into two lines on a phone (measured on app screenshots)
                        txs, tys = [0, 148, 243, 61, 148, 229], [0, 332, 332, 364, 364, 364]
                        if idx: m.click(txs[idx], tys[idx]); pg.wait_for_timeout(1500)
                        m.move(200, 500); m.wheel(0, -3000); pg.wait_for_timeout(600)   # back to the top, like the reference
                    else:
                        if len(cs) != len(steps) and steps:
                            raise RuntimeError("no click positions from the reference (reference capture failed)")
                        for x, yy in cs:
                            m.click(x, yy); pg.wait_for_timeout(1500)
                    pg.screenshot(path=out)
                except Exception as e:
                    fails[f"{sid}__{v}"] = "app: " + str(e).split("\n")[0][:120]
                    if os.path.exists(out): os.remove(out)   # never compare an old picture of another state
            ctx.close()
        b.close()


def blur_small(im):
    g = im.convert("L").filter(ImageFilter.GaussianBlur(5))
    return np.asarray(g.resize((max(1, g.width // 4), max(1, g.height // 4)), Image.BOX), dtype=np.float32)


NOTES = {}


def compare_pair(sid, v, fails):
    fi, rw, (w, h), mode = VIEWS[v]
    rp, ap = (os.path.join(OUT, d, f"{sid}__{v}.png") for d in ("ref", "app"))
    if not (os.path.exists(rp) and os.path.exists(ap)):
        return None
    r, a = Image.open(rp).convert("RGB"), Image.open(ap).convert("RGB")
    x0, y0 = (260, 64) if w == 1440 else (0, 64)     # leave out the sidebar and the top bar
    W = min(r.width, a.width); H = min(r.height, a.height, h)
    rc, ac = r.crop((x0, y0, W, H)), a.crop((x0, y0, W, H))
    rb, ab = blur_small(rc), blur_small(ac)
    d = np.abs(rb - ab)
    pct = float((d > 24).mean() * 100)
    # difference image
    dimg = Image.fromarray(np.clip(d * 4, 0, 255).astype("uint8")).resize(rc.size, Image.NEAREST)
    dimg.save(os.path.join(OUT, "diff", f"{sid}__{v}.png"))
    # side by side
    gap, bar = 10, 26
    sbs = Image.new("RGB", (rc.width * 2 + gap, rc.height + bar), (255, 0, 255))
    sbs.paste(rc, (0, bar)); sbs.paste(ac, (rc.width + gap, bar))
    dr = ImageDraw.Draw(sbs)
    dr.rectangle((0, 0, sbs.width, bar), fill=(30, 30, 30))
    dr.text((6, 7), f"{sid}  |  {v}  |  REFERENCE (left)    APP (right)    changed pixels {pct:.1f}%", fill=(255, 255, 255))
    note = ""
    page = STATES[sid][0]
    base = os.path.join(OUT, "app", f"{page}__{v}.png")
    if STATES[sid][1] and page != sid and os.path.exists(base) and sid not in SETTINGS_IDX:
        b0 = blur_small(Image.open(base).convert("RGB").crop((x0, y0, W, H)))
        if float((np.abs(b0 - ab) > 24).mean() * 100) < 0.8:
            note = "app looks the same as its page: the tab or button click may not have worked"
    NOTES[f"{sid}__{v}"] = note
    sc = min(1.0, 1800 / sbs.width)
    if sc < 1: sbs = sbs.resize((int(sbs.width * sc), int(sbs.height * sc)))
    sbs.save(os.path.join(OUT, "pairs", f"{sid}__{v}.png"))
    return pct


def main():
    views = [x for x in ARGS.views.split(",") if x] if ARGS.views else list(VIEWS)
    fails = load(FAIL_FILE, {}) if (ARGS.only or ARGS.views or ARGS.skip_ref or ARGS.skip_app) else {}
    t0 = time.time()
    if not ARGS.skip_ref:
        capture_ref(ARGS.only, views, fails); print("reference captured", round(time.time() - t0), "s", flush=True)
        for k, v in fails.items(): print("  ref problem:", k, v, flush=True)
    if not ARGS.skip_app:
        capture_app(ARGS.only, views, fails); print("app captured", round(time.time() - t0), "s", flush=True)
    if ARGS.skip_compare:
        json.dump(fails, open(FAIL_FILE, "w"), indent=0); return
    rows = []
    for sid in STATES:
        for v in views:
            if ARGS.only and ARGS.only not in sid: continue
            key = f"{sid}__{v}"
            pct = compare_pair(sid, v, fails)
            if pct is None:
                fails.setdefault(key, "image missing")
            else:
                fails.pop(key, None)
                rows.append((pct, sid, v))
    json.dump(fails, open(FAIL_FILE, "w"), indent=0)
    # the report uses every pair that has images on disk, not only the ones of this run
    rows = []
    for sid in STATES:
        for v in VIEWS:
            if os.path.exists(os.path.join(OUT, "pairs", f"{sid}__{v}.png")):
                pct = compare_pair(sid, v, fails)
                if pct is not None: rows.append((pct, sid, v))
    rows.sort(reverse=True)
    lines = ["# Comparison report (reference against app)", "",
             f"Made by `scripts/compare_all.py`. The number is the percentage of pixels that changed after both images were blurred and reduced, "
             f"with the sidebar and top bar left out (text that only differs because the data differs mostly disappears; cards, tables, buttons and spacing stay). "
             f"Images: `docs/compare/pairs/<state>__<view>.png` (reference left, app right), differences in `docs/compare/diff/`.", "",
             f"Pairs captured and compared: **{len(rows)}**. Pairs that could not be captured: **{len(fails)}**.", "",
             "| # | Pair (state, view) | Changed pixels % | Note |", "|---|---|---|---|"]
    for i, (pct, sid, v) in enumerate(rows, 1):
        lines.append(f"| {i} | {sid} ({v}) | {pct:.1f} | {NOTES.get(f'{sid}__{v}', '')} |")
    # per page: "done" only when every pair was captured and every pair above the threshold was opened and checked (docs/compare/opened.json)
    opened = set(load(os.path.join(OUT, "opened.json"), []))
    pct_of = {f"{sid}__{v}": pct for pct, sid, v in rows}
    lines += ["", f"## Pages (threshold {THRESHOLD}%)", "", "| Page | Pairs | Captured | Highest % | Above threshold | Above threshold and opened | Status |", "|---|---|---|---|---|---|---|"]
    for page in PAGES:
        keys = [f"{sid}__{v}" for sid, (pg_, st) in STATES.items() if pg_ == page for v in VIEWS]
        got = [k for k in keys if k in pct_of]
        above = [k for k in got if pct_of[k] > THRESHOLD]
        done_open = [k for k in above if k in opened]
        status = "done" if len(got) == len(keys) and len(done_open) == len(above) else ("partly done" if got else "not done")
        lines.append(f"| {page} | {len(keys)} | {len(got)} | {max([pct_of[k] for k in got], default=0):.1f} | {len(above)} | {len(done_open)} | {status} |")
    lines += ["", "## Pairs that could not be captured", "", "| Pair | Reason |", "|---|---|"]
    for k, why in sorted(fails.items()):
        lines.append(f"| {k.replace('__', ' (')}) | {why} |")
    open(os.path.join(ROOT, "docs", "compare-report.md"), "w", encoding="utf-8").write("\n".join(lines) + "\n")
    if rows:
        import statistics
        print(f"pairs {len(rows)}  failed {len(fails)}  mean {statistics.mean(r[0] for r in rows):.2f}  median {statistics.median(r[0] for r in rows):.2f}  max {rows[0][0]:.1f} ({rows[0][1]} {rows[0][2]})")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", default=""); ap.add_argument("--views", default="")
    ap.add_argument("--recapture-ref", action="store_true"); ap.add_argument("--skip-ref", action="store_true")
    ap.add_argument("--skip-app", action="store_true"); ap.add_argument("--skip-compare", action="store_true")
    ARGS = ap.parse_args()
    main()

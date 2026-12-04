# Honest status

Written in simple English. Nothing here is rounded up. Last updated with the final build.

## Finished and tested by automated tests (60 tests, all pass)
- Sign in, sign up (first user is Owner), invite, accept invite, logout, change password. 24-hour hard limit and idle limit. Lock after 5 wrong passwords. Browser sessions use an HttpOnly cookie and a CSRF token.
- Companies are separate. PostgreSQL row level security is forced on every company table. A test proves a raw query cannot read another company's rows.
- Records for every page of the artifact: create, read, update (with a version check), delete, list, search, filters, sort and paging.
- Roles and permissions on every action in the API, import, export, integrations, engines and the command line.
- Import (People and Companies only): CSV and XLSX, column matching, check before saving, duplicates, skip or update, validation, progress, summary, failed-rows file.
- Export on every record table: CSV and XLSX, selected or all rows, visible columns or all fields, current search, filters and sort.
- Integrations table with Connect, Reconnect, Test, Configure, Disconnect. Keys are encrypted on the server.
- Settings tabs, including the editable AI Assistant system prompt with default and reset.
- Sending email (SendGrid, Resend, Mailgun, Gmail, Microsoft 365), including renewing an expired sign-in token. A failed send is saved as Failed with the reason.
- AI Assistant chat (Anthropic and OpenAI): the saved system prompt is sent, history is kept, usage is counted, the monthly limit is enforced.
- Sequences: step editor rules, enrolling by id or email, automatic sending of due steps (a timer runs once a minute), follow-ups in the same thread, waiting in business days, stopping when a person replied, skipping "Do not contact" people.
- Domain Health: real DNS TXT lookups for SPF, DKIM (common selectors) and DMARC with a clear result and notes.
- Contract milestones and payment pages (Stripe). A milestone becomes Paid only when the provider says it is paid.
- AI phone calls (Vapi, Retell) and video meetings (Zoom, Google Meet).
- Command line: every command in the README, including the engine commands.

## Tested only against a stand-in provider
The provider tests call a small fake server that we wrote, which answers like a provider would. They prove our code only says Connected after an answer of "accepted", and that it sends the requests we expect. **No provider was tested with a real account.** Do not assume any of these work until you try them with your own keys: SendGrid, Resend, Mailgun, Gmail, Microsoft 365, Vapi, Retell, Google Calendar, Outlook Calendar, Anthropic, OpenAI, Twilio, Telnyx, Zoom, Google Meet, Stripe. The web addresses and answer formats were written from the provider documents as we understood them and may need small fixes. DNS checks were tested with a fake DNS answer, not against live domains.

## Built and run in a real browser, but only partly checked
- Both WebAssembly bundles build (`scripts/build_wasm.sh`) and run in headless Chrome with a software renderer. In that browser we signed up, reached the dashboard, signed in again after a reload, switched light and dark (the choice is remembered), opened Sequences, created a sequence, and saved a step with the step editor. We also looked at the public page (sign in, create company, Privacy, Terms, Cookies, cookie banner).
- The Content Security Policy is on and the pages ran under it without errors.
- **Not looked at in a browser:** the import and export dialogs, the Settings tabs, Integrations, the record pages for emails, domains, contracts and people, the AI chat box, and the screens at any size other than 1440 x 900. They compile and their server calls are tested, but nobody has seen them draw or clicked them.
- The layout is not responsive yet. It was only seen at 1440 x 900. There is no phone or tablet layout.
- The screens follow the artifact's colours, Geist fonts, sidebar groups, frozen first column and table controls. They do **not** match the artifact exactly: they were not compared screen by screen, and some artifact details are missing (see below).
- `wasm-opt` and `brotli` are not installed here, so the bundles are not size-optimised or Brotli compressed (about 5.8 MB and 5.3 MB for the app and public bundles). Start time and size were not measured on a real network.
- The Pragati Narrow font from the standard was not used; the artifact uses Geist.

## Not built
- Enrichment runs and research collection (the pages are records you fill in; nothing fetches data from the web).
- Conversations as a live inbox (replies are not read from the mailbox, so "replied" must be marked by a person or the command line).
- More than one email or phone number per person.
- Deleting or leaving a company.
- Two-step sign-in, and rate limiting by address (only the account lock exists).
- The sign-in for Microsoft calendar, Zoom and Google needs the server owner's OAuth apps (see README).
- Web Worker for heavy work, Redis and DuckDB (see `docs/adr/`).

## Choices that differ from the skill (see `docs/adr/`)
No Redis, no DuckDB, no Web Worker, and sessions are in PostgreSQL. The `auth` crate is inside `backend`. A `cli` crate was added. Only the software (tiny-skia) renderer is used. There are two WebAssembly bundles.

## Not tested
Load (1 million users), restore drill, rolling release, screen readers, other browsers than headless Chrome, mobile sizes, contrast checks, privacy law review, any real provider account.

## Screen design (redesign to match the artifact)

The screens were restyled to follow the ReachAI artifact: its colour tokens (dark and light, accent #78C6FF), the 260 px sidebar with icons and group headings, the 64 px top bar, breadcrumb and page title with subtitle, stat cards, card-wrapped tables (36 px header, 65 px rows, avatars, status badges, frozen first column), the right-side drawer for add and edit, the Settings tab list with cards, and the Integrations table. Only the frontend screens changed. No server, database, API or permission code changed.

What was compared by eye against the live artifact: sidebar, top bar, Settings and Integrations (light), and the matching screens in this app in dark and light, at 1440, 700 and 420 px wide.
What was NOT compared page by page: Tasks, Companies, Lists, Enrichment, Emails, Templates, Sequences (step editor), Calls, Conversations, Meetings, Contracts, Follow-ups, Research tabs, Campaigns, Schedule, Reports, Help, the other Settings tabs, the import, export and connect dialogs, and the artifact's own tablet and mobile boards. These use the same table, drawer and form styling, but small differences are likely. Exact font weights and the "blackmemon" logo are approximations (the logo is drawn as plain text). The notification bell has no panel yet.


## Per-page layouts (second design pass)

Every page now has its own layout, built from its own note in `docs/design-map.md` (Dashboard cards, Emails folder and reading pane, Meetings calendar, Conversations chat split, Sequence step timeline, Contract step bar and tabs, Settings tab cards, Help accordion, filter drawer, and so on). The shared parts are the same everywhere. Only frontend files changed (`frontend/src`). No server, database, API or permission code changed.

What was checked: each page was opened in a browser at 1440 px and compared with the artifact (light and dark for several pages); the Dashboard was also checked at 600 px. The checklist with a yes/partly answer for every page is Part 2 of `docs/design-map.md`.
What was NOT checked: every page at tablet and phone width, every page in both colour modes, every dialog and every state (errors, long text), and click-through of every button after the redesign. The Playwright screenshots used here use a software renderer.
What is not built because the app stores no such data or has no such feature: profile panel tabs, email stars/labels/attachments, template body editor and preview, domain scan history, call agents and campaigns, conversation message threads, booking links, inbound routing, follow-up automation rules, research assistant box, usage by model. These are listed per page in the checklist and were not faked.


## Input and speed fixes (this pass)

### What was fixed
- **Copy, cut, paste, select all** now work in every text input on the browser build. Cause: `window_clipboard` 0.5.1 has no web backend (it used a dummy that always failed), and winit stops the default of every key, so the browser never sends a paste event. Fix: a patched copy in `vendor/window_clipboard` (added with `[patch.crates-io]`) with `src/platform/web.rs`: a text buffer, `navigator.clipboard.writeText` on copy, and a capture-phase Ctrl/Cmd+V listener that reads `navigator.clipboard.readText` into the buffer and then replays the key press (Control key down, V down, V up, Control up) so Iced finds the text. Only Rust and generated wasm-bindgen code. `navigator.clipboard` is called through `js_sys::Reflect`, because the typed `Clipboard` of web-sys needs an unstable compiler flag.
- **Tab / Shift+Tab** move between inputs (`event::listen_with` subscription in both bundles). **Escape** closes the dialog, the filter drawer or the open drawer, also while an input has focus (an input captures Escape, so the plain keyboard listener never saw it). **Enter** submits search boxes, the login form and the record and task forms. Clicking the dark backdrop closes the drawer or dialog and no longer clicks the page behind it.
- **Show / Hide** button on every secret field (login, create company, accept invite, Settings Profile current and new password, secret integration credentials) through one helper (`ui::secret_row`). The state is cleared when the page, the tab or the dialog changes.
- **Rendering glitch** (dimmed or black pieces of the Add person drawer and the Import dialog after typing or scrolling): the blurred shadows were removed (drawer 40, dialog 50, dropdown 32; now blur 0), but the glitch stayed. Cause found by testing: the partial-redraw logic of the tiny-skia surface on the browser build. `vendor/iced_tiny_skia` is a patched copy that always redraws the whole surface on wasm. After this the Add person drawer, Filter drawer, Import dialog (all steps) and Settings screens drew correctly in the browser.
- Build: `[profile.release]` (opt-level 3, fat LTO, codegen-units 1, panic abort); `scripts/build_wasm.sh` uses `wasm-opt -O3`.

### What was measured (headless Chrome, software renderer, 521 people, 1440x900)
`scripts/perf.py` times the canvas repaints. "first paint" = median time from the input event to the next repaint; "busy" = main-thread long-task time in the scenario. Before = the build committed before this pass; after = the final release build. One run each, on a busy Windows laptop: expect about +-30% noise.

| Scenario | Before first / busy (ms) | After first / busy (ms) |
|---|---|---|
| Open People (521 rows) | 296 / 348 | 174 / 372 |
| Open Tasks | 147 / 305 | 176 / 214 |
| Type 6 characters in the search box | 73 / 474 | 129 / 951 |
| Open Add person drawer | 611 / 591 | 188 / 176 |
| Close drawer with Escape | (no Escape) | 130 / 115 |
| Open Import dialog | 852 / 834 | 163 / 142 |
| Choose a 477-row CSV (mapping step) | 839 / 835 | 138 / 294 |
| Import "Check file" on 477 rows | not measured | 178 / 322 |
| Scroll the table, 10 wheel steps | 656 / 2634 | 109 / 556 |
| 30 mouse moves over rows | not measured | 1 repaint / 110 |

Honest reading: drawers, dialogs, Import and table scrolling are 3 to 5 times faster. Typing in the search box is slower (about 120 ms per character against 60 ms) and opening a page is not clearly different, because every repaint now redraws the whole surface. A function-level profile (Chrome profiler, names kept) showed no single hot spot: time is spread over tiny-skia drawing, plus about 20 ms per frame to copy the whole pixel buffer to the canvas.
- Import preview: the code already shows only the first sample row and the first 10 issues, so no change was needed. 477 rows check in about 0.2 s.
- Not done: a smarter fix that keeps partial redraws except when a drawer or dialog is open (would bring typing back to about 60 ms). `wasm-opt` is not installed here, so the `-O3` step and its effect were not run or measured. The shadow change alone was not measured on its own.

### Tested in a real browser (Playwright, screenshots read)
Login form: typing, Tab, Shift+Tab, Show/Hide, select all + copy (clipboard read back), cut, paste. Add person drawer: typing, Tab order through four fields, paste into a field, Escape. Filter drawer and Import dialog: Escape. Backdrop click. Settings Profile: Tab order through five fields, Show/Hide on both password fields, hidden again after a tab switch. Scripts: `scripts/test_input.py`, `scripts/perf.py`, `scripts/seed_bulk.py` (521 people and a 477-row CSV).

### Not verified
Mac (Cmd+C/V) and other browsers than Chrome; Chrome asks the user for clipboard permission on paste outside the test harness (the test pre-granted it; if refused, paste uses the last text copied inside the app); Enter submitting the record drawers; the secret field in the integration Connect dialog (built with the same helper, not opened); Show/Hide on Create company and Accept invite (same code as Sign in, not opened); Tab order in every dialog and drawer (checked in four screens only); the 768 and 390 px layouts after the shadow change; the touch keyboard.


## Follow-up: typing speed, wasm-opt, and the unverified items

### Real cause of the broken drawer and dialog drawing
It was the shadows, not the damage logic as such. A drawer or dialog shadow is drawn outside its quad, so the tiny-skia partial-redraw regions missed it and left dim or black pieces. With the shadows gone (all `Shadow` values are now `Shadow::default()`; a 1 px border stays) partial redraw draws correctly, so the "always redraw everything" patch of the last pass was removed.

### Typing, scrolling and other slow spots
Profile (Chrome profiler, function names kept) of typing: the largest cost was in `softbuffer`, which converts the pixel buffer for the canvas with nested iterators (about 40 ms per frame in wasm), then rectangle fills. Fixes, all in `vendor/` and added with `[patch.crates-io]`:
- `vendor/softbuffer`: the conversion is a plain loop into a pre-sized vector.
- `vendor/iced_tiny_skia`: small damage regions are drawn on their own; if there are more than 4 regions or they cover more than 30% of the window, one full redraw is used (drawing walks every item once per region, so a scrolled table with hundreds of regions was very slow).
- Phone width: the Actions column scrolls with the row again (the frozen column left the middle with no width at 390 px).
View rebuilding on every key press and very wide rows did not show up in the profile, so they were not changed.

### Measured (headless Chrome, software renderer, 521 people, 1440x900, median of 5 runs, release build)
"first" = median ms from the input event to the next repaint (`scripts/perf.py`). The older two columns come from the same script on those builds, 5 runs each. The last pass's single-run numbers are in the section above.

| Case | Last pass (full redraw), 5 runs | Now, wasm-opt -O3 | Now, no wasm-opt |
|---|---|---|---|
| Open People page | 99 | 30 | 46 |
| Type 6 characters in search | 132 | 33 | 30 |
| Open Add person drawer | 142 | 8 | 6 |
| Open Import dialog | 130 | 13 | 9 |
| Scroll table, 10 wheel steps | 98 | 49 | 75 |

Typing target (60 ms or better): met, about 33 ms. The "now, no wasm-opt" column was measured on the build just before the phone-table fix; the other columns are on their own builds. The numbers show the machine noise of about +-10 ms; the long-task counter reads 0 because frames are now under 50 ms.

### wasm-opt
Installed with `npm install -g binaryen` (wasm-opt 132). `scripts/build_wasm.sh` now stops with a clear message if it is missing (set `SKIP_WASM_OPT=1` to build without it) and prints sizes. `-O3` made the app bundle 7.42 MB to 6.04 MB (-19%) and the public bundle 6.38 MB to 5.23 MB (-18%). It did not make the code faster in these tests (the differences above are within noise); the gain is size. `wasm-opt` takes about 5 minutes here.

### Tested in a real browser (headless Chrome, screenshots read)
- Enter submits: task dialog (task created, "Saved.") and Add person drawer (person created, 522 records). Both test records were deleted afterwards.
- Show/Hide on Create company and Accept invite: works, and the field is hidden again after switching tab. Integration Connect dialog (email provider, API key): masked, Show/Hide works, typing works.
- Tab order, checked by typing a number into each field: Sign in, Create company, Accept invite, Settings Profile (with the password fields), Add person drawer, task dialog (selects are skipped, text fields in visual order), meeting drawer, template editor.
- Paste without clipboard permission (no permission granted): no freeze; the message "Paste is blocked. Allow clipboard access for this site in the browser..." appears and typing continues. The paste has a 1.5 s limit, so a permission prompt that is never answered cannot hang it.
- Layouts at 390 and 768 px after the shadow change: People page, Add person drawer, Filter drawer, task dialog at both widths; Import dialog at 390 px only. All fit; the People table at 390 px scrolls sideways again.
- Drawers and dialogs after typing, opening and closing, dropdown menus (drawer status list, Import column list), Import dialog (open, file chosen, column step, check), Filter drawer: drew correctly with partial redraw.

### Known issue found
Escape while a dropdown menu is open also closes the drawer or dialog behind it (the menu does not tell the app that it is open).

### Not verified
Mac (Cmd+C/V) and any browser other than Chrome; a real (not headless) Chrome permission prompt; Tab order in the Filter drawer, Add contacts dialog, sequence step form, domain checker and the Edit (not Add) drawers; Enter in the meeting drawer and template editor; Import dialog at 768 px; the speed on real hardware or with a GPU; the `-O3` effect on other machines.


## Batch 3 pass: speed check, and a correction

### Correction of the earlier tables
The drawer and Import numbers of the two earlier sections (for example "drawer 8 ms, Import 13 ms") were wrong. The test script clicked while the old page was still scrolled down, so the click missed and the number was only the button press feedback. With the page scrolled to the top first (fixed in `scripts/perf.py`, which now also reports "settled", the time of the last repaint) the real cost of opening the Add person drawer or the Import dialog is about 65 to 85 ms on the previous build as well. The typing, scrolling and page-open numbers were not affected.

### Measured now (headless Chrome, software renderer, 521 people, median of 5 runs, release bundle with wasm-opt)
| Case | Previous build (c1821f8) | This build |
|---|---|---|
| Open People page (first repaint / settled) | 40 / 96 | 59 / 107 |
| Type 6 characters in search | 30 | 33 |
| Scroll the table, 10 wheel steps (first repaint) | 50 | 37 |
| Open Add person drawer | 83 | 65 |
| Open Import dialog | 70 | 69 |
The page-open case varied from 30 to 59 ms between runs of the same build (the earlier run of this build gave 37), so +47% is noise, not a slowdown I could trace; every other case is equal or faster. The profile of the drawer showed no hot spot (time spread over software drawing).

### Tested in a real browser this pass
Escape with a dropdown open (first Escape closes only the menu, the second the drawer); the new table on People (sticky header, vertical and horizontal scrolling with header and name column in step, scrollbars visible, page does not scroll) at 1440 px, and at 390 px (columns reachable again); a record with very long name, company, job title and email (ellipsis, no overlap, Actions visible); import of a messy CSV through the API and the dialog (corrected values in boxes, "Was:" lines, multi-value boxes in the table); contract detail at 1440 px; all six batch pages at 1440 px dark and light, 390 px dark (Research, Campaigns, Schedule, Reports, Contracts), 768 px dark (screenshots taken, not opened).

### Not verified
Reference and app side by side were opened for All Campaigns and Contracts detail only (Schedule, Reports, Research, Competitors, Data Collections and the contract list were compared from my own screenshots and earlier notes, not opened next to the reference); 768 px screenshots of the batch pages were taken but not opened; Competitors and Data Collections tabs at any size; light mode of the contract detail; the table at 768 px; tables with filters from the new Research dropdowns beyond a visual look; Tab order, Enter and Escape on the Research and Contracts drawers (same code as the others, not clicked); tooltips for cut text (built, never hovered); the import preview with XLSX in the browser (XLSX is covered by a server test only); an import with more than 6 rows edited; Excel files with several sheets; the CLI import formatting (same server code, not run from the CLI). Settings at 390 px shows overlapping labels (found by accident, not part of this batch, not fixed).

## Batch 3 catch-up: speed of opening the People page (measured 2026-12-03)

Case: click People in the sidebar, 1440x900, 530 people in the database, fresh browser each run, 15 runs, release server and release bundle (LTO, wasm-opt), `scripts/perf_open.py`.

| Bundle | First repaint after click (median, range) | Last repaint (median, range) |
|---|---|---|
| This build, run 1 | 51 ms, 38 to 63 ms | 128 ms, 112 to 141 ms |
| This build, run 2 | 47 ms, 33 to 85 ms | 124 ms, 103 to 156 ms |
| Previous commit (c1821f8) | 46 ms, 36 to 75 ms | 151 ms, 141 to 180 ms |

Result: not slower. The first repaint is the same within noise (46 vs 47 to 51 ms); the last repaint is faster (about 125 ms vs 151 ms). The earlier "47% slower" reading came from a harness that timed a button press instead of the page open. Nothing was changed for speed.

## Final check (Batch 5): speed, 15 runs per case (2026-12-03)

Headless Chrome with a software renderer, 1440x900, 530 people, release server and release bundle with wasm-opt, `scripts/perf.py` with `RUNS=15`. "first" = median ms from the input event to the next repaint, with the range over the 15 runs. The previous build (commit 53f7e2e) was measured the same way on the same machine, one after the other.

| Case | Previous build, median (range) | This build, median (range) | Change |
|---|---|---|---|
| Open People page | 31 (16 to 55) | 39 (20 to 60) | +26%, ranges overlap |
| Type 6 characters in search | 37 (27 to 42) | 33 (20 to 41) | -11% |
| Open Add person drawer | 70 (43 to 89) | 78 (60 to 98) | +11% |
| Open Import dialog | 69 (41 to 87) | 79 (62 to 97) | +14% |
| Scroll the table, 10 steps | 42 (24 to 60) | 48 (33 to 63) | +14% |

The page-open case was above the 20% limit in this script, so it was measured again with a fresh browser for each run (`scripts/perf_open.py`, 15 runs): previous build 55 ms (42 to 80), this build 51 ms (34 to 85). Same within noise, so no cause was searched or fixed. The other four cases are inside 20%. The machine noise is large (the ranges are 40 ms wide), so differences of 10 to 15% are not meaningful.

## Final check: what was and was not run

- Keyboard and clipboard in a real Chromium: People search box (type, select all, copy, cut, paste, Tab), Settings Company Details (Tab, Shift+Tab across three inputs, select all, copy), New contract drawer (typing, Tab, Shift+Tab, Escape closed it). Copy, cut and paste go through the browser clipboard. Not verified: Safari, Firefox, Edge, any Mac or phone keyboard, and the system keyboard shortcuts with other layouts.
- Import and export from the command line: `reachai export people` as CSV and as XLSX (2 rows each), `reachai import people` check-only with the XLSX and with the 477-row CSV (477 new, 0 failed). The import and export dialogs in the app were not clicked through again in this pass; the test suite covers the server side of both.
- `cargo fmt` clean. `cargo clippy --workspace --all-targets`: no errors, about 25 warnings (6 useless conversions, 9 complex types, 2 many-argument functions and similar). They were not fixed in this pass.

## Final design pass (2026-12-04)

### Automatic comparison (`scripts/compare_all.py`, report in `docs/compare-report.md`)
- 244 pairs are defined (61 states x 4 views). 238 were captured and compared; 6 could not be captured and are listed with the reason in the report: the four Follow-ups tab states at 390 px (the tab bar is below the first screen and the click positions are not automated) and the New task and New contract drawers at 390 px (the reference opens a centered dialog whose button moves with the layout; not automated).
- Number = percent of pixels that changed after both images are blurred and reduced; the sidebar and top bar are left out. The reference has other demo rows (9 people against 529), so a floor of a few percent is normal.
- Before and after on the 166 pairs that exist in both the first run and the last: mean 10.2% to 8.7%, median 9.7% to 7.6%, worst 38.2% to 28.4%, pairs above 15%: 26 to 20. Some of the gain is capture fixes (the first run opened the wrong state for some Contracts tabs). The numbers stopped improving after the fifth run (8.81, 8.76, 8.72, 8.70, 8.71).
- Worst remaining: New contract drawer 1440 light 80.6 and New task drawer 1440 light 62.1 (the reference opens a centered dialog with more fields, ours is a right-hand drawer), People filter drawer 1440 light 68.6 (drawer width and position differ; same list of filters now), Domain Health 390 28.4 (the reference page has much more text), the Contracts tabs at 390 (20 to 24: escrow, withdrawals and history content that is not stored), Research 390 (the reference's prompt box and examples are not built).
- Opened and checked (side by side): every one of the 24 pairs above 15%, the top 10 pairs of the first run, and about 20 more pairs at 390 and 768. Opened in an earlier build of the same pass, not again after the last small fixes: the pairs listed in `docs/compare/opened.json`.
- The first 40 pair images (worst first) are in `docs/compare/top/`; all other images are regenerated by the script and are not committed.

### Bugs found with the comparison and fixed
Phone headers of table cards (reference wraps only when title and buttons do not fit), tab bars wrap on a phone, Meetings "Add Meeting" only on its first two tabs and top-aligned, Domain Health form stacks on a phone, call log table overlapped at 390 px, bold notes stack on a phone, badge text no longer wraps into two lines, People filter drawer had no Industry filter, Import / Export / Integration dialogs were unstyled default widgets (now the app's own), Settings Notifications and Integrations tables, sign-in form is the first thing on a phone, Tasks status chips wrap on a phone, tablet tables squeeze their middle columns, Schedule at 768 no longer starts with a cut-off Status column.

### Settings gaps built (existing settings and users API; tests in tests/tests/auth.rs)
Company text areas (multi-line editor, copy / paste / select all checked in a browser), Users Invitation column and Actions menu (resend invite, change role, switch off or on; resend is a new endpoint `POST /api/users/{id}/resend-invite`, needs Settings manage, the old code stops working), Notifications (ten events, In-app and Email, per person), Data Grid (density, row height, page size, People and Companies column list; applied), Profile start page (applied after sign-in), View Prompt / Edit prompt dialogs, Integrations Server connection card (real server address, signed-in person, status). Not built: Data Grid "wrap long text" and "default sorting" (fixed row heights keep the frozen columns in step), Profile picture (the app has no image support in tables or avatars), the reference's Permissions "All" column.

### Browser checks (real Chromium, headless)
Enter in the Add person drawer creates the record. Show / Hide on an Integrations secret field (masked, shown, masked again). Import: choose file, match columns with the corrected preview, check (2 new), import, summary "Import finished", records exist with corrected values (removed afterwards). Export: CSV and XLSX download from the dialog (the XLSX opens as a valid zip). Tooltip: hovering a long name and a long company shows the full text. Resend invite, role change, prompt save, notification save, data grid save and the People table with 48 px rows and a hidden Company column were checked in the browser as well. Not verified: other browsers, devices, Mac keyboards.

### Speed, 15 runs per case, 530 people, release server and release bundle with wasm-opt
`scripts/perf.py` (one browser, 15 rounds) and, for the cases that differed, `scripts/perf_case.py` (a fresh browser each run). Previous build = commit 292d94b.

| Case (first repaint, ms) | Previous: median (range) | This build: median (range) | Change |
|---|---|---|---|
| Open People page | 32 (16 to 75) | 31 (16 to 49) | -3% |
| Type 6 characters in search | 35 (15 to 40) | 33 (13 to 43) | -6% |
| Scroll the table, 10 steps | 46 (35 to 62) | 43 (24 to 65) | -7% |
| Open Add person drawer | 65 (47 to 95) | 76 (48 to 95) | +17% |
| Open Import dialog | 62 (43 to 109) | 80 (51 to 104) | +29% |

The Import dialog case was above 20%, so both cases were run again with a fresh browser each time: drawer 87 (77 to 99) against 86 (66 to 101), Import dialog 66 (59 to 89) against 76 (68 to 102), which is +15%. The Import dialog now draws its own styled buttons, a step bar and a longer text, which is a likely small cost; under the 20% limit, so nothing was changed. The last small changes (badges, one column weight) came after these measurements and do not touch these cases.

### Tests and checks
`cargo fmt` clean. `cargo clippy --workspace --all-targets`: no warnings. Four lints (type complexity, too many arguments) are allowed on purpose in `backend` and in the test harness, because query rows are plain tuples and a few provider calls take every field. `cargo test --workspace --no-fail-fast`: 66 passed, 0 failed (two new tests for resend invite and for the per-person settings).

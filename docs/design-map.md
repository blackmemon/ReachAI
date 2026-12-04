# Design map: one note per page, taken from the artifact "blackmemon ReachAI"

This file has two parts. Part 1 is the design note for every page, tab, drawer and dialog of the artifact. Part 2 is the checklist that compares this app with the artifact. Each page is built from its own note. No page copies another page's layout.

## Shared parts (the same on every page)

- Sidebar 260 px: black "blackmemon" logo block, uppercase group headings with chevron, 36 px items with icons, user at the bottom.
- Top bar 64 px: sidebar toggle, "ReachAI", search pill with the keyboard hint, an optional "Add ..." button, a vertical rule, sun/moon toggle, bell with red dot, avatar.
- Page head: breadcrumb (Dashboard > Group > Page), 24 px bold title, 14 px subtitle. The Dashboard has no breadcrumb.
- Colours, Geist font, 8 px radius buttons (36 px, small 32 px), 14 px radius cards, 22 px badges, 32 px avatars.
- "Disconnected" banner: left accent bar, a "Disconnected" badge, one sentence, a small outline "Connect" button on the right. Shown on pages that need a provider.
- Table rows end with an outline "Actions" button with a down arrow. Table header 36 px, rows 65 px.
- Badge colours: green = Active, Completed, Replied, Low, Connected; orange = Pending, In progress, Medium, Draft, Offer sent, Paused; red = High, Overdue, Missed, Failed; grey = everything else.

## Part 1. Page notes

### Dashboard
- Layout: no breadcrumb. Row of 4 stat cards (People, Emails, Conversations, Contracts) with a label, a big number and an icon tile on the right. Under it two list cards side by side: "Tasks" and "Follow-ups". Each has a "View all" link with an arrow in the header and up to 4 rows: name, small grey sub line, status badge on the right.
- No table, no filters, no buttons other than "View all".
- Different from the others: it is the only page made of cards, and the only page without a top-bar Add button.

### Tasks
- Layout: one card "Task manager" with small count chips under the title (Pending, In Progress, Completed, Overdue), a "New task" button on the right. Search box, then Export and Filter outline buttons on the right. Table: Task, Type, Contact, Assigned to, Priority (badge), Due, Status (badge), Company, Created by, Actions.
- Empty state in the table card. Dialogs: task form, reschedule, automation rule.
- Different: count chips in the header and two badge columns (priority and status).

### People
- Layout: breadcrumb, top bar "Add person". One card: title "People" with "N records" under it, Import and Add person buttons. Search box, Export and Filter buttons. Table with a select-all checkbox, avatar and underlined name, Company (link), Industry, Job Title, Phone Number, Email, Links, Website, Location, Status badge, Actions. First column frozen. Selection shows Export selected. Pager "Previous / Next".
- Filter opens as a right-side drawer "Filters" with value lists and chips. Add and edit open as a right drawer. Clicking a name opens the profile panel: header with avatar and tabs Overview, Emails, Calls, Conversations, Meetings, Follow-ups, Contracts, Activity.
- Dialogs: Import (CSV or XLSX), Export, delete confirm.

### Companies
- Same record-table family as People with its own columns (Company, Industry, Website, Location, Size, Status ...), square logo tiles instead of round avatars, its own record view and Import.

### Lists
- Layout: tabs (People lists, Companies lists). Card "Lists" with "New list". Table: Name (link), Type, Members, Shared, Updated, Actions.
- List detail: card with "Back to lists", chips (type, members, shared ...), Edit details and Share buttons; second card with the members table (search, Export, Filter, Add records, select-all, Actions). Dialogs: edit list, share, find records, CSV upload with steps, result, bulk add.

### Enrichment
- Layout: tabs (People, Companies). Card "Records with missing information". Table: Name, "Missing" chips (orange badges), Fields found, Edit button. No Add button.

### Emails
- Layout: no table card. One card split in two: left folder column (blue "Compose" button, Inbox, Starred, Sent, Scheduled, Drafts, Archive, Spam, Trash, Bounced with counts, Labels with coloured dots and an add-label field, People, Signatures button) and a right pane.
- Right pane list: bar with select-all checkbox, wide search, "Email setup" button; rows with checkbox, star, sender, subject with preview, date, hover actions (archive, delete). Reading view: bar with Back, Reply, Reply all, Forward, Archive, Spam, Mark unread, Delete, star; subject, sender row with avatar, labels row, body, attachments. Compose is a dialog.
- Empty state text: "Your inbox is empty."

### Templates
- Layout: card "Custom templates" with "N templates" under it, New template, search, Export, Filter. Table: Template (bold link), Category, Subject, Used in sequences, Updated, Status badge, Actions.
- Editor (own screen): Back and Save template; left card with form (name, category, status, subject, preview text, heading, message, variables chips, button text and link, sign-off, "Make it yours" brand fields); right side tabs Preview / HTML / Plain text / Usage with Desktop and Mobile toggle.

### Sequences
- Layout: two banners (email, AI calling). Card "Create a sequence with AI" (text box, example chips, "Create draft sequence"). Card "Sequences" with Bump templates, New sequence, search, Export, Filter. Table: Sequence, Steps, Enrolled, Active, Replied, Status badge, Reply rate, Actions (Open, Pause or Activate, delete icon).
- Detail: Back, name input, status badge, Pause or Activate; tabs Builder, Enrolled, Activity, Analytics, A/B tests, Rules. Builder is a vertical step timeline with dots, step cards (type, wait, subject) with Move up, Move down, Edit, Duplicate, Delete, and "Add a step" chips. Rules: two cards (Sending schedule, Stop rules). Step dialog.

### Domain Health
- Layout: tabs Checker and History. Checker: card with one domain input and "Check Domain Health", progress card with live log and "Stop scan", result cards (stat cards coloured), problem list, tests table, "Setup requirements" card. History: table with compare checkboxes; compare screen with change badges.

### Calls
- Layout: banners, optional incoming-call and live-call cards, tabs Calls list, AI agents, AI campaigns, Call log. Calls list: note line, Calling hours and Integrations buttons, search, Export, Filter, table with checkbox, contact name and "People record", company link, industry, job title, phone, email, assigned user, call type, call status badge, last called, next call, Actions. Agents: table with New agent. Campaigns: one card per campaign with progress bar and counts. Call log: filter chips and table (Contact, When, Direction, Type, Status, Duration, Outcome, Details/Open).

### Conversations
- Layout: top-right "Table view" toggle. Chat view: one card split in two. Left column: search with a "+" button, filter chips (All, Unread, Groups, Archived), Starred and Communities chips, New group, chat rows (avatar with online dot, name, date, last message, unread count, pin and archive icons). Right pane: "Select a conversation" empty state; open chat has header (avatar, name link, company, status badge), tools (Search, Pinned, Group info, Disappearing messages), message bubbles, composer. Table view: search, Export, Filter, table (Contact, Company, Channel, Status, Actions).

### Meetings
- Layout: Add Meeting button in the page head, banner, tabs Calendar, Meetings, Booking links, Inbound routing, Analytics, Integrations.
- Calendar: month grid (7 columns, weekday header, day cells with event chips, today circled) with Previous, Next, Today; right column: "No date selected" card and "Upcoming Meetings" list. Meetings tab: table with search/Export/Filter. Booking links: banner, two tables. Routing: rules and inbound table. Analytics: preset chips, stat cards, two tables. Integrations: feature table.

### Follow-ups
- Layout: banners, row of 8 KPI cards, tabs All Follow-ups, Sequences, Tasks, Automation Rules, Analytics. All: card with Add contacts, search, Export, Filter, table (Contact, Company, Sequence, Current step, Status, Next action, Engagement, Replied, Last activity, Actions), then a card "After meetings". Sequences tab and Automation Rules tab have their own tables (Emails sent, Reply rate; Delay, Times run). Analytics: sequence picker and step table.

### Contracts
- Layout: 8 KPI cards in a wrapping row, card "Contracts" with New contract, search, Export, Filter; table (Contract, Client, Person, Type, Status, Value, Start, End, Actions).
- Detail: "All contracts" back button, status badge, action buttons; a card with a step bar (Proposal, Offer, Active, Completed, Closed); tabs Overview, Work, Payments, Feedback, History; Overview is a two-column key/value grid; Work shows Milestones or Hours; Payments shows fees and withdrawals.

### Research
- Layout: tabs ReachAI, Competitors, Data Collections. ReachAI tab: "Research assistant" card with View Prompt, banner, text area, Research button, example chips; row of 4 stat cards (Companies, Contacts, Qualified, Average progress); results card with a segmented switch (Companies, Contacts, Lists), search, 4 dropdown filters, table with action icons. Competitors: same shape with Compare. Data Collections: stat cards and a collections table with Start, Stop, List buttons; a collection opens its own records table with "Back to collections".

### All Campaigns / Schedule / Reports
- Record-table family: card with title, search, Export, Filter and table; own columns. Reports shows saved reports.

### Settings
- Layout: left tab list (Company Details, Users, AI Assistant, AI Usage, Roles, Permissions, Profile, Notifications, Data Grid, Help & Support, Integrations) and a main column of cards. Each tab has its own layout:
  - Company Details: card with a two-column form grid, Save and Discard buttons.
  - Users: table (Name, Email, Role, Status, Invitation, Actions), Add user dialog.
  - AI Assistant: AI provider card, AI response settings (model, tone, length, token limit), Default system prompt card with View Prompt and Edit prompt, capabilities table. Prompt dialogs.
  - AI Usage: totals, limit, usage over time, by model, by feature, recent requests tables.
  - Roles: table with Create role; Permissions: matrix of areas by actions.
  - Profile: photo, name, email, phone, job title, Save; preferences; password.
  - Notifications: table of events with In-app and Email toggles.
  - Data Grid: table display settings and column show/order tables.
  - Help & Support: help links, FAQ, contact form.
  - Integrations: Server connection card, then "Integrations" card with its own table (Integration, Status, Provider, Details, Action) and Connect, Disconnect, Configure dialogs.

### Help
- One card "Help" with accordion questions (chevron, answer when open).

### Drawers and dialogs
- Right drawer (480 px): add and edit record, 64 px title bar, form, footer with Cancel and Create.
- Filter drawer: "Filters", one block per column with search and value chips.
- Profile panel for People/Companies.
- Modal dialogs (centre, scrim): export, import, integration connect, delete confirm, list dialogs, task dialogs, contract dialogs, settings dialogs.

## Part 2. Comparison checklist (fresh run, Dec 2026)

Reference screenshots: `docs/design-referrence/shots/<page>.png`. App screenshots: `docs/design-referrence/shots/app-<page>.png` (1440x900). 768 and 390 px were checked only for People, Meetings and the login page.

| Page | Reference screenshot | Status | What changed / what still differs |
|---|---|---|---|
| Dashboard | dashboard.png, app-dashboard.png (+ -dark, -768, -390) | done | Stat cards and mini lists match. Task rows now show the task type as the sub-line, like the reference. 390 px: badges no longer squeezed. 1-3 px offsets inside cards remain. |
| People | people.png, app-people.png, app-people-profile.png, app-people-filter.png, people-profile.png (reference) | done | Table matches. New: right-side profile panel (avatar, status badge, Edit, Close, 8 tabs, Overview grid with missing-fields note and Enrichment line). Websites show without https://. Filter drawer now one value list per column. Emails, Calls, Conversations, Meetings, Follow-ups, Contracts, Activity tabs only link to their page (no per-person data link). Associated lists not built (no membership data). |
| Companies | companies.png, app-companies.png | done | Same table changes as People (scheme-less websites, per-column filter drawer). Companies still open the edit drawer, not a profile panel (not built). |
| Tasks | tasks.png, app-tasks.png, app-tasks-new.png, app-tasks-filter.png | done | Display labels: Open shows Pending, In progress shows In Progress, Done shows Completed; Open/In progress tasks past due show Overdue (red). Due shows as Dec 3. Count chips Pending / In Progress / Completed / Overdue with live counts and Overdue filter. New/Edit task is now a centred two-column dialog. Stored values unchanged. The table scrolls sideways with real data (long company and name values); reference test data was shorter. Not built: Due time, Reminder, Notes (no fields). |
| Lists | lists.png, app-lists.png, app-lists-detail.png | done | List table and tabs match. Detail now has the members card (empty state: member records are not stored). Share and Find records / CSV upload not built (no data). |
| Enrichment | enrichment.png, app-enrichment.png | done | Matches (tabs, Missing field chips, Fields found, Edit). Edit opens the record drawer. |
| Templates | templates.png, templates-editor.png, app-templates(-dark).png, app-templates-editor-dark.png | partly | List matches (singular "1 step", banner gap 12 px). New: editor screen (Back, title, Save template; form card with name, category, status, subject; tabs Preview / HTML / Plain text / Usage). Not built, no data: preview text, heading, message body, variable chips, button, sign-off, brand fields, Desktop/Mobile toggle, real HTML and plain-text views. |
| Sequences | sequences.png, sequences-detail*.png, app-sequences(-dark).png, app-sequences-detail-dark.png | partly | List now has the Create-with-AI card (layout and text only, no input or button) and 12 px gaps. Detail: banners, compact step cards (name, Automatic badge, Day N, up/down, Edit opens the inline form, Duplicate, delete, subject line, provider note), 6 tabs (Builder, Enrollment, Activity, Analytics, A/B tests, Rules and schedule). Analytics shows the counts stored on the sequence. Not built: AI draft creation, activity log, A/B tests, time-zone preview, working Pause/Activate (the list buttons still open the sequence), rename input. |
| Campaigns, Schedule, Reports | ref-campaigns/schedule/reports-*, app-*-* | partly | Dates (Nov 10), times (9:00 AM) and status words (Running, Scheduled, Ready) match the reference rows. Opened as pairs: Reports light 1440, Campaigns light 1440 and 768 (list), Schedule dark 768 and dark 390. At 768 the Schedule table is wider than the screen: the Status column starts cut off at the right edge until you scroll sideways (the reference fits). Header button is now top-aligned like the reference. |
| Domain Health | domain-health-*.png, app-domains-checker-dark.png | partly | Three tabs like the reference: Checker (domain input and Check Domain Health button: adds the domain and runs the real SPF/DKIM/DMARC lookup, result shown as a notice), History (empty: no scan history stored), Domains (the table). Not built: SMTP and blacklist tests, live scan log, scan history, compare. |
| Meetings | meetings-*.png, meetings-add.png, app-meetings-*-dark.png | partly | Calendar matches. Add Meeting drawer uses the reference layout (Meeting; With + Date; Time + Length; Status; Create meeting). Tabs built: Meetings (table), Booking links, Inbound routing (layouts with empty states), Analytics (counts from the meetings loaded, by team member), Integrations (feature table with live Connected / Not connected). Not built: booking links, routing rules and inbound requests, rescheduled count, date presets, weekly trend, date/time pickers. |
| Follow-ups | follow-ups-*.png, follow-ups-add-contacts.png, app-followups(-dark).png, app-followups-add-dark.png | partly | KPI cards and table match. Add contacts is now a dialog (choose a sequence, find and tick contacts, Add to sequence calls the real enroll API). Tabs: All, Sequences and Tasks show their own tables; Automation Rules and Analytics are layouts with empty states. Not built: automation rules, per-step analytics, the After meetings card. |
| Contracts | ref-contracts-*, app-contracts-* (dark, light, 1440, 768/820, 390) | partly | List, detail header, eight step pills (wrap into lines on tablet and phone), six tabs, Overview grid (4 columns desktop, 3 tablet, 1 phone), Milestones table with totals and payment banner, Payments (gross / paid / not paid yet), Delete contract. Reference payment cards, escrow and review columns, payment terms, service fee, description, terms, Work diary, Feedback and Activity content: not built, no data. Opened as pairs: list 1440 dark/light and 390 dark, detail 1440 light, 768 light and 390 dark, milestones 768 dark. Not every tab at every size was opened. |
| Research | ref-research-*, ref-research-competitors-*, ref-research-data-* (1440, 820, 390), app-research*-* | partly | ReachAI tab: assistant card, four stat cards, results card with the Companies / Contacts / Lists switch and four filters inside it. Competitors and Data Collections follow the same structure. Opened as pairs: ReachAI light 1440 and 768, Competitors dark 390 (the app capture showed the wrong tab, fixed in the script and recaptured, not opened again), Data Collections not opened in this pass. Not built, no backend: prompt box, example chips, View Prompt, Research button, Compare, Updates this week, Start / Stop buttons. The demo rows differ from the reference rows (3 companies, 0 contacts, against 8 and 9). |
| Emails | emails.png, app-emails.png, app-emails-sent.png | partly | Folders now follow the reference (Inbox, Starred / Flagged, Sent, Scheduled, Drafts, Archive, Spam / Junk, Trash / Bin, Bounced, People), folder title row, wide search, empty-state text. Sent = Sent + Replied, Drafts = Draft, Bounced = Failed; the rest are empty. Phone width: folders become a chip row (app-emails-390.png). Labels, folder counts, select-all, stars and Signatures are not built. |
| Calls | calls-calls-list.png, app-calls.png, app-calls-ai-agents.png | partly | Four tabs like the reference (Calls list, AI agents, AI campaigns, Call log). AI agents and AI campaigns are empty-state cards without New buttons (no data). The Calls list still shows call records with outcome chips; the reference shows a people-with-phone table. |
| Conversations | conversations.png, app-conversations.png | partly | Email banner added, pill filter chips (channel). Reference chips (Unread, Groups, Starred, Communities), message previews, unread counts, pin/archive icons are not built. |
| Settings | ref-settings-*, app-settings-* (11 tabs), docs/compare/pairs/settings-*__* | partly | All eleven tabs are compared automatically (docs/compare-report.md). Built since the last pass, all stored with the existing settings API or the users API: multi-line text areas for the company details; Users with Invitation column and a per-person Actions menu (resend invite = new code and the old one stops working, change role, switch off or on; needs Settings manage); Notifications with the reference's ten events and In-app / Email switches per person; Data Grid with density, row height, page size and a show / hide / reorder list for People and Companies columns, applied to the tables; Profile start page (applied after sign-in); AI Assistant View Prompt / Edit prompt dialogs; Integrations Server connection card (server address, signed-in person, status: real values). Still different: Data Grid has no wrap option and no default sorting (the tables use fixed row heights that keep the frozen columns in step, so wrapping cannot work); Profile has no picture upload (no avatar image support in the app); the reference's Permissions tab has one role at a time with an All column (ours picks a role but has no All column); Integrations in the reference starts with a sign-in card for a server that this app does not need. |
| Help | ref-help-*, app-help-*, docs/compare/pairs/help__* | partly | Same layout as the reference. The app adds five practical questions after the reference's five (the reference has only five). |

Not done: drawers, dialogs and detail views were not compared screenshot by screenshot; 768/390 widths were not checked on every page.

Tests: `cargo test --workspace` against a non-superuser database: all test binaries pass.


## Run notes (this pass)

- Browser used: headless Playwright (Python, Chromium) from the shell, `scripts/shoot_all.py` and `scripts/shoot_app.py`. The Playwright MCP server failed to connect (timed out after 30 s) and the VS Code browser was not tried because the shell script worked first time.
- Reference screenshots: the 86 files already in `shots/` were reused, not re-captured. The reference path in the task (`/var/home/memon/...`) does not exist on this Windows machine; the file is `docs/design-referrence/ReachAI.html`.
- demo user (local only): `demo@example.com` / `demo-pass-12345` (company "Demo Co"; the scripts read this line). Seed: `python scripts/seed_demo.py` (safe to run twice, checked).
- Local database: the PostgreSQL on port 5432 needs a password that is not in the repo, so a private throwaway cluster was started on port 5433 (`reachai` role, databases `reachai` and `reachai_test`). Nothing was changed in the existing server.
- Pages re-checked with screenshots this pass: Dashboard, Emails (dark, light, 390 px, Sent folder), Calls (list, AI agents), Conversations, Contracts, Tasks, Research (compared only). Other pages were not re-compared in this pass: see the status column above, it is carried over from the earlier pass and is not re-verified.

## Decisions

- Emails opens on the Inbox folder, which is empty, as in the reference. Saved emails are under Sent, Scheduled, Drafts and Bounced.
- Missing features are shown as empty states with no action button, never as working-looking controls.
- Status names (Open / In progress / Done) stay as in the database; tests depend on them.
- Demo dates are stored as text (tasks "Due" shows 2026-12-07, the reference shows "Dec 3"); this is a data format difference, not changed.

## Not built, no data

- Emails: labels and the add-label field, folder counts, stars, select-all and bulk actions, signatures, received mail (Inbox, Archive, Spam, Trash have no source).
- Calls: AI agents (New agent), AI campaigns (New campaign), calling hours, call type / call status / last called / next call columns, a people-with-phone Calls list, live and incoming call cards.
- Conversations: message threads, previews, unread counts, pin, archive, groups, communities, starred messages, disappearing messages.
- Contracts: Total contract value, Earnings (net), Pending payments, Released payments cards; Work and Payments detail tabs beyond milestones.
- Sequences: "Create a sequence with AI" card, A/B tests tab, Analytics tab.
- Domain Health: Checker and History tabs, compare view.
- Research: Research assistant card (View Prompt, prompt box, Research button, example chips), Companies/Contacts/Lists switch with dropdown filters.
- Meetings: Booking links, Inbound routing, Analytics, Integrations tabs; Follow-ups: Automation Rules and Analytics tabs; Templates: body editor and preview.
- Not compared one by one in this pass: Settings tabs, drawers, dialogs, 768/390 px on all pages except Emails, Calls (768), Conversations (768), Dashboard, People, Tasks, Meetings, Follow-ups.


## Batch 1 notes (Dashboard, Tasks, People, Companies, Lists, Enrichment)

- Screenshots: light is the default for `scripts/shoot_all.py` (all 21 pages incl. Campaigns, Schedule, Reports, Settings, Help); `DARK=1` adds `-dark`; widths 768 and 390 add `-768` / `-390`. At 768 and 390 the sidebar is a menu, so those shots are dark (the theme button is not reachable by the script). Settings tabs are not yet scripted (Batch 4).
- Reference screenshots are dark only; light was checked for layout, not compared pixel by pixel.
- Shared changes made in this batch: table card title spacing and bottom padding, scheme-less website display, phone layout of the table header (search fills the row, chips scroll), per-column filter drawer, orange Offer sent badge from the earlier pass.
- Decisions: Pending count includes overdue tasks (it counts stored Open); Companies keep the edit drawer; People profile tabs other than Overview point to their page instead of showing partial data; the old Column/Condition/Value builder stays under "Advanced condition" so no filter operator is lost.
- Not built, no data (added): Tasks Due time / Reminder / Notes; People associated lists, per-person emails/calls/meetings/etc.; Companies profile panel; Lists Share, Find records, CSV upload into a list, real member rows.


## Batch 2 notes (Templates, Sequences, Domain Health, Meetings, Follow-ups)

- Fixed first: record tables keep the Actions column frozen on the right edge (always visible at 1440 px), like the frozen name column. On phone width the sequence list shows one Actions button.
- `scripts/shoot_ref.py` captures any state of the reference artifact (serve it with `python -m http.server 8099` in docs/design-referrence). Reference captures added: templates-editor, sequences-detail (and tabs), meetings-add, follow-ups-add-contacts, follow-ups-sequences.
- Shared changes: gap between banners and content is 12 px (reference), simple grid tables (header 12 px) used by the empty-state tabs, per-resource layout in the record drawer (Meetings), centred dialog for Add contacts.
- Decisions: Templates and Meetings tabs without stored data show headers plus an empty-state line, never a button that does nothing. The Domain Health checker creates the domain record, then checks it, so a result is always tied to a saved domain. Pause/Activate on the sequence list is unchanged from before (opens the sequence): no status-change call was added.
- Commits: pages were worked on together because they share the table, drawer and dialog code, so this batch is one commit (Batch 2) instead of one per page.
- Not built, no data (added): see the rows above. 768 px was checked through the same screenshots as 390 px for these pages; only the 390 px images of Sequences, Meetings and Domain Health were opened and looked at.


## Batch 3 notes (Contracts, Research, Competitors, All Campaigns, Schedule, Reports) and the application-wide changes

### Shared table (every record table: People, Companies, Tasks, Lists, Templates, Sequences, Domains, Meetings list, Follow-ups, Contracts, Research, Campaigns, Schedule, Reports and so on)
- Header row is fixed; the body scrolls up and down on its own (height follows the window); the middle part has its own horizontal and vertical scrollbars that stay at the bottom and side of the table; the frozen name column, the frozen Actions column and the header follow it. The page itself no longer scrolls on table pages, so the wheel over the table cannot move the page. On pages with banners or cards above the table the page can still scroll, and a wheel at the end of the table can then pass to the page.
- Long text is cut with an ellipsis inside its own column and the full text shows as a tooltip; names are cut the same way. Several values in one cell (separated by `;` or `|`) show as separate boxes, with "+N" when they do not fit.
- Technical notes: a horizontal scroller inside a vertical one draws nothing with the software renderer, so the four scrollers are not nested and are kept in step by messages. Dividers inside the scrolling middle must have a fixed width (a "fill" width drew nothing).
- Escape closes a dropdown first, then the dialog or drawer. A dropdown closes by resetting its widget state (the list is wrapped differently on the next view).

### Import (People and Companies, CSV and XLSX; also the command line, because it is done on the server)
- Automatic formatting before saving: names, company, industry, job title and location in proper case (acronyms such as IT, USA, CEO, VP and state codes stay in capitals; small words such as "of" stay lower case in company, industry and job title); email in lower case; website and links: scheme and host in lower case, the path is kept; spaces at both ends removed; empty cells stay empty. Cells with several values (`;`, `|`, line break) are formatted value by value and saved as "A; B; C". A comma never separates values.
- Import dialog: after choosing a file (and after each column change) a preview of the first 6 rows shows the corrected values, each value in its own editable box and a "Was:" line. Edited boxes are sent as overrides with Check file and Import now and win over the automatic formatting.
- Server: `format_cell` in `backend/src/importer.rs`; `POST /api/imports/{job}/preview`; `overrides` in the check and run bodies. Unit tests and two integration tests (CSV and XLSX) cover it.
- Not built: editing rows beyond the first 6 in the preview; adding or removing a value box; splitting a name cell into several people.


## Batch 3 catch-up notes

- Comparison method: `scripts/shoot_ref_set.py` (reference, dark and light, desktop 1440, tablet 820 and phone 390 frames), `scripts/shoot_states.py` (app, same states, 1440 / 768 / 390, dark and light) and `scripts/pair.py` (reference left, app right). The reference serves tablet at 820 px, so 768 px of the app was compared with 820 px of the reference only by eye.
- Demo data for Contracts, Campaigns, Schedule and Reports now uses the reference's own rows (see `scripts/seed_demo.py`) so the screenshots compare like with like.
- Settings at 390 px: the tab list is one scrolling row above the form, forms are one column, and table-like blocks (Users, Roles, usage, permissions, add user) keep a minimum width and scroll sideways instead of overlapping. Checked on 10 of 11 tabs (Integrations was not reached by the capture).
- Tooltip for cut text: shown for cells and for names (company cell hovered in the browser; the name tooltip was added last and not hovered).
- Escape, Tab and Enter: New contract drawer (Tab order skips the dropdowns, Escape closes) checked in the browser.


## Batch 3 catch-up, Batch 4 (Settings, Help) and Batch 5 (final check): notes

- Capture tools: `scripts/shoot_ref_set.py` (reference, three frames 1440 / 820 / 390, dark and light), `scripts/shoot_states.py` (app pages and Contracts tabs), `scripts/shoot_settings.py` (all 11 Settings tabs, 1440 / 768 / 390, dark and light), `scripts/pair.py` (reference left, app right; for 768 it picks the reference's 820 frame). The app's light mode is now set through `localStorage theme=light` (before, the 768 and 390 "light" shots were really dark).
- The reference's narrow frames only reacted after the menu was opened; the script now does that for every page.
- Roles checked with a real Viewer user (created, tested, deleted): the Viewer can read People and Contracts, gets 403 for creating records, Users, Roles, Integrations and Settings changes, and the People page shows no Add or Import button. Found and fixed: a role without Settings access opened Settings on the Company Details tab; it now starts on its first allowed tab.
- Fixed while checking every page at 390 and 768: provider banners (badge, text and Connect now stack on a phone; Connect opens Settings, Integrations), Add Meeting button over the subtitle, Calls filter chips over the Log call button at 768, Integrations table cut off, Users table overlapping.
- Settings tab values no longer carry over between tabs (saving Profile used to include Company keys).
- Opening `/app/` in a browser without a session now goes to the sign-in page (before: a raw JSON error). API and file requests still get 401.
- Data Grid page size is applied to the tables after login and after saving.
- Not built, no data: see the list in the final report of this pass (payment cards and escrow, work diary, feedback, activity, research prompt, invitations column, notification events, table density).


## Final design pass (comparison tool, bug fixes, Settings gaps)

- `scripts/compare_all.py` captures reference and app for every state in this file (pages, tabs, Contracts tabs, Settings tabs, drawers and dialogs) at 1440 light, 1440 dark, 768 (820 in the reference) and 390, and writes one side-by-side image per pair, a difference image, a number (percent of pixels that changed after both images are blurred and reduced; the sidebar and top bar are left out) and `docs/compare-report.md`. The rule in that report for "done": every pair captured and every pair above 15% opened and checked.
- Differences the tool cannot remove because the data differs: the reference has other demo rows (9 people against 529, other tasks and contracts); text that only differs in wording does not count much after blurring, but different row counts and card heights do.
- Found by the tool and fixed: phone card headers (buttons wrap only when title and buttons do not fit, search on its own line), Meetings button only on its first two tabs and top-aligned, tab bars wrap on a phone, Domain Health form stacks on a phone, call log table and notes no longer overlap at 390, Import and Export and Integration dialogs now use the app's own widgets (they were default iced widgets), the People filter drawer lists the same columns as the table, completed contract steps have a teal border.
- Not built (reference shows more than we have data or backend for): the reference's centered New contract dialog (payment terms, milestones at creation, description, terms), Competitor / Research prompt boxes, the reference's calls banners and extra lists, the contract tabs' escrow data. These keep several pairs above 15%.

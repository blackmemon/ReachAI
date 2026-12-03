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
| Dashboard | dashboard.png | done | Stat cards 100 px, mini lists with View all, shared shell sizes. |
| People | people.png | done | Frozen name column, link columns, Industry column, Import/Add/Export/Filter row. Profile panel not built. |
| Companies | companies.png | done | Reference column order, square tiles. |
| Tasks | tasks.png | done (layout) | Chips, columns, tight layout. Status names stay Open/Done (tests depend on them). |
| Lists | lists.png | done (layout) | People/Company lists pill, description sub-line. |
| Enrichment | enrichment.png | done (layout) | Tabs, custom columns, Edit action. |
| Templates | templates.png | done (layout) | Banner, sub text, "used in steps" suffix. |
| Sequences | sequences.png | partly | List matches. AI card, A/B tests, Analytics tab not built. |
| Campaigns, Schedule, Reports | own shots | done (layout) | Square tiles, note sub-line, Add button in top bar. |
| Domain Health | domains.png | partly | List matches. Checker and History tabs not built. |
| Meetings | meetings-calendar.png | partly | Sunday-first grid, month header, chips, side cards, Add Meeting in header, 6 tabs. Booking links, Routing, Analytics, Integrations are placeholders. Narrow layout of the grid is still cramped at 390 px. |
| Follow-ups | follow-ups-all-follow-ups.png | partly | 8 KPI cards, two banners, 5 tabs, table. Automation Rules and Analytics are placeholders. |
| Contracts | contracts.png | partly | 7 compact KPI cards, table. Offer sent badge is now orange. Money KPI cards and detail tabs not built. |
| Research | research-reachai.png | partly | Tab pill fixed. Research assistant box, View Prompt and Compare not built; KPI cards differ in content. |
| Emails | emails.png, app-emails.png, app-emails-sent.png | partly | Folders now follow the reference (Inbox, Starred / Flagged, Sent, Scheduled, Drafts, Archive, Spam / Junk, Trash / Bin, Bounced, People), folder title row, wide search, empty-state text. Sent = Sent + Replied, Drafts = Draft, Bounced = Failed; the rest are empty. Phone width: folders become a chip row (app-emails-390.png). Labels, folder counts, select-all, stars and Signatures are not built. |
| Calls | calls-calls-list.png, app-calls.png, app-calls-ai-agents.png | partly | Four tabs like the reference (Calls list, AI agents, AI campaigns, Call log). AI agents and AI campaigns are empty-state cards without New buttons (no data). The Calls list still shows call records with outcome chips; the reference shows a people-with-phone table. |
| Conversations | conversations.png, app-conversations.png | partly | Email banner added, pill filter chips (channel). Reference chips (Unread, Groups, Starred, Communities), message previews, unread counts, pin/archive icons are not built. |
| Settings | settings.png | partly | Side nav sized to 32 px items. Company Details form fields differ (reference has description, products, audience, size, model, markets). Other tabs not compared one by one. |
| Help | help.png | not rechecked | |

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

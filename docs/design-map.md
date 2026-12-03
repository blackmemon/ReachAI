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

## Part 2. Comparison checklist

How it was checked: each page of this app was opened in a browser at 1440 px (light and dark) and compared with the same page of the artifact; the narrow layout was checked on the Dashboard at 600 px. "Matches" means the layout (structure, order of parts, controls) is the same as the page note. "Partly" means the layout is the same but some content cannot be shown because this version stores no such data. Nothing was faked to close a gap.

| Page | Matches | What differs |
|---|---|---|
| Dashboard | Yes | Shows People, Emails, Conversations, Contracts and the Tasks and Follow-ups lists. No breadcrumb. |
| Tasks | Partly | Count chips work as filters. The artifact also has Type, Contact, Company and Created by columns, and a reschedule dialog and automation rules; this version stores only Task, Due, Owner, Priority, Status. Status names are Open, In progress, Done (not Pending, Completed, Overdue). |
| People | Partly | Table, Actions column, Filter drawer, Import, Export, add/edit drawer match. The profile panel with tabs (Emails, Calls, Meetings, ...) is not built: a record opens in the edit drawer with its actions. |
| Companies | Partly | Same as People, with square logo tiles. Same profile-panel gap. |
| Lists | Partly | Tabs are quick filters (All, People lists, Companies lists). List detail shows the details only; adding members, sharing and CSV upload to a list are not built (no such data). |
| Enrichment | Partly | Own row layout with Edit. The "Missing" chips are not shown because the app does not store which fields are missing. |
| Emails | Partly | Folder column, list, search, reading pane and Compose match. Folders are the real statuses (Draft, Scheduled, Sent, Replied, Failed). Star, labels, attachments, reply/forward, bounced and spam folders are not built. |
| Templates | Partly | List card matches. The template editor with Preview, HTML and Plain text is not built: a template here stores only name, category, usage, date and status (no subject or body). |
| Sequences | Partly | Banners, list with count, detail with Builder (step timeline), Enrolled and Rules tabs match. "Create a sequence with AI", A/B tests, Analytics tab and Activity tab are not built. |
| Domain Health | Partly | List with counts. The live domain scan, progress log, history compare are not built (the app checks SPF, DKIM and DMARC from the record's Check action). |
| Calls | Partly | Banners, tabs Calls list and Call log match. AI agents, AI campaigns, incoming/live call cards are not built. |
| Conversations | Partly | Chat-style split view and Table view toggle match. The message thread, pin, group, disappearing messages and communities are not built (no message data). |
| Meetings | Partly | Add Meeting, banners, Calendar month grid with Previous/Today/Next, day panel, Upcoming list and Meetings table match. Booking links, Inbound routing, Analytics and Integrations tabs are not built. |
| Follow-ups | Partly | Banner, 4 KPI cards (the artifact has 8), tabs, table with quick filters match. Automation Rules, Analytics, "After meetings" card are not built. |
| Contracts | Partly | KPI cards (4 of 8), list, detail with step bar, Overview and Payments (milestones with provider payment pages) match. Work tab (hours), Feedback and History tabs are not built. |
| Research | Partly | Tabs, KPI cards and result tables match. The research assistant text box, View Prompt and Compare are not built. |
| All Campaigns, Schedule, Reports | Yes | Record-table layout, own columns. |
| Settings: Company Details | Yes | Two-column form with Save and Discard. |
| Settings: Users | Yes | Table with avatar, role, status, Switch off/on and an Add user card. |
| Settings: AI Assistant | Yes | Provider card, response settings, default system prompt card with Save and Reset, chat card. The capabilities table is not built. |
| Settings: AI Usage | Partly | Token cards and recent requests table. Usage by model and by feature are not built. |
| Settings: Roles | Yes | Table with Create role. |
| Settings: Permissions | Yes | One matrix card per role. |
| Settings: Profile, Notifications, Data Grid, Help & Support | Partly | Profile (with password change), Notifications (checkbox list) and form cards match in layout. Photo upload and the Data Grid column tables are not built. |
| Settings: Integrations | Yes | Table (Integration, Status, Provider, Details, Action) with Connect, Test, Reconnect, Configure, Disconnect dialogs. |
| Help | Yes | Accordion of questions. |
| Shared parts (sidebar, top bar, colours, fonts, buttons, badges, drawers) | Yes | Same on every page. |

Every "No" found during the check was fixed (table header alignment, name column width, missing icons, duplicate Add meeting button, plain-looking Settings and sequence step screens). The remaining "Partly" rows are gaps in stored data or backend features, which this frontend-only change could not add.

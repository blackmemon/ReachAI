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

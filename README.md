# ReachAI

ReachAI finds leads, keeps your contacts and companies, and tracks emails, calls, meetings, follow-ups, sequences, tasks, contracts and research in one place. This repository holds the server, the database, the command line tool and the screen app.

Read `docs/honest-status.md` first. It says what is finished, what was tested and what was not.

## What is in the box

| Folder | What it holds |
|---|---|
| `shared/` | Page and column tables, roles, integration tables. Used by every part. |
| `database/` | PostgreSQL migrations and the connection code. |
| `backend/` | Business rules: sign in, records, import, export, integrations, settings. |
| `query_engine/` | The one engine for search, filters, sorting and paging. |
| `gateway/` | The web server (`reachai-server`). |
| `cli/` | The command line tool (`reachai`). |
| `frontend/` | The screen app written with Iced (for the browser, as WebAssembly). |
| `configs/` | Reads settings from environment variables. |
| `tests/` | Automated tests. They start a real server and a real PostgreSQL. |

## Install

You need Rust (stable) and a running, reachable PostgreSQL 14 or newer server with the `pg_trgm` extension (it comes with PostgreSQL). `createdb` below connects to that server; it does not start PostgreSQL. If you use Fedora Toolbx, manage the PostgreSQL service from a host terminal, not from inside the toolbox (which has no host system bus).

1. Make an empty database: `createdb reachai`
2. Make a master key (32 random bytes as 64 hex characters): run `openssl rand -hex 32` and save its 64-character output somewhere safe. It should contain only `0-9` and `a-f`; do not use `openssl rand 32`, which outputs binary data. Reuse this same key every time you start the server.
3. Set the settings:

```
export REACHAI_DATABASE_URL=postgres://user:password@localhost/reachai
export REACHAI_MASTER_KEY='paste the saved 64-character key here'
export REACHAI_BASE_URL=http://127.0.0.1:8080
export REACHAI_LISTEN=127.0.0.1:8080
export REACHAI_SECURE_COOKIES=false      # only for plain http on your own computer
```

Replace the example database credentials and paste the exact output from step 2 in place of the master-key text; do not type the placeholder literally.

4. In the same terminal where you exported the settings, build and start: `cargo run --release -p gateway` (the database tables are created on start). If you start `target/release/reachai-server` directly, export the settings in that terminal first too.
5. Build the screen app for the browser: `scripts/build_wasm.sh dist`, then start the server with `REACHAI_STATIC_DIR=$PWD/dist`.
   It needs a Rust toolchain that has the `wasm32-unknown-unknown` standard library (`rustup target add wasm32-unknown-unknown`) and `wasm-bindgen-cli` of the same version as in `Cargo.lock` (`cargo install wasm-bindgen-cli --version <version>`). `wasm-opt` and `brotli` are used if they are installed.
6. Open `http://127.0.0.1:8080/`. The public page opens first. After you sign in, the app opens at `/app/`.

A copy of the settings is in `.env.example`.

Keep the master key safe. It protects every saved provider key. If you lose it, the saved keys cannot be read and each provider must be connected again.

All settings: `REACHAI_DATABASE_URL`, `REACHAI_MASTER_KEY`, `REACHAI_LISTEN`, `REACHAI_BASE_URL`, `REACHAI_STATIC_DIR` (folder with the built screen app), `REACHAI_STORAGE_DIR`, `REACHAI_SECURE_COOKIES`, and the optional sign-in provider settings under "What each provider needs".

## Sign in

- The first person to create a company becomes its Owner. Open the app and choose "Create company".
- The Owner invites others in Settings, Users. The server shows an invite code once. The new person chooses "Accept invite" and enters their email, the code and a password. The code works for 7 days.
- A sign-in lasts 24 hours, then you sign in again. It also ends after 2 hours of no use.
- After 5 wrong passwords the account is locked for a short time.
- Each company sees only its own data.

## Roles

Owner and Admin can do everything. Member can view, create, edit and export (not Settings). Viewer can only view. Owners can add roles in Settings, Roles, and set what each role may do in Settings, Permissions. The same rules apply in the screen app and in the command line.

## Import and export

Import works for People and Companies only. Choose a CSV or XLSX file, match the columns, press "Check file" (nothing is saved), then "Import now". Duplicates are found by email or phone (People) and by name or website (Companies). Choose to skip or update them. A summary is shown, and you can download the failed rows with the reason for each.

Export works on every table. Choose CSV or XLSX, all fields or the visible columns, and all rows or the selected rows. The current search, filters and sort are used. Cells that start with `=`, `@`, `+` or `-` are made safe so a spreadsheet cannot run them as formulas.

## Command line

Build: `cargo build --release -p reachai-cli`. The program is `target/release/reachai`.

```
reachai --server http://127.0.0.1:8080 login --email you@example.com --password '...'
reachai whoami
reachai resources
reachai list people --search acme --sort name --page 1 --page-size 25
reachai list people --filter company:eq:Acme --output json
reachai get people <id>
reachai create people --set name="Ann Lee" --set email=ann@example.com
reachai update people <id> --set job_title=CTO
reachai delete people <id> [<id> ...]
reachai import-template people > people.csv
reachai import people people.csv --check-only
reachai import people people.csv --on-duplicate update --failed-out failed.csv
reachai export people --out people.csv --columns name,company --filter company:eq:Acme
reachai export people --format xlsx --all-fields --out people.xlsx
reachai integrations list
REACHAI_CRED_API_KEY=... reachai integrations connect pay --provider stripe
reachai integrations test pay
reachai integrations config pay --set currency=usd
reachai integrations disconnect pay
reachai email-send <email-id>
reachai call <person-id>
reachai domain-check <domain-id>
reachai steps <sequence-id> [--file steps.json]
reachai enroll <sequence-id> --email ann@example.com --email bob@example.com
reachai enrolled <sequence-id>
reachai replied <person-id>
reachai ask "Which leads should I contact first?"
reachai milestones <contract-id>
reachai milestone-add <contract-id> --title Design --amount 2500.00 --due 2026-12-31
reachai milestone-pay <milestone-id> [--check]
reachai meeting --topic Intro --with "Ann Lee" --date 2026-12-20 --time 14:30 --minutes 30
reachai users list
reachai users invite --name "New Hire" --email hire@example.com --role member
reachai logout
```

Filters use `column:operator:value`. Operators: `eq`, `neq`, `contains`, `starts`, `gt`, `lt`, `in`, `empty`, `not_empty`. Add `--output json` for JSON.

The token is saved in `~/.config/reachai/credentials.json` (folder `0700`, file `0600`). `logout` deletes it and ends the session on the server. Give provider keys with `REACHAI_CRED_<NAME>` so they stay out of your shell history.

## Sending, follow-ups and other actions

- **Email:** connect an email provider (Integrations), choose a From address in Configure, then open an Email record and press "Send this email". The record becomes Sent or Failed (with the reason).
- **Sequences:** open a sequence, add steps (wait time, subject, message; `{{first_name}}` and `{{company}}` are filled in), press "Save steps", then enroll people by email address. The server sends each step when it is due (it checks once a minute) and stops for a person when you press "Mark as replied" on their record. A follow-up with an empty subject replies in the same thread. People with the status "Do not contact" or without an email address are skipped and the reason is shown.
- **Domain Health:** open a Domain record and press "Check SPF, DKIM and DMARC now". This reads the real DNS records of the domain.
- **Contracts:** open a Contract, add milestones and press "Payment page" to create a Stripe page. "Check payment" asks Stripe if it was paid. A milestone is Paid only when Stripe says so.
- **Calls and meetings:** on a Person record press "Start AI call" (needs Vapi or Retell with an assistant and a phone number set in Configure). On a Meeting record press "Create video meeting" (needs Zoom or Google Meet).
- **AI Assistant:** Settings, AI Assistant has the system prompt and a chat box. The prompt you save is sent to the model with every message. Settings, AI Usage shows the counted tokens. The monthly limit is set in the same tab.
- **Light and dark:** the button at the top of the sidebar switches the theme. The choice is kept in the browser.

## Settings

Settings has these tabs: Company Details, Users, AI Assistant (with the editable system prompt), AI Usage, Roles, Permissions, Profile, Notifications, Data Grid, Help & Support and Integrations.

## Integrations

The table has the columns Integration, Status, Provider, Details and Action. A status is Connected only after the provider accepts the keys or the sign-in. Test calls the provider again. Reconnect, Configure and Disconnect work from the same row. Keys are encrypted with AES-256-GCM before they are saved and are never shown again.

## What each provider needs

You must supply these. None of them were tested with a real account (see `docs/honest-status.md`).

- Key based providers: an API key from the provider (SendGrid, Resend, Mailgun with a verified domain, Vapi, Retell, Anthropic, OpenAI, Twilio, Telnyx or Stripe). The exact fields are shown in the Connect dialog.
- Sign-in based providers (Gmail, Microsoft 365, Google Calendar, Outlook Calendar, Zoom, Google Meet): the server owner must create an OAuth app with the provider and set these before starting the server:
  - Google: `REACHAI_OAUTH_GOOGLE_CLIENT_ID` and `REACHAI_OAUTH_GOOGLE_CLIENT_SECRET`
  - Microsoft: `REACHAI_OAUTH_MICROSOFT_CLIENT_ID` and `REACHAI_OAUTH_MICROSOFT_CLIENT_SECRET`
  - Zoom: `REACHAI_OAUTH_ZOOM_CLIENT_ID` and `REACHAI_OAUTH_ZOOM_CLIENT_SECRET`
  - Redirect address to register with each provider: `<REACHAI_BASE_URL>/api/integrations/oauth/callback`
  - Some providers (Google Gmail scopes, Microsoft, Zoom) need their own app review before other people can sign in.

## Tests

`cargo test --workspace`. The tests need PostgreSQL and use a small fake provider server; they never call a real provider. Set `REACHAI_TEST_DATABASE_URL` to a database where tables may be created (see `docs/testing/strategy.md`).

# Test strategy

Run: `cargo test --workspace`. The tests in `tests/` start the real server on a random port and use a real PostgreSQL. Set `REACHAI_TEST_DATABASE_URL` to a **non-superuser** database (a superuser skips row level security and would hide isolation bugs). A mock provider server stands in for outside services. Tests do not reach the internet.

Covered: sign in and session rules, lock-out, CSRF and cookies, invites, company separation (API and raw SQL), every page's create/read/update/delete, search/filter/sort/paging, version checks, permissions per action, import (CSV, XLSX, duplicates, skip/update, check-only, bad files), export (CSV, XLSX, selection, columns, filters, formula safety), integrations (connect, test, reconnect, configure, disconnect, bad keys, OAuth return), settings, prompt, roles, audit log, and the command line end to end.

Not covered: real providers, the browser screens, load, restore, screen readers.

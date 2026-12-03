# Checklist before shipping

A box is ticked only with evidence. Evidence for ticked items is a test name in `tests/tests/` or a note in `docs/honest-status.md`.

- [x] Tenant isolation proven by tests: `one_company_never_sees_another_companys_data`, `database_level_row_security_blocks_even_raw_queries`.
- [x] Hidden actions also refused by the server: `permissions_apply_to_every_action`.
- [x] Session hard limit (24 hours) and idle timeout: `session_expires_after_24_hours_and_when_idle`.
- [x] CSRF for browser sessions: `browser_cookie_session_needs_csrf_token_and_is_httponly`.
- [x] CSV/XLSX import checks, duplicates, no save on check, failed rows; export formula-safe: tests in `import_export.rs`.
- [x] Audit trail for changes: `audit_log_records_changes`.
- [x] Engines (email, assistant, sequences, domains, milestones, calls, meetings, command line): `tests/tests/engines.rs`, `tests/tests/cli_engines.rs`.
- [x] `scripts/check_deps.sh` passes.
- [x] WASM build and loader run in headless Chrome (sign up, dashboard, theme, sequence step editor).
- [x] Public pages including Privacy Notice, Terms and Cookie Notice exist and were looked at.
- [ ] Brotli, start time and size on a real network.
- [ ] Iced screens seen in real browsers at 320, 768, 1024, 1440 px and at 200% and 400% zoom (only 1440 x 900 was seen).
- [ ] Every screen clicked in a browser (only a few were).
- [ ] WCAG 2.2 AA checks and a screen reader test.
- [ ] Heavy work in a Web Worker.
- [ ] Load test for 1 million users.
- [ ] Restore drill, rolling release and rollback drill.
- [ ] Person deletion or anonymise request.
- [ ] Support access limited to one case.
- [ ] Any provider tested with a real account.

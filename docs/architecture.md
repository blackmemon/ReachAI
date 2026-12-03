# Architecture

```
Browser (Iced WASM)  ─┐
Command line (reachai) ├─> gateway (hyper) ─> backend ─> PostgreSQL (row level security)
                       │                          └─> providers (HTTPS, keys decrypted only in memory)
```

- **shared**: tables of pages, columns, roles and integrations. The one source of truth for server, command line and screens.
- **gateway**: reads a request, checks the session and CSRF, calls `backend`, writes JSON. Serves the static files: public bundle at `/`, signed-in bundle at `/app/` only with a session. Sets security headers and a content security policy.
- **backend**: all rules. Every database call runs in a transaction that sets `app.tenant_id`, so row level security applies.
- **query_engine**: builds parameterised SQL from a search, filters, sort and page. Column names come from a whitelist.
- **Data**: one generic `records` table (JSONB `data`, `search_text`, `dup_keys`, `row_version`) driven by the column tables. Adding a column is a change in `shared`, not a migration.
- **Sessions**: random tokens, only the SHA-256 hash is stored. Hard limit 24 hours, idle limit 120 minutes.
- **Secrets**: AES-256-GCM with the master key, bound to company and integration.
- **Jobs**: import and export run as background tasks with progress in the `jobs` table.

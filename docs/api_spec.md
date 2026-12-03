# API

JSON over HTTPS. Errors: `{"error": "plain message", "code": "..."}`. Browser calls use the cookie and the `x-csrf-token` header on changes. The command line sends `x-client: cli` and uses `Authorization: Bearer <token>`.

| Method and path | Purpose |
|---|---|
| POST `/api/auth/signup`, `/login`, `/accept-invite`, `/logout`, `/password` | Sign in and out |
| GET `/api/me`, `/api/meta`, `/api/dashboard` | Who am I, pages I may see, counts |
| GET/POST `/api/records/{page}` | List (query string) or create (flat data object) |
| POST `/api/records/{page}/query` | List with a JSON body: search, filters, sort, page |
| GET/PUT/DELETE `/api/records/{page}/{id}` | Read, update (`{data, row_version}`), delete |
| POST `/api/records/{page}/delete` | Delete many (`{ids}`) |
| GET `/api/records/{page}/import/template` | Empty CSV template (People, Companies) |
| POST `/api/records/{page}/import/upload` | Upload a file (`x-filename` header); returns headers, sample, suggested mapping |
| POST `/api/imports/{job}/check`, `/run` | Check only, or import. Body: `{mapping, on_duplicate}` |
| POST `/api/records/{page}/export` | Start an export (format, ids, query, columns, all_fields) |
| GET `/api/jobs/{id}`, `/api/jobs/{id}/file` | Progress; result or failed-rows file |
| GET/PUT `/api/settings/{company,ai,support,profile,notif,grid}` | Settings |
| GET/PUT/DELETE `/api/assistant/prompt`; GET `/api/assistant/usage` | AI Assistant |
| GET/POST `/api/users`; PATCH `/api/users/{id}` | Users and invites |
| GET/POST `/api/roles`; PUT/DELETE `/api/roles/{id}` | Roles and permissions |
| GET `/api/integrations`, `/summary`, `/{key}` | Integration table |
| POST `/api/integrations/{key}/connect`, `/test`, `/disconnect`; PUT `/{key}/config` | Integration actions |
| GET `/api/integrations/oauth/callback` | Provider sign-in return address |
| POST `/api/emails/{id}/send` | Send a saved email through the connected email provider |
| POST `/api/assistant/chat`; GET/DELETE `/api/assistant/history` | AI Assistant chat |
| GET/PUT `/api/sequences/{id}/steps` | Read or replace the steps of a sequence |
| POST `/api/sequences/{id}/enroll` | Enroll people (`{people: [ids]}` or `{emails: [...]}`) |
| GET `/api/sequences/{id}/enrollments` | Who is in the sequence |
| POST `/api/people/{id}/replied`, `/call` | Stop follow-ups; start an AI call |
| POST `/api/domains/{id}/check` | Check SPF, DKIM and DMARC |
| GET/POST `/api/contracts/{id}/milestones` | List or add milestones |
| POST `/api/milestones/{id}/payment-link`, `/refresh`; DELETE `/api/milestones/{id}` | Payment page, ask the provider if paid, delete (unpaid only) |
| POST `/api/meetings/create` | Create a video meeting with the connected provider |
| GET `/healthz`, `/readyz` | Health |

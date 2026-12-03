# Requirements

Source: the Claude artifact "ReachAI" and the build brief. Wording in tables comes from the artifact.

## Must have
1. Pages: Dashboard, People, Companies, Emails, Calls, Conversations, Meetings, Follow-ups, Sequences, Tasks, Lists, Templates, Research, Competitors, Contracts, Settings (all tabs).
2. Clickable names that open the full record. Tables: same spacing, filters, sorting, paging, frozen first column.
3. Roles and permissions on every page, action, import, export, integration and command.
4. Import for People and Companies only. Export on every record table.
5. Seven integrations with a working Connect, Reconnect, Test, Configure and Disconnect.
6. A command line tool that uses the server API.
7. Real data only. No fake statuses.
8. Tests, and documentation in simple English.

## Fixed defaults used (from the owner's standard)
English only. Each company sees only its own data. 24-hour sign-in limit. Private, encrypted data. All devices and browsers; WCAG 2.2 AA is a goal (not yet checked).

## Open items
What is missing from the requirements:
- No country for the company is given, so no privacy law review was done.
- The artifact does not say how a company leaves the app, or how support staff see one case.
- It does not say which model the AI Assistant should call, or what limits apply.
- It does not name the email, calling, text, phone, video and payment providers the owner wants, so seven integrations offer several each.
- No page-by-page rules for sequences, domain health, contracts and enrichment.

Questions for the owner (each with a recommended answer):
1. Which providers do you really use? Recommended: pick one per integration and test it first with a real account.
2. Which country is the company in? Recommended: say it, so privacy laws can be listed.
3. Should the deeper page behaviours (sequence runner, domain checks, contract milestones, AI chat) be built next? Recommended: yes, one at a time, starting with sending email and the sequence runner.
4. Look of the admin panel: Look A (recommended).
Unanswered items are ASSUMED as above.

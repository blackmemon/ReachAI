-- The timer needs to find due work across companies. This queue holds only ids and times (no personal data),
-- so it has no row level security. Every send still runs inside the company's own transaction.
create table sequence_queue (
  enrollment_id uuid primary key,
  tenant_id uuid not null,
  next_at timestamptz not null
);
create index sequence_queue_due on sequence_queue (next_at);

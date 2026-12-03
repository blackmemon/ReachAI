-- Sequences, milestones and the AI assistant chat. Same row level security as every tenant table.
create table sequence_steps (
  id uuid primary key,
  tenant_id uuid not null references tenants(id),
  sequence_id uuid not null references records(id) on delete cascade,
  position int not null,
  name text not null,
  wait_value int not null default 1,
  wait_unit text not null default 'days',          -- hours | days | weeks
  business_days boolean not null default true,
  run_when text not null default 'no_reply',        -- always | no_reply | no_open
  subject text not null default '',
  body text not null default '',
  reply_to_previous boolean not null default false,
  unique (sequence_id, position)
);
create table enrollments (
  id uuid primary key,
  tenant_id uuid not null references tenants(id),
  sequence_id uuid not null references records(id) on delete cascade,
  person_id uuid not null references records(id) on delete cascade,
  next_step int not null default 1,
  next_at timestamptz not null default now(),
  state text not null default 'active',             -- active | replied | done | stopped | failed
  last_error text not null default '',
  last_message_id text not null default '',
  created_at timestamptz not null default now(),
  unique (sequence_id, person_id)
);
create index enrollments_due on enrollments (state, next_at);
create table milestones (
  id uuid primary key,
  tenant_id uuid not null references tenants(id),
  contract_id uuid not null references records(id) on delete cascade,
  title text not null,
  amount_cents bigint not null check (amount_cents > 0),
  currency text not null default 'usd',
  due date,
  state text not null default 'pending',            -- pending | awaiting_payment | paid
  payment_ref text not null default '',
  payment_url text not null default '',
  paid_at timestamptz,
  created_at timestamptz not null default now()
);
create table chat_messages (
  id uuid primary key,
  tenant_id uuid not null references tenants(id),
  user_id uuid not null,
  role text not null check (role in ('user','assistant')),
  content text not null,
  at timestamptz not null default now()
);
create index chat_user on chat_messages (tenant_id, user_id, at);

do $$
declare t text;
begin
  foreach t in array array['sequence_steps','enrollments','milestones','chat_messages'] loop
    execute format('alter table %I enable row level security', t);
    execute format('alter table %I force row level security', t);
    execute format('create policy tenant_isolation on %I using (tenant_id = nullif(current_setting(''app.tenant_id'', true), '''')::uuid) with check (tenant_id = nullif(current_setting(''app.tenant_id'', true), '''')::uuid)', t);
  end loop;
end $$;

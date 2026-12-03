-- ReachAI schema (PostgreSQL). Every tenant table has forced row level security.
create extension if not exists pg_trgm;

create table tenants (
  id uuid primary key,
  name text not null,
  created_at timestamptz not null default now()
);

-- Login data. Server-only. Not tenant-scoped because the tenant is found from the email.
create table auth_accounts (
  id uuid primary key,
  email text not null unique,
  tenant_id uuid not null,
  user_id uuid not null,
  password_hash text,
  failed_attempts int not null default 0,
  locked_until timestamptz,
  invite_hash text,
  invite_expires timestamptz
);
create index on auth_accounts (tenant_id);

create table auth_sessions (
  id uuid primary key,
  token_hash text not null unique,
  tenant_id uuid not null,
  user_id uuid not null,
  csrf text not null,
  created_at timestamptz not null default now(),
  last_seen timestamptz not null default now(),
  expires_at timestamptz not null,
  revoked boolean not null default false
);
create index on auth_sessions (user_id);

create table roles (
  id uuid primary key,
  tenant_id uuid not null references tenants(id),
  name text not null,
  builtin boolean not null default false,
  perms jsonb not null,
  unique (tenant_id, name)
);

create table users (
  id uuid primary key,
  tenant_id uuid not null references tenants(id),
  name text not null,
  email text not null,
  role_id uuid not null references roles(id),
  active boolean not null default true,
  invite_state text not null default 'Accepted',
  created_at timestamptz not null default now(),
  unique (tenant_id, email)
);

create table records (
  id uuid primary key,
  tenant_id uuid not null references tenants(id),
  resource text not null,
  data jsonb not null,
  search_text text not null default '',
  dup_keys text[] not null default '{}',
  row_version int not null default 1,
  created_by uuid,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create index records_list on records (tenant_id, resource, created_at desc);
create index records_search on records using gin (search_text gin_trgm_ops);
create index records_dup on records using gin (dup_keys);

create table settings (
  tenant_id uuid not null references tenants(id),
  section text not null,
  value jsonb not null,
  updated_by uuid,
  updated_at timestamptz not null default now(),
  primary key (tenant_id, section)
);

create table integrations (
  tenant_id uuid not null references tenants(id),
  key text not null,
  provider text not null,
  status text not null,          -- Pending | Connected | Error | Disconnected
  account text,
  secret_enc bytea,              -- encrypted provider keys or tokens
  config jsonb not null default '{}',
  message text,
  oauth_state text,
  last_verified timestamptz,
  last_sync timestamptz,
  updated_at timestamptz not null default now(),
  primary key (tenant_id, key)
);

create table jobs (
  id uuid primary key,
  tenant_id uuid not null references tenants(id),
  kind text not null,            -- import | export
  resource text not null,
  state text not null,           -- queued | running | done | failed
  done bigint not null default 0,
  total bigint not null default 0,
  message text not null default '',
  summary jsonb not null default '{}',
  payload bytea,                 -- uploaded file (import)
  result bytea,                  -- export file, or failed-rows CSV (import)
  result_name text,
  result_type text,
  created_by uuid,
  created_at timestamptz not null default now()
);

create table audit_log (
  id bigserial primary key,
  tenant_id uuid not null references tenants(id),
  user_id uuid,
  action text not null,
  resource text,
  target text,
  detail jsonb not null default '{}',
  at timestamptz not null default now()
);

create table ai_usage (
  id bigserial primary key,
  tenant_id uuid not null references tenants(id),
  user_id uuid,
  kind text not null,
  model text,
  input_tokens bigint not null default 0,
  output_tokens bigint not null default 0,
  at timestamptz not null default now()
);

do $$
declare t text;
begin
  foreach t in array array['tenants','roles','users','records','settings','integrations','jobs','audit_log','ai_usage'] loop
    execute format('alter table %I enable row level security', t);
    execute format('alter table %I force row level security', t);
    if t = 'tenants' then
      execute 'create policy tenant_isolation on tenants using (id = nullif(current_setting(''app.tenant_id'', true), '''')::uuid) with check (id = nullif(current_setting(''app.tenant_id'', true), '''')::uuid)';
    else
      execute format('create policy tenant_isolation on %I using (tenant_id = nullif(current_setting(''app.tenant_id'', true), '''')::uuid) with check (tenant_id = nullif(current_setting(''app.tenant_id'', true), '''')::uuid)', t);
    end if;
  end loop;
end $$;

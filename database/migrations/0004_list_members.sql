create table list_members (
  tenant_id uuid not null references tenants(id) on delete cascade,
  list_id uuid not null references records(id) on delete cascade,
  record_id uuid not null references records(id) on delete cascade,
  resource text not null check (resource in ('people', 'companies')),
  created_at timestamptz not null default now(),
  primary key (list_id, record_id)
);
create index list_members_record on list_members (tenant_id, record_id);

alter table list_members enable row level security;
alter table list_members force row level security;
create policy tenant_isolation on list_members
  using (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid)
  with check (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid);

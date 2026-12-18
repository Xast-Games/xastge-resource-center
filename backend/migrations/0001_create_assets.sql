create table assets (
    id          bigint      generated always as identity primary key,
    name        text        not null check (length(name) between 1 and 100),
    tags        text[]      not null default '{}',
    created_at  timestamptz not null default now()
);

create index assets_tags_idx on assets using gin (tags);
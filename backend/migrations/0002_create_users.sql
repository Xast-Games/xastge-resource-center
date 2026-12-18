create table users (
    id          bigint      generated always as identity primary key,
    username    text        not null unique check (length(username) between 3 and 32),
    email       text        not null unique,
    pswd_hash   text        not null,
    created_at  timestamptz not null default now()
);

create table refresh_tokens (
    token_hash bytea       primary key,
    user_id    bigint      not null references users(id) on delete cascade,
    created_at timestamptz not null default now(),
    expires_at timestamptz not null
);

create index refresh_tokens_user_id_idx on refresh_tokens (user_id);
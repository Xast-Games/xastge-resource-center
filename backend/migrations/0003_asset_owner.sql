alter table assets
    add column owner_id bigint not null
        references users(id) on delete cascade;

create index assets_owner_id_idx on assets (owner_id);
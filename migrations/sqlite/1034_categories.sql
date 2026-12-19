-- categories: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE categories (
    id          TEXT PRIMARY KEY,
    app         TEXT NOT NULL,
    board_id    TEXT NOT NULL DEFAULT '',
    name        TEXT NOT NULL,
    slug        TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    tint        TEXT NOT NULL DEFAULT 'blue',
    image       TEXT NOT NULL DEFAULT '',
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE UNIQUE INDEX categories_app_board_slug ON categories (app, board_id, slug);

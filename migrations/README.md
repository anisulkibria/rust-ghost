# migrations

Two directories, one per database engine. Which one runs is decided at startup
by `vuuut_core::Config::db_target` and applied by `vuuut_db::pool::migrate`.

    sqlite/    the SQLite schema
    mysql/     its MySQL twin
    legacy/    the migrations from before the squash, one archive per engine

## Why two

The engines differ in ways that are not cosmetic. MySQL cannot index a `TEXT`
primary key without a prefix length, has no `CREATE INDEX IF NOT EXISTS`, has
no partial indexes, silently *ignores* a column-level `REFERENCES` clause, and
needs `MEDIUMTEXT` where SQLite's unbounded `TEXT` suffices. Writing one
dialect for both would mean a schema that is worse on both.

## The files in each directory

Forty-nine, one per subject, each with a one-word name, numbered from 1001:

    1001 content       1018 cookies       1035 support
    1002 staff         1019 ads           1036 affiliates
    1003 settings      1020 social        1037 crm
    1004 integrations  1021 workflows     1038 ecom
    1005 members       1022 builder       1039 directory
    1006 payments      1023 demos         1040 lms
    1007 email         1024 fields        1041 booking
    1008 comments      1025 sliders       1042 properties
    1009 growth        1026 tables        1043 podcast
    1010 analytics     1027 menus         1044 portfolio
    1011 federation    1028 polls         1045 events
    1012 automations   1029 notices       1046 community
    1013 click         1030 reviews       1047 forums
    1014 media         1031 calendars     1048 jobs
    1015 security      1032 maps          1049 ims
    1016 forms         1033 people
    1017 popups        1034 categories

1001–1015 are core, 1016–1037 tools, 1038–1049 apps. They were **generated**
on 2026-12-19 from the 105 migrations that came before (phase 3 of
`docs/table-consolidation.md`) by `crates/vuuut-db/tests/squash.rs`, which
builds a database from the legacy archive and writes each table's final DDL,
indexes, triggers and seeded rows into the file that owns it. The same file's
tests prove both engines' squashed files build exactly the legacy schema.

These are applied history now: **do not edit them.** A schema change is a new
file with the next free number (`1050_demo_labels.sql` is the first; the
next is `1051_<name>.sql`), in both directories.

## Older databases

A database created before the squash has a ledger of versions 0001–0105.
`pool::migrate` sees that, replays the archived migrations it lacks from
`legacy/<engine>.sql`, then swaps its ledger for 1001–1049 in one transaction
and carries on as normal. Each archived migration sits under a marker line
`-- legacy: <version> <name> <bytes>` with its exact original text, so the
checksums an older database holds still match. Do not edit the archives.

The archives can be deleted once no database anywhere has a ledger below 1000
(check with `select min(version) from _sqlx_migrations`).

## Changing the schema

1. Add `<next number>_<name>.sql` to `sqlite/` and write its MySQL twin in
   `mysql/` by hand. Both files exist even when one engine needs nothing
   (`SELECT 1;` with a comment saying why).
2. Check it: `cargo test -p vuuut-db --test squash` and
   `--test table_budget` (with `VUUUT_TEST_MYSQL_URL` set for MySQL), which
   fail if the two schemas have drifted or if a column was added in a type
   MySQL cannot return — see `vuuut_db::types`.

**A new setting** that Ghost doesn't define goes in `site_settings`, not
`settings`. Seed its row with `INSERT … WHERE NOT EXISTS` into
`site_settings`, and add it to `crates/vuuut-db/assets/default-settings.json`.
Code routes by key through `vuuut_db::settings_store`.

**A new table** must fit `docs/table-consolidation.md`;
`crates/vuuut-db/tests/table_budget.rs` fails on any table it doesn't know.

A new column holding long text is `MEDIUMTEXT` on MySQL and has to be read
through `vuuut_db::types::Text`, because MySQL sends it as a blob.

A new column holding a date or a boolean also goes in
`crates/vuuut-db/src/schema_kinds.rs` (the schema says `TEXT` and `INTEGER`,
because the `Any` driver rejects `DATETIME` and `BOOLEAN`; that file is the
only record of which is which).

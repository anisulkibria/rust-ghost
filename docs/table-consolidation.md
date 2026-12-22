# Table consolidation

Done 2026-12-18 to 2026-12-19. The schema was reviewed table by table, and
the tables that duplicated each other were merged, so each fact is stored
once:

- the same data stored twice (a person's name and photo in five apps,
  member profiles in two),
- one-to-one side tables that belonged on their parent,
- the same table copied once per app (categories, likes, reports,
  notifications).

**Result: 295 → 266 tables.** No site lost data: every merge kept the old
row ids and had a migration test. Then the migrations were squashed from
105 files per engine to 49, one per subject (`migrations/README.md`). The
step-by-step log is in git history (this file before 2026-12-19).

This file now holds the rules any new table must follow.

## Before adding a table

1. Check it against the rules below. Prefer a column on an existing table,
   or a row in a shared table, over a new table.
2. Write the migration in both `migrations/sqlite/` and `migrations/mysql/`,
   numbered from 1050 (see `migrations/README.md`).
3. Raise `BUDGET` in `crates/vuuut-db/tests/table_budget.rs` and add the
   table to its lists; the test fails until you do, on purpose.
4. Add the table to the side lists that find data by table: `TOOL_GROUPS`
   and `TRIGGER_TARGETS` (`snapshot.rs`), the Danger zone, the demo loaders,
   and `schema_kinds.rs` (its date and boolean columns).

## Rules

Decided on 2026-12-18. They apply to every table added from now on.

1. **Ghost's own tables stay as they are.** Of the 112 tables in migrations
   0001–0009, 77 are real Ghost tables; those aren't touched. The other 35
   are vuuut additions (federation, gift queues, mail usage, link tracking
   and so on) and can change like any other table.
2. **Settings that aren't Ghost's live in `site_settings`**, never in
   Ghost's `settings`. Every tool's and app's config goes there; secrets are
   rows flagged `SECRET`. (Done in phase 1.)
3. **Each fact is stored once.** A person's name and photo live in `people`
   only. A member's public profile is one row. A one-to-one side table
   becomes columns on its parent.
4. **A table shared across apps is right when its rows are the same kind of
   thing.** Every app's categories have the same shape and meaning, so they
   share one table with an `app` column. The same goes for likes, reports
   and notifications. This replaces the old rule 8 ("every app keeps its own
   prefix"). Reviews, Calendars, Maps, categories and the `network_*`
   tables work this way.
5. **Never merge unlike rows to hit a number** (user, 2026-12-18). If a
   merge needs a long list of kinds, or mixes setup rows with records, it's
   wrong; leave the tables apart. Join tables, per-app records and child
   tables (sections → lessons → questions) are correct design and stay.
6. **Busy logs never share a table with the rows they count.** Votes,
   clicks, downloads, consents and impressions can reach millions of rows.
7. **Money stays in typed columns** (`*_cents` integers), never JSON.
8. **Old ids are kept.** When rows move to another table, they keep their
   `id`, so every foreign key pointing at them stays valid without rewriting.

### What a shared table needs

A table shared across apps (rule 4) breaks three things that today find an
app's data by **table prefix**:

- the portable export (`snapshot::TOOL_GROUPS`)
- demo-content removal (`snapshot::tool_table_shapes`, `dummy_items`)
- the Danger zone

Export and demo removal use **row filters** for this: a `TOOL_GROUPS` entry
can name `("categories", "app = 'booking'")` as well as whole tables, so the
Booking export carries its own categories. A new shared table needs its
entries in all three places.

## Decisions log

- 2026-12-18: core (0001–0009) stays. Tools 1–2, apps 2–5. Non-Ghost
  settings move to `site_settings`.
- 2026-12-18: the settings table is named `site_settings` (user's choice,
  after `vuuut_settings` and `app_settings`). It holds every app's and every
  tool's settings; Ghost's `settings` keeps only Ghost's 129 keys.
- 2026-12-18: user: don't cram things into one table; more tables are fine
  where really needed. Click keeps `click_connection` (its triggers on core
  tables rely on a row lock).
- 2026-12-18, after phase 1: **plan rewritten from a table-by-table review**
  (user: "no need to stick with previous doc", "so that experts don't laugh
  at us"). Findings:
  - every one of the 291 tables is used by code; none is dead
  - 35 of the 112 "core" tables aren't Ghost's, so they're open to change
  - the real problems are duplication: the same data twice, one-to-one side
    tables, the same table per app
  - the old sparse-union merges were dropped (rule 5)
  - shared cross-app tables are now allowed (rule 4; old rule 8 removed)
  - "1–2 tables per tool, 2–5 per app" is no longer a target. Tables are
    judged one by one. Target ~259.
  - Phase 1 and the squash plan are unchanged.
- 2026-12-18: tables shared by the community and forum apps use the
  `network_*` prefix (user's choice over `member_*`): `network_profiles`,
  `network_likes`, `network_reports`, `network_notifications`.
- 2026-12-22: Docs & Updates (1052) added four tables, 266 → 270. Its
  sections are rows of `categories`. `docs_spaces` and `docs_articles` hold
  things no other table does: articles need a body, an order and reader
  counts, and posts are Ghost's table (rule 1). `docs_feedback` and
  `docs_searches` are logs with their own lifetimes.

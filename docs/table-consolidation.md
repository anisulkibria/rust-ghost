# Table consolidation

Remove the tables that duplicate each other, so the schema holds each fact
once. Then squash the migrations from **88 files per engine to about 45**.
No existing site may lose data.

The goal is **not** a smaller number for its own sake. An expert reviewing the
schema won't count tables (large commerce and forum platforms have hundreds). They
look for:

- the same data stored twice
- one-to-one side tables that belong on their parent
- the same table copied once per app

This plan removes exactly those. Expected result: **291 → about 260 tables**.

This is a long, multi-step job. **This file is the plan and the progress log
in one.** It is updated at the end of every step, so work can stop at any
point and be picked up again from here alone.

> **On another machine:** check out the `table-consolidation` branch, then
> read § Resuming elsewhere below. Everything needed is in this repo.
>
> **To resume:** read [§ Status](#status) for where things stand and what is
> next, then that step in [§ The steps](#the-steps) and the
> [§ Step recipe](#step-recipe). Before trusting the log, re-check the live
> table count (command in § Status).

> **The plan was rewritten on 2026-12-18**, after phase 1, following a
> table-by-table review. The old plan merged unlike rows into "sparse union"
> tables with an `entity` column, for example IMS 16 → 5 and LMS 9 → 3. That
> was dropped: it is the kind of design an expert *would* criticise. See
> § Dropped from the old plan. The old version is in git history (commit
> `706be86`).

---

## Status

| | |
|---|---|
| **Current phase** | All done: phases 0–3 (squash finished 2026-12-19) |
| **Next step** | None. New schema changes are new migrations from 1050 |
| **Tables now** | 266 (+ `_sqlx_migrations`) |
| **Target** | about 266 (2.7, 2.14, 2.15 skipped after their checks) |
| **Migration files now** | 49 per engine (1001–1049), plus `migrations/legacy/` |
| **Next free migration number** | 1050 |
| **Branch** | `table-consolidation` (one commit per step in phase 2) |
| **Last updated** | 2026-12-19 |

Count the tables in the dev database:

    sqlite3 content/data/vuuut-dev.db "select count(*) from sqlite_master \
      where type='table' and name not like 'sqlite_%' and name<>'_sqlx_migrations'"

Count the tables a fresh database gets (what the guard test checks):

    CARGO_INCREMENTAL=0 cargo test -p vuuut-db --test table_budget

The same on MySQL, which also runs the engine-parity check. This needs the
throwaway MySQL server (§ Phase 0.3):

    VUUUT_TEST_MYSQL_URL='mysql://root:rootpw@127.0.0.1:13306' \
      CARGO_INCREMENTAL=0 cargo test -p vuuut-db --test table_budget

List every table with its columns, from a scratch database built from the
migrations (this is how the review was done):

    rm -f /tmp/t.db; for f in migrations/sqlite/*.sql; do sqlite3 /tmp/t.db < "$f"; done

### Resuming elsewhere

What a fresh machine (or a fresh session) needs, since notes outside the
repo don't travel:

- **Branch:** `table-consolidation`. One commit per phase, each with its
  test results in the message.
- **MySQL for tests:** § Phase 0.3 has the exact commands for a throwaway
  server on :13306. Without it, the SQLite runs are still meaningful. The
  MySQL-only checks are the engine-parity test and the migration tests on
  MySQL.
- **Run test suites with `--no-fail-fast`.** Plain `cargo test` stops at
  the first failing binary, and a few binaries have known failures (§ Known
  failures).
- **Tests needing the deleted test themes** (`atrium`, `plinth`,
  `sundial`; about 226 tests in admin-ui and front): restore them from git
  and **copy** them in for the run only. Never commit them. Use copies, not
  symlinks: demo discovery uses `file_type()`, which skips symlinked theme
  folders. `tests/dummies.rs`
  `installed_themes_with_demo_folders_are_offered…` still fails, because it
  also wants `lantern` and `earshot` (deleted in `a94a2d1`).

      rm -rf /tmp/fixture-themes && mkdir -p /tmp/fixture-themes
      git archive 5714e69^ content/themes/atrium content/themes/plinth \
        content/themes/sundial | tar -x -C /tmp/fixture-themes
      for t in atrium plinth sundial; do cp -R /tmp/fixture-themes/content/themes/$t content/themes/$t; done
      # … cargo test …
      for t in atrium plinth sundial; do rm -rf content/themes/$t; done

- **Tests needing `content/themes/source`:** symlink a copy of Ghost's
  Source theme into `content/themes/` for the run, then remove it.
- **`translate.py` must not be run.** MySQL twins are written by hand.
- **The Ghost key list** in `settings_store::GHOST_KEYS` came from Ghost
  6.73's `core/server/data/schema/default-settings/default-settings.json`.
  Only needed again if a newer Ghost adds setting keys.
- **Ghost's real schema** for comparison: Ghost 6.72.0's
  `core/server/data/schema/schema.js` (100 tables). On the original machine
  it is in `~/Documents/Ghost/Ghost/versions/6.72.0/`.
- **The dev database** (`content/data/vuuut-dev.db`) migrates on the next
  start of a build that has the new migrations. It holds real content, so
  copy it first if in doubt (with its `-wal` file).

### Progress log

Newest first. Each entry: date, step, tables before → after, migration
number, what was verified, anything surprising.

- 2026-12-19, **phase 3 done: the squash** (266 tables; 105 → 49 files per
  engine, 1001–1049). The user: "Go and complete the phase 3"; file count
  "you can decide"; "every migrations name should be one" word.
  - Files: 1001–1015 core (content, staff, settings, integrations, members,
    payments, email, comments, growth, analytics, federation, automations,
    click, media, security), 1016–1037 tools, 1038–1049 apps. Map in
    `GROUPS`, `crates/vuuut-db/tests/squash.rs`.
  - Generated by that file's ignored `generate` test (run with
    `SQUASH_WRITE=1`, once per engine), not by hand and not by Python: the
    MySQL triggers have `BEGIN … END` bodies that only a real client
    (sqlx) runs. SQLite DDL is `sqlite_master` verbatim; MySQL is
    `SHOW CREATE TABLE` minus `AUTO_INCREMENT=`, with each MySQL file
    wrapped in `SET FOREIGN_KEY_CHECKS = 0/1` (tables reference later files).
    Click's nine triggers live in 1013 with Click, not on the tables they
    watch.
  - Seeds: `settings` (6), `site_settings` (432), `click_connection` (1).
    `id`/`created_at`/`updated_at` are written as expressions. **Trap
    caught by the comparison test:** three seeded settings are secrets made
    at install (`podcast_feed_secret`, `podcast_listener_salt`,
    `portfolio_unlock_secret`); copying them would have given every site
    the same secret. They are `RANDOM_VALUES`, written as
    `hex(randomblob(n))`, and a test checks two new sites differ.
  - **MySQL trap:** the server remembers whether a column's collation was
    written out. Legacy columns inherited `utf8mb4_unicode_ci`, so the
    generator drops a column `COLLATE` equal to the table's; otherwise
    `SHOW CREATE TABLE` differs. Every MySQL table now states
    `DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci` (127 legacy tables
    inherited the database default instead).
  - Legacy: `migrations/legacy/{sqlite,mysql}.sql`, each old file under
    `-- legacy: <version> <name> <bytes>` with its exact bytes (checksums
    match: verified against the dev ledger). `pool::migrate` replays what
    an old ledger lacks, then swaps the ledger to 1001–1049 in one
    transaction (`leave_legacy`). `connect_test_at(N)` / `migrate_to(N)`
    with N < 1000 build on the archive, so every consolidation test still
    runs. `pool::legacy_sql` serves single old migrations.
  - Old backups: the 1049 schema equals the 0105 one, so a backup from any
    version since the consolidation restores as before. `schema_version`
    in snapshots is recorded only, never read.
  - Verified: squash tests (schema + seeds identical to legacy, fresh
    ledger, a 0078 database converting with its rows, fresh secrets per
    site) on SQLite and MySQL; vuuut-db 284/0 on both engines; a copy of
    the dev database (ledger 0103, 108 posts) converted to 1001–1049 with
    the fresh schema.
- 2026-12-19, **rebrand, second pass** (266, migration 0105; data only).
  The user: nothing is published yet, so names kept "for live sites" change
  now. Runtime env vars `GHOST_*` → `VUUUT_*` (also in vuuut-pro and
  vuuut-cli, which start the server); default database `vuuut.db` /
  `vuuut-dev.db`; systemd unit and user `vuuut`; Stripe metadata `vuuut_*`
  (webhooks still read `ghost_*` for subscriptions brought from Ghost);
  Mailgun tag `vuuut-email`; webhook `X-Vuuut-Signature` (plus
  `X-Ghost-Signature`); newsletter icons served by the site at
  `/public/email/`, not Ghost's CDN. 0105 clears Ghost's seeded
  `facebook`/`twitter`/`cover_image` and renames the Slack username, only
  where a row still holds Ghost's seed value.
- 2026-12-19, **Ghost → Vuuut rebrand in code** (266, no migration).
  - `{{vuuut_head}}`/`{{vuuut_foot}}` added (Ghost names still work); bundled
    themes switched. `GhostError` → `VuuutError` (old name kept as an alias),
    gscan module → `vscan`, `GHOST_TEST_MYSQL_URL` → `VUUUT_TEST_MYSQL_URL`,
    private-site cookie → `vuuut-private`, brand-only comments reworded.
  - Kept on purpose: Ghost import/export names (`ghost_compat.rs`,
    `ghost_schema.json`), the `/ghost/api/` alias, Stripe metadata keys,
    runtime `GHOST_*` env vars.
- 2026-12-19, **step 2.18 done** (266, migration 0104; data only).
  - Asked for by the user: Vuuut is its own CMS, so the four built-in
    integrations are `vuuut-internal-frontend`, `vuuut-core-content`,
    `vuuut-scheduler`, `vuuut-backup` ("Vuuut …" names). Zapier unchanged.
  - Seed, `internal_content_key`, the admin Integrations label and the boot
    log use the new slug. `repos::integrations::BUILTIN_RENAMES` +
    `rename_builtin` run at the end of `transfer::import`, so a backup from
    before 0104 is renamed on restore.
  - The table schema has no other "ghost" name (checked all 266 tables:
    names, columns, indexes, triggers). The Ghost-mentioning comments in
    old migration files stay until phase 3: editing an applied file
    changes its sqlx checksum and stops existing sites from starting. The
    squashed files are written without them.
  - Verified: m0104 on SQLite and MySQL; vuuut-db 279/0 on SQLite.
- 2026-12-18, **end-of-phase-2 fix pass done** (266, no migration).
  - **Test themes:** atrium, plinth and sundial (deleted from
    `content/themes` in `5714e69`) are back as test fixtures in
    `tests/fixtures/themes`, restored from `5714e69^`. Tests reach them
    through `vuuut_test_theme_dir`; the demo-content tests build a scratch
    content folder holding both sets (`vuuut_test_content_dir`). Never copy
    them into `content/themes` again.
  - **Stale tests brought up to date:** generator tag `Vuuut`, admin
    branding caption, a real SVG body in `media`, `languages_nav` written
    for Source but run on Margin (`<main class="home">`, `aria-current`),
    `site_search` asserts the script (Atrium has no search button), the
    demo list without lantern/earshot.
  - **Stray uploads:** `tests/communities.rs` had no `contentPath`, so
    avatars landed in `crates/vuuut-admin-ui/content/images/`; it now uses
    a temp folder.
  - **MySQL, all pre-existing:**
    - MEDIUMTEXT read as `String`: `#[sqlx(try_from = "Text")]` on every
      `FromRow` field whose name is a MEDIUMTEXT column anywhere (harmless
      on a VARCHAR), plus the crm tuple reads (form `data`, journeys).
    - Error 1093 (UPDATE with a subquery on the same table): community
      `comment_count` (derived table) and the affiliates sample.
    - `ESCAPE '\'` in the locales search: now `ESCAPE '!'`, as posts and crm.
    - `interval` unquoted in a memberships test: through `dialect::sql`.
    - Lib tests that opened SQLite directly flipped the process-wide engine
      under MySQL tests (the `mail_usage` "ON CONFLICT" errors, the `tags`
      migration error): users/metafields use `connect_test`; the two
      SQLite-only pool tests skip on a MySQL run.
    - `mail_usage` deadlock: the period-row `INSERT … SELECT` runs before
      the transaction (idempotent), and a deadlock is retried with backoff.
  - Verified: vuuut-db 278/0 on SQLite **and 278/0 on MySQL** (was 24
    failing); core + api + admin-ui + front + render 2006 passed, 2 failed:
    `dummies::theme_files::tests::bundled_theme_demos…` (in a file the
    user is editing; it looks for atrium in `content/themes`) and the
    known gscan shared-tempdir flake.
- 2026-12-18, **step 2.17 done** (270 → 266, migration 0103). **Phase 2
  steps complete.**
  - `people_roles(id, person_id, app, status, sort_order, department_id,
    kind, data, created_at, updated_at)`. One row per app row, **with the
    app row's old id**, so `booking_bookings.staff_id`,
    `booking_service_staff`, `ims_*.teacher_id`, `ims_departments.head_id`,
    `properties.agent_id`, `property_enquiries.agent_id` and
    `podcast_credits.person_id` keep working untouched.
  - The profile (name, slug, title, bio, photo, email, phone, website,
    links) is read from `people` only. The app's title column was a mirror
    of `people.title` (designation, portfolio role), so it is that.
    App-only fields nothing filters on are in `data` (JSON): booking
    tint/hours, properties agency/mobile/license/languages, ims
    qualifications/specialisation/joined_on/public. IMS `department_id`
    and `kind` are columns (filtered and counted). Reads use
    `json_extract` through `dialect::sql_owned` and decode via `Text`.
  - Migration: rows never linked (or linked to a missing person) got a
    person first, with the row's id; a clashing slug gets `-<id>`. Where a
    copy had drifted from its person, the person won. Demo ledger rows
    `<table>:<id>` became `people_roles:<id>`.
  - Code: `repos/people.rs` lost the mirror (`mirror`, `after_app_save`,
    `ensure_for_app`, `adopt_all`); every app save calls
    `people::save_role` (person takes the profile, role the rest; a new
    row finds its person by email, then slug + name, else makes one) and
    deletes call `people::delete_role`. A person's address (slug) is set
    when they are made and changed in Team & People, as before (the mirror
    used to overwrite app slugs with the person's).
  - `snapshot::SHARED_ROWS` gives booking, properties, podcast, portfolio
    and ims their slice of `people_roles`; the `people` group (prefix)
    exports it whole with the profiles.
  - Verified: m0103 on SQLite and MySQL; `table_budget`, `tool_export`,
    `dialect_coverage` pass; vuuut-db 277 + fixed coverage test on SQLite;
    admin-ui + front + render with fixture themes: 1011 passed, the same 7
    known failures; admin-ui `people` 3/3.
  - **Found (pre-existing, queued for the fix pass):** on MySQL,
    `tests/property_idx.rs` both tests fail (a BLOB `description` decode
    and a None at line 40); they fail the same on the previous commit.
- 2026-12-18, **step 2.16 done** (271 → 270, migration 0102).
  - **Changed from the plan:** `network_profiles` holds **one row per app
    per member**, key `(app, member_id)`, unique `(app, handle)`; not one
    merged row. A forum suspension must not suspend the network profile,
    and the public handles differ (`/network/@handle` vs the forum
    username), so `status`, `handle` and the counters stay per app. Only
    the shape is shared, as with `categories`.
  - forum `username` → `handle`, `last_seen_at` → `last_active_at` (the
    forum `Profile` struct reads them back under the old names).
    Columns only one app uses keep their defaults in the other's rows.
  - All queries in `repos/community.rs` and `repos/forums.rs` filter on
    `app`; browse filters always start with it. Danger zone, demo
    removal test, tool finder and `SHARED_ROWS` updated.
  - Verified: m0102, `table_budget`, `tool_export`, `forums` on SQLite and
    MySQL; `community` on SQLite (MySQL: the known comment_count failure);
    admin-ui communities, danger_zone, forums, moderation, demo_removal,
    tools pass; dummies 8/10, both known (lantern theme; the tags flake,
    which passed twice on rerun); vuuut-front passes.
  - **Disk:** the dev disk filled (4 GB free) mid-step; `target/debug`
    (27 GB) was deleted and rebuilt. `target/release` left alone.
- 2026-12-18, **step 2.15 skipped** (271, no migration). Checked:
  - `newsletter_links` belong to a post (FK, cascade on delete) and their
    destination is editable (`from_url`/`to_url`, the "edit link" API).
    `automation_links` belong to an email revision (FK) and never change.
    One table needs a parent with no FK, losing both cascades.
  - The click tables mean different things: `newsletter_clicks` is an
    event log (every click, `member_uuid`, `email_id`);
    `automation_link_clicks` is a set (one row per recipient token, keyed
    by the token, FK to `automation_tracking`). Rule 5: never merge unlike
    rows.
  - Both redirect handlers would need a `source` branch on the hot path,
    which is this step's own skip condition. Kept as they are.
- 2026-12-18, **step 2.14 skipped** (271, no migration). Checked:
  - `form_submissions` needs a form (`form_id` NOT NULL, FK with cascade)
    and a single-use `nonce` (NOT NULL UNIQUE) that blocks replays. App
    enquiries have neither; making them optional weakens real form posts.
  - Each app has its own status workflow (property: new / contacted /
    viewing booked / closed / spam; portfolio: new / replied / won …;
    forms: new / read / spam) plus `note` and `updated_at`.
  - Property enquiries are filtered by `property_id` and `kind`, joined to
    properties and routed by `agent_id`; podcast requests by `kind` and
    `show_id`. That's `app`, `target_id`, `kind`, `agent_id`, `note`,
    `updated_at` as new typed columns, the step's own "too many" limit.
  - A shared enquiries table for just the three was also considered: about
    half of each table's fields differ (budget, timeline, preferred date,
    topic, link), so most would hide in JSON. Not worth one table.
- 2026-12-18, **step 2.13 done** (274 → 271, migration 0101).
  - `network_likes(app, post_id, member_id, created_at)`, key
    `(app, post_id, member_id)`; `network_reports(id, app, reporter_id,
    target_kind, target_id, …)`; `network_notifications(id, app,
    member_id, actor_id, kind, post_id, topic_id, group_id, thread_id,
    read_at, created_at)`. `app` is `'community'` or `'forums'`. Ids kept.
    Forum reports became `target_kind 'post'`, `target_id` = the post;
    the forum `Report` struct still reads `post_id` (`target_id AS
    post_id`), so callers didn't change.
  - Every query in `repos/community.rs`, `repos/forums.rs`,
    `repos/moderation.rs`, `repos/dashboard.rs`, admin-ui `forums.rs`,
    `communities.rs`, `tool_finder.rs` filters on `app`. The danger
    zone's member-owned list names the shared tables once.
  - `snapshot::SHARED_ROWS` gives each app its slice of the three tables.
  - Verified: m0101, `table_budget`, `tool_export` (new forums-likes
    slice test), `forums` on SQLite and MySQL; `community` on SQLite (the
    MySQL comment_count failure is the known one from 2.11); admin-ui
    communities, danger_zone, dashboard, forums, moderation all pass;
    vuuut-front passes.
- 2026-12-18, **step 2.12 done** (276 → 274, migration 0100).
  - `federation_relations(kind, actor, inbox, follow_id, accepted,
    created_at)`, primary key `(kind, actor)`, index `(kind, created_at)`.
    `kind`: `'follower'` (accepted stored as 1), `'following'`, `'block'`
    (inbox and follow_id ''). The same actor can be on two lists, which is
    why `kind` is in the key.
  - Rewritten: `vuuut-api` `federation/mod.rs`, `ops.rs`, `admin.rs`;
    `vuuut-admin-ui/src/social.rs`; headless test. The follower upsert's
    conflict target is now `(kind, actor)`. "Not followed and not blocked"
    checks became one `kind IN ('following','block')` subquery.
  - `schema_kinds::BOOL_COLUMNS` entry moved to `federation_relations`
    (the list is binary-searched, kept sorted).
  - Verified: m0100 and `table_budget` on SQLite and MySQL; vuuut-api
    lib 226/226, headless 75/75; admin-ui `social_media` 6/6, lib social 7/7.
- 2026-12-18, **step 2.11 done** (277 → 276, migration 0099).
  - `community_relations(kind, from_id, to_id, created_at)`, primary key
    `(kind, from_id, to_id)`, index `(kind, to_id)`. `kind` is `'follow'`
    or `'block'`. Rows copied from `community_follows` and
    `community_blocks`, both dropped.
  - `repos/community.rs` and `vuuut-front/src/community.rs` rewritten.
    Deleting a profile now clears both kinds in one statement.
  - Verified: m0099, `table_budget` on SQLite and MySQL;
    `tests/community.rs` 3/3 on SQLite; admin-ui `communities` 3/3.
  - **Found (pre-existing, queued for the fix pass):** on MySQL,
    `tests/community.rs` `counters_are_recomputed_and_profiles_round_trip`
    reads `comment_count` 0 instead of 2. Fails the same with 2.11 stashed.
- 2026-12-18, **step 2.10 done** (283 → 277, migration 0098).
  - New `categories(id, app, board_id, name, slug, description, tint,
    image, sort_order, …)`, unique `(app, board_id, slug)`. Rows copied
    with their old ids from `booking_categories`, `directory_categories`,
    `job_categories`, `lms_categories`, `portfolio_categories`,
    `property_types` and `notice_categories` (app values `booking`,
    `directory`, `jobs`, `lms`, `portfolio`, `properties`, `notices`).
    `board_id` is '' except for notices. A clashing notice slug in one
    board gets `-<id>` appended.
  - Demo-content ledger rows (`dummy_items`, kind `tool_row`) rewritten to
    `categories:<id>`.
  - Every repo query filters `app = '…'`; `snapshot::SHARED_ROWS` gives each
    tool only its own slice. Theme `{{#get}}` resource names
    (`job_categories`, `property_types`, `notice_categories`) are unchanged
    on purpose: they are theme API, not table names.
  - Verified: `consolidation_migrations` 12/12, `tool_export` 3/3,
    `table_budget` 5/5 on SQLite **and** MySQL. vuuut-db 272/272.
    admin-ui + front + render (fixture themes copied in): 1011 passed,
    7 failed, none from this step (all listed in § Known failures, plus
    two newly noticed: `media` SVG upload and `site_search` homepage
    engine; both queued for the end-of-phase-2 fix pass).
- 2026-12-18, **step 2.9 done** (283, no migration; code only).
  - `snapshot::TOOL_SETTINGS`: each tool's `site_settings` groups.
    - `dump_tools` now carries those rows, never one flagged `SECRET` or
      with a credential-looking key.
    - `merge_tools` merges them back **by key** (ids differ per site). It
      ignores Ghost keys, secrets and other tools' groups, whatever the
      file says.
    - The import screen reloads the settings cache afterwards.
  - `snapshot::SHARED_ROWS` `(tool, table, column, value)`: a tool's rows in
    a shared table. It is honoured by:
    - export (only those rows)
    - import (only rows some tool owns)
    - the row counts
    - demo removal (`tool_table_shapes` includes shared tables)
    - the budget test's owner check
    It is empty until 2.10.
  - The Danger zone needed nothing. It has no per-app wipe; "delete all
    content" wipes all but a keep-list.
  - Verified:
    - New `tests/tool_export.rs` (export carries settings, not secrets;
      import merges by key, keeps this site's secrets, refuses a forged
      Ghost key) passes on SQLite and MySQL.
    - vuuut-db lib: 104 passed. `table_budget` passes.
    - admin-ui: `tools` 8, `reviews_calendars_maps` 22, `dummies` 9 of 10.
      The 1 is the known `lantern` test.
    - Theme fixtures must be copied, not linked (recipe updated).
- 2026-12-18, **step 2.8 done** (285 → 283, migration 0097
  `logs_into_actions`).
  - `workflow_events` → `actions` rows with `resource_type 'workflow'`,
    `resource_id` = post, `event` = kind and context `{"detail"}`.
  - `permission_events` → `actions` rows with `resource_type 'staff_role'`
    and context `{"actor_name", "subject", "detail"}`. The name is kept
    because the user may have been deleted since.
  - `repos::workflows::{record, events, recent_events}` and
    `repos::staff_roles::{log, events}` keep their signatures.
  - The check:
    - **Site history** prints an unknown `resource_type` as plain text, so
      nothing breaks. Workflow rows now link to their post.
    - The security report lists only a fixed set of types, so it's
      unaffected.
    - The Ghost Admin API `/actions` endpoint now lists these too. That's
      intended: one audit log.
    - **The history retention setting now applies to both logs.** That's
      consistent for an audit log; none was promised to be kept forever.
    - The workflow history no longer travels in the "Site design" tool
      export. Full backups still carry it.
  - Verified:
    - `m0097` and `table_budget` pass on SQLite and MySQL.
    - admin-ui `history` 10, `permissions` 5 and `workflows` 5 all passed,
      with the old test themes linked in.
- 2026-12-18, **step 2.7 skipped** (285, no migration). The check
  answered "no".
  - `affiliate_orders` records attribution at checkout
    (`attach_order`).
  - A referral (money owed) is only created when the order is paid. Unpaid
    orders never become referrals.
  - Merging would put "maybe owed" rows into a table where every row means
    owed, and every total, payout and status filter would have to exclude
    them: rule 5.
  - Columns on `ecom_orders` would tie the shop to the affiliates app.
  - The table stays. Target is now ~261.
- 2026-12-18, **step 2.6 done** (286 → 285, migration 0096
  `ims_grade_scale_setting`).
  - `ims_grades` became the setting `ims_grade_scale`: a JSON array in
    `site_settings`, group `ims`, type `array`. No row means the default
    scale.
  - `repos::ims::{stored_scale, save_scale}` keep their signatures. The
    reader sorts highest first, since MySQL's `JSON_ARRAYAGG` doesn't
    guarantee order.
  - **Found:** tool exports never carried settings. Added to step 2.9.
  - Verified:
    - `m0096` passes on SQLite and MySQL. It covers a custom scale and a
      default scale (no row).
    - vuuut-db `ims` passes on SQLite. On MySQL it fails as before (line
      33, a program lookup; on the pre-existing list).
    - admin-ui `ims`: 4 of 4 passed, with the deleted test themes linked
      in temporarily (recipe in § Resuming elsewhere).
- 2026-12-18, **step 2.5 done** (286, no table change; migration 0095
  `event_ticket_lines`).
  - `event_registrations.lines` → `ticket_lines` (MySQL reserved word).
    The struct field was renamed too; the `Registration::lines()` method
    keeps its name.
  - Verified: `m0095`, `table_budget` and `tests/events.rs` pass on SQLite
    and MySQL. `events.rs` had 4 MySQL failures before this; it now passes
    in full.
- 2026-12-18, **step 2.4 done** (288 → 286, migration 0094
  `ecom_side_tables`).
  - `ecom_payment_products` → `ecom_products.polar_product`,
    `gumroad_product`.
  - `ecom_hosted_payments` → `ecom_orders.hosted_*`. The unique
    (provider, receipt) pair is now the unique index
    `ecom_orders_hosted_receipt`, so a receipt still settles an order only
    once. Orders that never used a hosted checkout have NULL in both
    columns.
  - `ecom_files.stored` → `stored_name` (MySQL reserved word). The Rust
    field was renamed too.
  - **`ecom_invoices` kept.** It's an invoice register that outlives
    orders, so invoice numbers are never reused. Target is now ~260.
  - MySQL row size: `ecom_orders` was ~25 KB of the 64 KB limit; the new
    columns add ~11 KB.
  - Verified:
    - `m0094` and `table_budget` pass on SQLite and MySQL.
    - vuuut-db: 265 of 265 passed.
    - admin-ui `ecom`: 11 passed. The 1 failure is the known deleted
      `plinth` test theme.
    - The headless Polar settle-once test passes.
- 2026-12-18, **step 2.3 done** (289 → 288, migration 0093 `gift_jobs`).
  - `gift_jobs(token, kind, due_at, sent_at, claimed_at, attempts,
    last_error)`, with primary key `(token, kind)`.
    - kind `'deliver'` was `scheduled_gift_deliveries`.
    - kind `'remind'` was `gift_reminders`.
    - The deliveries' `deliver_at` became `due_at`, and `last_attempt_at`
      became `claimed_at`.
  - The two workers keep their own claim windows (5 minutes and 1 hour) and
    timestamp formats. Only the table changed.
  - Callers: `vuuut-api/src/members.rs` (`gift_payment_completed`,
    `deliver_due_gifts`, `send_due_gift_reminders`) and `admin_rest.rs`
    (`flush_gift_deliveries`).
  - Verified:
    - `consolidation_migrations` (new `m0093`) and `table_budget` pass on
      SQLite and MySQL.
    - `dialect_coverage` and admin-ui `newsletter_send` pass.
    - vuuut-api lib: 226 passed.
- 2026-12-18, **step 2.2 done** (290 → 289, migration 0092
  `drop_article_gift_links`).
  - **Dropped, not moved.** The rows only hold a SHA-256 hash, so they could
    never be shown as a link again.
  - Nothing had written to the table since commit `731b010` (2026-10-31).
    Production started 2026-11-23, the dev database had 0 rows, and the
    export never carried the table. So no real site can have any.
  - `repos::gift_links` lost its legacy reads: the delete in `mint` and
    `revoke`, and the 64-character hashed-token branch in `valid`.
  - The headless test that seeded a legacy row now tests the same
    reset/revoke/integration flow without it.
  - Verified:
    - `consolidation_migrations` (new `m0092`), `table_budget` and
      `gift_concurrency` pass on SQLite and MySQL.
    - vuuut-api headless: 75 of 75 passed.
- 2026-12-18, **step 2.1 done** (291 → 290, migration 0091
  `one_signing_keys_table`).
  - The ActivityPub key is now row `'publication'` of `signing_keys`, next
    to the token key `'identity'`. Still two separate key pairs, read by id.
    That was the concern behind keeping the tables apart in 0007.
  - The two copy-pasted generate-on-first-use functions became one,
    `vuuut_api::identity::keypair(db, id)`. `federation::crypto::keys` calls
    it with `'publication'`, and `federation::network::signer` reads
    `signing_keys`.
  - Verified:
    - `consolidation_migrations` (new `m0091` test) and `table_budget` pass
      on SQLite and MySQL.
    - vuuut-db: 262 passed, 0 failed.
    - vuuut-api: lib 226 and headless 75, all passed.
- 2026-12-18, **phase 1 done** (295 → 291 tables, migrations 0089 + 0090).
  - **1a, 0089 `site_settings`.** `settings` keeps exactly Ghost 6.73's
    129 keys. The other 434 moved, row for row with their ids.
    - `vuuut_db::settings_store` routes by key: `GHOST_KEYS`, `table_for`,
      `READ_ALL` (both tables as one, minus secrets), and `get`, `put`,
      `remove`, `secret`, `set_secret`, `secret_or_create`.
    - Callers changed:
      - settings cache (load and write) and `repos::settings` (`all`,
        `upsert`)
      - `seed.rs` (defaults, `populate_missing_settings`, currency)
      - `transfer.rs`: export reads both tables as one `settings` list;
        import routes each row by key
      - `repos/actions.rs`, `repos/dummies.rs`
      - `vuuut-api/src/compat.rs`
      - Danger zone upload-link scan
    - **Danger zone keep-lists** ("delete all content" and "delete site")
      now include `site_settings`. Without that, either would have wiped
      every tool's settings.
    - `tests/settings_migrations.rs` now builds each upgrade at the version
      before its migration (`connect_test_at`) and runs the real path to
      the end, instead of replaying old SQL on a migrated database.
  - **1b, 0090: five config tables → `site_settings`** (`forms_config`,
    `crm_config`, `podcast_config`, `portfolio_config`, `cdn_config`).
    - Ordinary values became `forms_*`, `crm_config` and `cdn_*` rows.
    - Secrets became rows flagged `SECRET`: `forms_signing_secret`,
      `podcast_feed_secret`, `podcast_listener_salt`,
      `portfolio_unlock_secret`, `cdn_token`. These never reach the cache,
      `settings::all`, the Admin API or a theme.
    - `click_connection` was kept: its triggers on core tables need its row
      lock.
  - **Tests.** New: `tests/consolidation_migrations.rs` (0089, 0090,
    routing, secrets, first-use defaults). `pool::migrate_to(v)` added.
    - Full `vuuut-db` suite passed on SQLite.
    - On MySQL, the consolidation, budget, parity and settings-migration
      tests all pass. The two MySQL failures in the full suite are already
      known: the `mail_usage` deadlock, and `tests/affiliates.rs` (`find`
      returns None on MySQL; the affiliates repo doesn't touch settings).
    - Other crates (admin-ui, api, render, front, core) on SQLite: 68
      binaries, 1777 passed, 231 failed. **None from this work.** 226 fail
      in setup because commit `5714e69` on `main` deleted the test themes
      `atrium`, `plinth` and `sundial` that those tests still load. The
      other 5 are known failures (§ Known failures), including the two
      `languages_nav` tests, which fail the same way with phase 1 stashed.
  - The `migrations/README.md` gained the new rule: a new setting goes in
    `site_settings`.
- 2026-12-18, **phase 0 done** (295 tables, no migration added).
  - `crates/vuuut-db/tests/table_budget.rs`, five tests:
    - the budget (`BUDGET = 295`, an exact match)
    - every table has an owner (`CORE`, `snapshot::TOOL_GROUPS` or
      `SYSTEM_TOOL_TABLES`)
    - core is intact
    - the migrate-to-version helper works
    - both engines build the same tables and columns (MySQL only)
  - `pool::connect_test_at(v)` and `connect_in_memory_at(v)` build a database
    only up to migration `v`. `pool::migrator()` is public.
  - Snapshots now record `schema_version` (the ledger's highest version), so
    an old backup can be upgraded later.
  - **Found:** the MySQL migrations hadn't built past 0032 since the
    ecom-downloads migration. `ecom_files.stored` (0033) and
    `event_registrations.lines` (0053) are reserved words in MySQL. I quoted
    them in the MySQL twins only. That was safe because no MySQL database
    could ever have applied those files. All 88 now apply on MySQL, giving
    the same 295 tables and the same columns as SQLite.
  - **Still broken on MySQL at runtime** (not fixed): the repos use `stored`
    and `lines` unquoted. Rename both columns when ecom and events are
    consolidated (`stored` → `stored_name`, `lines` → `ticket_lines`).
  - **Found:** `migrations/README.md` names a `schema_parity` test that
    doesn't exist. The new parity test in `table_budget.rs` replaces it. Fix
    the README during the squash.
  - Full `cargo test -p vuuut-db` passed on SQLite.
- 2026-12-18: plan written.

---

## Rules

Decided by the user on 2026-12-18. Revised the same day after the review.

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
   prefix"). Reviews, Calendars and Maps already work this way.
5. **Never merge unlike rows to hit a number** (user, 2026-12-18). If a
   merge needs a long list of kinds, or mixes setup rows with records, it's
   wrong; leave the tables apart. Join tables, per-app records and child
   tables (sections → lessons → questions) are correct design and stay.
6. **Busy logs never share a table with the rows they count.** Votes,
   clicks, downloads, consents and impressions can reach millions of rows.
7. **Money stays in typed columns** (`*_cents` integers), never JSON.
8. **Old ids are kept.** When rows move to another table, they keep their
   `id`, so every foreign key pointing at them stays valid without rewriting.
9. **Squash last.** Squashing first would mean writing the new tables twice.
10. **This doc is kept up to date** at the end of every step.

### What a shared table needs

A table shared across apps (rule 4) breaks three things that today find an
app's data by **table prefix**:

- the portable export (`snapshot::TOOL_GROUPS`)
- demo-content removal (`snapshot::tool_table_shapes`, `dummy_items`)
- the Danger zone

So before the first shared table lands (step 2.10), export and demo removal
must learn **row filters**: a `TOOL_GROUPS` entry can name
`("categories", "app = 'booking'")` as well as whole tables. The Booking
export then carries its own categories. Without that, a Booking export would
point at category ids that aren't in it.

Today the existing shared tables (reviews, calendars, maps, people) are
exported whole as their own groups. That can stay. Row filters are needed
only where an app's rows can't be read without the shared ones.

---

## Targets

| Group | Removes | Steps |
|---|---|---|
| 1. Plain duplicates | 3 | 2.1–2.3 |
| 2. One-to-one side tables | 3 | 2.4–2.7 |
| 3. Audit logs Ghost already has | 2 | 2.8 |
| 4. The same table per app | 17 | 2.9–2.15 |
| 5. The same person stored twice | 5 | 2.16, 2.17 |
| **Total** | **30** | **291 → ~261** (planned; ~266 after the skips) |
| Migration files per engine | | 90 → ~45 (phase 3) |

Steps marked **check first** have a question to answer before writing the
migration. If the answer is "no", skip the step and log why. The number can
end a little above 260; that's fine.

---

## Phases

| Phase | What | Tables | Migrations |
|---|---|---|---|
| 0 | Guardrails: table-budget test, migrate-to-version helper, MySQL test box | 295 | — |
| 1 | `site_settings`: non-Ghost settings and the `*_config` tables | 295 → 291 | 0089, 0090 |
| 2 | The review: steps 2.1–2.17 below, safest first | 291 → ~260 | 1 per step |
| 3 | Squash 0001–last into ~45 files, plus the legacy runner | ~260 | ~45 |


### Phase 0: guardrails

- **0.1 Table budget test** (`crates/vuuut-db/tests/table_budget.rs`). Build a
  fresh in-memory database, count the tables, and fail if the count exceeds
  the number written in the test. Every step lowers that number. It also
  fails if a table appears without a known owner prefix, so new tools can't
  quietly bring the count back up.
- **0.2 Migrate-to-version helper.** sqlx's `Migrator` fields are public in
  0.8, so a test can run migrations up to N, insert fixture rows into the old
  tables, run N+1 and assert where the rows ended up. Every data-moving
  migration gets such a test.
- **0.3 MySQL test box.** A throwaway Homebrew `mysqld` on a temp datadir,
  port 13306. Don't use the user's own MySQL on :3306. Working commands
  (2026-12-18, MySQL 26.10):

      D=/tmp/vuuut-mysql-test; rm -rf $D; mkdir -p $D/data
      mysqld --no-defaults --initialize-insecure --datadir=$D/data --user=$(whoami)
      mysqld --no-defaults --datadir=$D/data --port=13306 --bind-address=127.0.0.1 \
        --socket=$D/mysql.sock --mysqlx=OFF --pid-file=$D/mysqld.pid \
        --log-error=$D/err.log --max-connections=500        # leave running
      mysql -uroot -h127.0.0.1 -P13306 -e "ALTER USER 'root'@'localhost' IDENTIFIED BY 'rootpw'; \
        CREATE USER 'root'@'127.0.0.1' IDENTIFIED BY 'rootpw'; \
        GRANT ALL ON *.* TO 'root'@'127.0.0.1' WITH GRANT OPTION;"

  Stop it with `kill $(cat /tmp/vuuut-mysql-test/mysqld.pid)`. Probing
  migration files with the `mysql` CLI gives false failures (it splits
  trigger bodies at `;`, and a bare `CREATE DATABASE` gets a different
  collation). Trust the sqlx path (`connect_test`) instead.


### Phase 1: `site_settings`

Done; see the progress log. In short: `settings` keeps only Ghost 6.73's 129
keys, and everything else lives in `site_settings`. All access goes through
`vuuut_db::settings_store` (`table_for`, `READ_ALL`, `get`, `put`,
`secret_or_create`, …). Rule for new code: a new setting key goes in
`site_settings` (also in `migrations/README.md`).

### Phase 2: the steps

In order. The early steps are small, touch little code and prove the recipe;
the shared-table steps come after the export row filters exist.

#### Group 1: plain duplicates (−3)

**2.1 `federation_keys` → `signing_keys`** (−1). Both have identical columns
(`id, private_pem, public_pem, created_at`) and each holds one key pair:
`signing_keys` id `'identity'` (`vuuut-api/src/identity.rs`),
`federation_keys` id `'publication'` (`vuuut-api/src/federation/crypto.rs`,
`network.rs`). Copy the row across and point the federation code at
`signing_keys`. Check `schema_kinds.rs`, and the export's secret blanking
(the private key must never be exported).

**2.2 Drop `article_gift_links`** (−1). An older form of gift links,
replaced by `gift_links` + `post_gift_links`. `repos/gift_links.rs` still
reads it as a fallback (the code calls it "legacy", around lines 62, 94 and
119). Move any rows into `gift_links` + `post_gift_links`. Check the hash
format first: the old table stores `token_hash`, the new one `token`. If old
links can't be moved because only the hash is known, keep a `token_hash`
column on `gift_links`. Then remove the fallback reads.

**2.3 `gift_reminders` + `scheduled_gift_deliveries` → `gift_jobs`** (−1).
Two near-identical queues keyed by the same gift token
(`vuuut-api/src/members.rs`, `spawn_gift_delivery`,
`send_due_gift_reminders`; also `admin_rest.rs`). New table:
`gift_jobs(token, kind 'deliver' | 'remind', due_at, sent_at, claimed_at,
attempts, last_error, last_attempt_at)`, primary key `(token, kind)`.
`deliver_at` becomes `due_at`.

#### Group 2: one-to-one side tables (−3)

**2.4 Shop side tables → columns** (−2), one migration:

- `ecom_payment_products (product_id, polar_product, gumroad_product)` →
  `ecom_products.polar_product`, `.gumroad_product`
  (`repos/payments.rs`).
- ~~`ecom_invoices`~~ **stays a table** (decided in 2.4, 2026-12-18). It is
  an invoice register, not a side table. An invoice outlives its order
  (no foreign key), so a deleted order's number is never reused: the next
  number is `MAX(seq) + 1` over every invoice ever issued. As columns on
  `ecom_orders`, deleting the newest order would hand its number out again.
- `ecom_hosted_payments (order_id, provider, product_id, checkout_id,
  checkout_url, receipt_id)` → `ecom_orders.hosted_provider`,
  `.hosted_product_id`, `.hosted_checkout_id`, `.hosted_checkout_url`,
  `.hosted_receipt_id`.
- Also rename `ecom_files.stored` → `stored_name` (MySQL reserved word; the
  repo fails on MySQL until this is done).

**2.5 `event_registrations.lines` → `ticket_lines`** (0 tables). MySQL
reserved word, as above. Small, but blocks events on MySQL.

**2.6 `ims_grades` → `site_settings`** (−1). The grade scale (letter,
min_percent, point, remark) is configuration, a handful of rows. It becomes
one `ims_grade_scale` setting holding a JSON array, sorted by
`min_percent`. Marks keep storing the score, not the letter, so nothing
points at grade ids (verify).

**2.7 `affiliate_orders` → `affiliate_referrals`** — **skipped** (2026-12-18, see the log). **Check first.**
`affiliate_orders (order_id, affiliate_id, visit_id, created_at)` records
which affiliate gets an order at checkout. Does a referral row always exist
for such an order? If yes, it is the referral with `kind = 'order'` and
`reference = order_id`. If attribution is recorded before the referral
exists (for example, unpaid orders), keep the table and log why.

#### Group 3: audit logs Ghost already has (−2)

**2.8 `workflow_events` + `permission_events` → `actions`** (−2). Ghost's
`actions` table is the site's audit log: `resource_id, resource_type,
actor_id, actor_type, event, context, created_at`.

- `workflow_events (post_id, actor_id, kind, detail)` → `resource_type
  'workflow'`, `resource_id = post_id`, `event = kind`, `context = detail`.
- `permission_events (actor_id, actor_name, action, subject, detail)` →
  `resource_type 'staff_role'`, `event = action`, `context` = JSON of
  subject, detail and actor_name.

**Check first:** what Ghost's History view (Settings → History) lists. If
it shows every `actions` row, the new rows appear there too. That's
probably desirable, but make sure it renders them and doesn't crash on an
unknown `resource_type`. Also check the actions retention setting doesn't
delete the permission log sooner than the Permissions tool promises.

#### Group 4: the same table per app (−17)

**2.9 Export and demo row filters.** No tables change. Teach
`snapshot::TOOL_GROUPS`, demo removal and the Danger zone to take
`(table, filter)` pairs, as described in § What a shared table needs. Test:
exporting one app from a shared table carries only that app's rows, and
importing it doesn't touch other apps' rows.

**Also in 2.9: tool exports must carry the tool's settings.** Today a
tool export holds only tables, never `site_settings` rows. Phase 1 moved
forms, CRM, podcast, portfolio and CDN config into settings, and 2.6 moved
the IMS grade scale, so those no longer travel with a tool export. Fix: each
`TOOL_GROUPS` entry also names its settings group (`ims`, `forms`, `crm`,
…). The export carries that group's rows from `site_settings`, **except
rows flagged `SECRET`**, and import upserts them by key. Test it with the
grade scale and forms config.

**2.10 `categories`** (−6). Seven per-app category tables with the same
shape (`id, name, slug, description, tint, sort_order, created_at,
updated_at`, sometimes `image`):

| Old table | `app` | Pointed at by |
|---|---|---|
| `booking_categories` | `booking` | `booking_services.category_id` |
| `directory_categories` | `directory` | `directory_listings.category_id` |
| `job_categories` | `jobs` | `jobs.category_id`, `job_alerts.category_id` |
| `lms_categories` | `lms` | `lms_courses.category_id` |
| `portfolio_categories` | `portfolio` | `portfolio_project_categories.category_id` |
| `property_types` | `properties` | `properties.type_id` |
| `notice_categories` | `notices` | `notices.category_id`; also has `board_id` |

New table: `categories(id, app, board_id, name, slug, description, tint,
image, sort_order, created_at, updated_at)`. `board_id` is used only by
notices; give it a clearer general name if one fits, such as `scope_id`.

Slugs: `UNIQUE (app, slug)` for most apps. Notice-board categories are
unique per board. A NULL `board_id` makes a three-column unique index
useless, so store `''` instead of NULL for the other apps, or check
uniqueness in the repo. Decide during the step and log it.

Also update: theme `{{#get}}` resources that read categories, demo
generators, the tool finder, and every `*_categories` string in
`vuuut-front` and `vuuut-render`.

**2.11 `community_follows` + `community_blocks` → `community_relations`**
(−1). Same shape: (member, member, created_at). New table has a `kind`
column (`'follow'` | `'block'`) and primary key `(kind, from_id, to_id)`.

**2.12 Federation follows** (−2). `federation_followers`,
`federation_following` and `federation_blocks` all key on `actor` → one
`federation_relations(kind, actor, inbox, follow_id, accepted,
created_at)`, primary key `(kind, actor)`.

**2.13 Likes, reports and notifications shared by community and forums**
(−3). Each pair has the same meaning:

- `community_likes` + `forum_likes` → `network_likes(app, post_id,
  member_id, created_at)`
- `community_reports` + `forum_reports` → `network_reports(app,
  target_kind, target_id, reporter_id, reason, status, note, created_at,
  resolved_at)`. A forum report is `target_kind 'post'`.
- `community_notifications` + `forum_notifications` →
  `network_notifications(app, member_id, actor_id, kind, post_id, topic_id,
  group_id, thread_id, read_at, created_at)`

Ghost's `comment_likes` and `comment_reports` stay: they're Ghost's tables
(rule 1). The Moderation tool reads every report source, so update it too.

**Naming (user, 2026-12-18): `network_*`.** Not `member_*`, which sits too
close to Ghost's `members_*`. The `network_` prefix belongs to these shared
tables; the Social network app keeps its `community_` tables.

**2.14 Enquiries → `form_submissions`** (−3). **Check first.**
`portfolio_enquiries`, `property_enquiries` and `podcast_requests` are form
posts that the Enquiries tool already lists next to `form_submissions`.
`form_submissions` has `data` (JSON), `status`, `member_id`, `page_path`.
Moving them needs `app`, `target_id` (property, show), `agent_id` and
`note` columns. The question is whether anything **filters or sorts** on
fields that would end up inside the JSON. For example, property enquiries
are routed to an agent, and that filter must stay a real column. If one of
the three needs too many typed columns, leave that one out and log why.

**2.15 Link tracking** (−2). **Check first.** `automation_links` +
`automation_link_clicks` do the same job as `newsletter_links` +
`newsletter_clicks` (rewrite a link, count its clicks), once for
automation emails and once for newsletters. Neither pair is a Ghost table.
Merge if the redirect handler and stats can tell the two apart with a
`source` column and a nullable `revision_id` / `email_id`. If the hot
redirect path gets more complex, skip it.

#### Group 5: the same person stored twice (−5)

Do these last: they touch the most code.

**2.16 One member profile** (−1). `community_profiles` and
`forum_profiles` are both "this member's public profile", keyed by
`member_id`: name, avatar, bio, status and counters. Merge into
`network_profiles(member_id, handle, display_name, avatar, cover, bio,
headline, title, signature, location, website, fields, status, …)`. Keep
the counters per app (`community_post_count`, `forum_post_count`, …), since
they mean different things. `forum_profiles.username` and
`community_profiles.handle` are one thing: decide which wins on a clash.
Named `network_profiles` (see 2.13).

**2.17 `people` is the only profile** (−4). Today five app tables copy a
person's profile (name, photo, bio, email, phone) and a `person_id` links
them to `people`. `repos/people.rs` keeps the copies in step
("mirror columns", `after_app_save`). That is the clearest duplication in
the schema.

| Old table | App-only fields |
|---|---|
| `booking_staff` | hours, tint, status |
| `ims_staff` | designation, department_id, kind, qualifications, specialisation, joined_on, public |
| `podcast_people` | links |
| `portfolio_team` | role, links |
| `property_agents` | agency, license, languages, mobile |

New table: `people_roles(id, person_id, app, title, status, sort_order,
department_id, data, created_at, updated_at)`. `id` is the **old app row's
id** (rule 8), so `booking_bookings.staff_id`,
`booking_service_staff.staff_id`, `ims_sections.teacher_id`,
`ims_subjects.teacher_id`, `ims_timetable.teacher_id`,
`properties.agent_id`, `property_enquiries.agent_id` and
`podcast_credits.person_id` keep working.

- Fields anything **filters, sorts or joins on** get real columns
  (`department_id`, `status`, `sort_order`). The rest go in `data` (JSON).
- **Slugs:** public pages such as `/agents/<slug>/` use the app table's slug
  today. Use `people.slug` and check for clashes between apps during the
  migration. Log what was done.
- **Merging profiles:** where the app row and its `people` row differ (the
  mirror drifted), `people` wins. Log how many differed on the dev database.
- The mirror code in `repos/people.rs` and each app's save path goes away.

**Fallback** if one app's fields don't fit: keep that app's table, but drop
its copied profile columns, so it holds only `person_id` plus the app-only
fields. That still removes the duplication, just not the table.

#### Dropped from the old plan

These old-plan merges were dropped because they put unlike rows in one
table (rule 5):

- IMS 16 → 5, LMS 9 → 3, shop 17 → 7, booking 6 → 2, properties 9 → 4,
  podcast 9 → 5, portfolio 11 → 4, CRM 9 → 4, events 4 → 3, community
  12 → 5, forums 10 → 4, jobs 5 → 3, affiliates 8 → 3, live chat 6 → 3
- tools: builder layouts + templates, notice boards + categories, notices +
  files, polls votes + picks, permissions assignments + overrides,
  workflow items + checks and notes + events

Their tables were each checked in the review and are correct as they are:
child tables, join tables, logs and per-app records.

### Phase 3: squash (done 2026-12-19)

Done as planned below, with three changes, all logged in § Progress log:
the generator is a Rust test (`crates/vuuut-db/tests/squash.rs`), not
`squash.py`; 49 files rather than ~45 (the user: "you can decide"), each
with a one-word name (the user's rule); and old backups need no special
handling, because the squashed schema is identical to the 0105 one.


**Goal:** about 45 files per engine, numbered from **1001** so old and new
ledgers can never be confused. Proposed files:

- `1001`–`1009` core, by subject, as today's 0001–0009
- `1010` core additions from 0012–0088 that are not a tool or app (SEO,
  multilingual, security, backups, images, admin address, sidebar settings…)
- `1011` `site_settings` and its seeded rows
- `1012`–`1030` tools, grouped by family where small (design, marketing,
  site, staff…)
- `1031`–`1045` apps, one file each

**How the files are made:** never by hand. A script
(`migrations/squash.py`) builds a fresh database from the old migrations,
then writes each table's final `CREATE TABLE`, indexes and triggers, plus the
rows the migrations seeded, into the file that owns that table. SQLite DDL
comes from `sqlite_master`. MySQL DDL comes from `SHOW CREATE TABLE` on a
MySQL built the same way. Generating from the built database keeps the column
order identical to what existing sites have.

**Check:** a test builds one database from the legacy files and one from the
squashed files, then compares the schema (tables, columns, types, defaults,
indexes, triggers, foreign keys) and the seeded rows (ignoring random ids and
timestamps). They must be identical, on both engines.

**Existing databases** (dev, and every pro tenant: SQLite, last deployed at
0078 on 2026-12-12) have a ledger of old versions, and sqlx refuses to run
when the ledger lists versions it has no file for. The plan:

- The old migrations are kept as **one archive file per engine**,
  `migrations/legacy/sqlite.sql` and `mysql.sql`. Each old migration sits
  under a marker line, `-- legacy: 0042 ecom_product_links`.
- `pool::migrate` runs a **legacy step** before sqlx. If the ledger holds any
  version below 1000, it applies each archived migration the ledger lacks, in
  order, recording each one. Then, in one transaction, it replaces all old
  ledger rows with the new versions and the checksums sqlx expects (taken
  from the embedded `Migrator`). Then sqlx runs normally.
- Because every step is recorded, a crash halfway resumes cleanly. A tenant
  that has sat at 0060 for months works the same as one at the last version.
- **The archive can be deleted** in a later release, once every known
  database has a 1000+ ledger. Check on the VPS:
  `select min(version) from _sqlx_migrations`.

**Old backups:** a snapshot taken before a consolidation step names tables
that no longer exist. Today `snapshot::restore` silently skips those, which
would lose that tool's data without a word. Fix this before the
first step that drops a table: `restore` should refuse a backup that names tables the
database lacks, with a clear message. Better still, it could restore into a
scratch database built to the backup's schema, migrate that forward, and copy
across. Backups will need to record their migration version for that (decide
when it's reached, and log the decision here).

---

## Step recipe

Do these in order for each step. Don't skip the log entry.

1. **Inventory.** `grep -rn '<old_table>' crates` for every old table: SQL,
   string literals, tests, `TOOL_GROUPS`, `TRIGGER_TARGETS`, demo/sample
   loaders, `settings/danger.rs`, `settings/advanced.rs`, `tool_finder.rs`,
   dashboard, theme `{{#get}}` resources in `vuuut-front`/`vuuut-render`.
   Grep for the table name as a plain string too, not only in SQL: some code
   switches on table names (`people.rs` app list, `reviews.subject`,
   `map_places.app`). Answer the step's **check first** question here. Note
   anything surprising in the log.
2. **Pull stray SQL into the repo.** Any query on these tables outside the
   owning `crates/vuuut-db/src/repos/<x>.rs` becomes a repo function first,
   with behaviour unchanged. Build and test that before touching the schema.
3. **Write the migration**, `migrations/sqlite/10NN_<name>.sql`, plus its
   hand-written MySQL twin (`translate.py` must not be run; it's broken).
   Create or alter the new table, `INSERT … SELECT` the old rows across
   **keeping their ids**, then drop the old tables. Indexes come after the
   copy. MySQL DDL isn't transactional, so drop last.
4. **Migration test** in `tests/consolidation_migrations.rs`. Use
   `connect_test_at(N-1)`, insert rows into every old table, then
   `pool::migrate_to(N)` and assert where they landed and that foreign keys
   still resolve. Run on SQLite always, and on MySQL when the box is up.
5. **Rewrite the repo** against the new table. Keep the same public
   functions where possible.
6. **Update the side lists:** `TOOL_GROUPS`, `TRIGGER_TARGETS`, danger
   zone, advanced settings, tool finder, demo loaders, `schema_kinds` (date
   and boolean columns, see `migrations/column_kinds.py`), and in
   `tests/table_budget.rs` the `BUDGET` number plus the `CORE` /
   `SYSTEM_TOOL_TABLES` lists.
7. **Test:** `cargo test -p vuuut-db --no-fail-fast`, the affected test
   files in `vuuut-admin-ui/tests` and `vuuut-api/tests`, and
   `table_budget` (both engines). Then one release build and a look at the
   affected admin screens and public pages on the dev site
   (`./run.sh restart`). Use `CARGO_INCREMENTAL=0` for test runs, and
   `rm -rf target/debug` before a release build if disk is tight.
8. **Log it** in § Progress log: date, tables before → after, migration
   number, what was verified, surprises. Update the Status table (next step,
   counts, next free number).

Known failures that are not regressions are in § Known failures. Don't
chase them.

---

## Risks

- **Live data.** Pro tenants (pro.dripthemes.com: dripthemes, themespal;
  SQLite, last deployed at 0078) migrate lazily, at their next request after
  a restart. A wrong migration damages real sites. Every data-moving
  migration needs its migration test. Before deploying, take a VPS backup as
  in the deploy memory.
- **MySQL DDL isn't transactional.** A MySQL migration that fails halfway
  leaves half-built tables. Create before copy, copy before drop.
- **Shared tables and the export** (§ What a shared table needs): if step
  2.9 is skipped, app exports silently lose their categories.
- **Old backups** (see phase 3).
- **Steps 2.16 and 2.17 touch the most code** (people mirrors across five
  apps, two apps' profile pages). Do them last, when the recipe is routine.

## Known failures (not regressions)

After the end-of-phase-2 fix pass (2026-12-18), only these remain:

- `vuuut-admin-ui` `dummies::theme_files::tests::bundled_theme_demos_are_discovered_with_their_manifests`:
  looks for atrium/plinth in `content/themes`; point its `bundled()` at
  `tests/fixtures/themes` too. Left alone because the user is editing
  that file.
- `vuuut-render` gscan tests: a shared-tempdir flake on full runs (passes
  alone).
- 13 of 14 in `koenig-saving.cjs` (JS, not part of the cargo runs).

Everything else listed here before is fixed; see the fix-pass entry in the
progress log. MySQL: every `vuuut-db` test passes.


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

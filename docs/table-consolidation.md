# Table consolidation

Cut vuuut's database from **295 tables to about 200**, and its migrations from
**88 files per engine to about 45**, without losing data on any existing site.

This is a long, multi-step job. **This file is the plan and the progress log
in one.** It is updated at the end of every step, so work can stop at any
point and be picked up again from here alone.

> **To resume:** read [§ Status](#status) for where things stand and what is
> next, then the step's entry in [§ Per tool and app](#per-tool-and-app) and the
> [§ Step recipe](#step-recipe). Before trusting the log, re-check the live
> table count (command in § Status).

---

## Status

| | |
|---|---|
| **Current phase** | 1, `vuuut_settings` (phase 0 done) |
| **Next step** | 1.1: inventory every non-Ghost settings key and every reader/writer of the settings tables |
| **Tables now** | 295 (+ `_sqlx_migrations`) |
| **Migration files now** | 88 per engine (0001–0088) |
| **Next free migration number** | 0089 |
| **Last updated** | 2026-12-18 |

Count the tables in the dev database:

    sqlite3 content/data/ghost-dev.db "select count(*) from sqlite_master \
      where type='table' and name not like 'sqlite_%' and name<>'_sqlx_migrations'"

Count the tables a fresh database gets (what the guard test checks):

    CARGO_INCREMENTAL=0 cargo test -p vuuut-db --test table_budget

The same on MySQL, which also runs the engine-parity check. This needs the
throwaway MySQL server (§ Phase 0.3):

    GHOST_TEST_MYSQL_URL='mysql://root:rootpw@127.0.0.1:13306' \
      CARGO_INCREMENTAL=0 cargo test -p vuuut-db --test table_budget

### Progress log

Newest first. Each entry: date, step, tables before → after, migration
number, what was verified, anything surprising.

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

## Rules (decided by the user, 2026-12-18)

1. **Core stays as it is.** Migrations 0001–0009 (Ghost's own schema plus
   Social web and automations): 112 tables, not touched.
2. **Settings that aren't Ghost's leave Ghost's `settings` table** and go into
   their own table, `vuuut_settings`. The tools' `*_config` tables go there
   too.
3. **A tool gets 1–2 tables.** More only if it is genuinely complex.
4. **An app gets 2–5 tables.** More only if it is genuinely complex.
5. **Migrations go from 88 files to 40–50.**
6. **This doc is kept up to date** as the work goes.

Rules added during planning, and why:

7. **Every tool and app keeps its own table-name prefix. No tables shared
   across apps** (one categories table, one likes table, and so on). The
   portable export (`snapshot::TOOL_GROUPS`), demo-content removal
   (`snapshot::tool_table_shapes`) and the Danger zone all find an app's data
   by table prefix. A shared table would break all three and couple apps that
   are deliberately separate. The one exception is `vuuut_settings` (rule 2).
8. **Busy logs never share a table with the rows they count.** Votes, clicks,
   downloads, consents and impressions can reach millions of rows. Merging
   them with the handful of setup rows would slow every admin screen.
9. **Money stays in typed columns.** Order totals, invoices, payments and
   payouts keep real `*_cents` integer columns, never JSON.
10. **The squash runs last.** Squashing first would mean writing the new
    tables twice. Squashed last, the final files create the final schema
    directly.

---

## Targets

| Group | Now | Target |
|---|---|---|
| Core (0001–0009) | 112 | 112 |
| `vuuut_settings` | 0 | 1 |
| Tools | 50 | 38 |
| Apps | 133 | 51 |
| **Total** | **295** | **202** |
| Migration files per engine | 88 | ~45 |

The user originally asked for 50–60 tables. Under rules 1–9 that isn't
possible: the core alone is 112, and Ghost itself has 100 (6.72.0
`schema.js`). The 202 figure follows from the rules. It isn't a goal in its
own right.

---

## How merged tables are built (the pattern)

When several old tables become one, the new table is the **sparse union** of
their columns, plus one discriminator column:

- **`entity TEXT NOT NULL`** says which old table a row came from, for example
  `'course'` or `'category'`. It's called `entity` because `kind` is already a
  real column in many of these tables (`ads.kind`, `lms_lessons.kind`,
  `community_posts.kind`, …) and keeps its meaning.
- **Every merged table has `id TEXT PRIMARY KEY`.** Old ids are copied as-is,
  so every foreign key pointing into a merged table stays valid. Old tables
  keyed some other way (`community_profiles.member_id`,
  `builder_layouts.post_id`, `media_meta.path`, `staff_roles.slug`, link
  tables keyed by two ids) get a new `id`, and their old key becomes a unique
  index that includes `entity`.
- **Columns stay typed.** A column two old tables shared with the same meaning
  becomes one column. One only a single old table had stays, nullable. JSON
  `data` columns are only for long tails that nothing filters or sorts on.
  This keeps indexes and money columns real, and changes the repos as little
  as possible: mostly `FROM` and an `entity = ?` filter.
- **A unique index includes `entity`:** `UNIQUE (entity, service_id,
  staff_id)`. Other entities leave those columns NULL, and both engines allow
  repeated NULLs in a unique index. So this works without partial indexes,
  which MySQL lacks.
- **Parents inside the same table** (a lesson's section, a reply's topic) use
  `parent_id REFERENCES <same table>(id) ON DELETE CASCADE`. Both engines
  support self-referencing foreign keys with cascade.
- **MySQL row size:** every `VARCHAR(n)` counts `n * 4` bytes toward the
  65,535-byte row limit. In a wide union, prefer `MEDIUMTEXT` for long
  free-text columns (stored off-page). Check with the MySQL run before calling
  a step done.
- **Repos keep their public functions.** Callers in `vuuut-admin-ui`,
  `vuuut-api`, `vuuut-front` and `vuuut-render` shouldn't notice. Where a
  caller runs raw SQL against an old table, that SQL moves into the repo first
  (see the recipe).

---

## Phases

| Phase | What | Tables | Migrations |
|---|---|---|---|
| 0 | Guardrails: table-budget test, migrate-to-version test helper, MySQL test box | 295 | — |
| 1 | `vuuut_settings`: non-Ghost settings keys + `*_config` tables + `cdn_config` + `click_connection` | 295 → ~287 | 1 |
| 2 | Tools, one per step, smallest first | → ~275 | 1 per tool |
| 3 | Apps with no live data first, then apps with data | → 202 | 1 per app |
| 4 | Squash 0001–last into ~45 files, plus the legacy runner | 202 | ~45 |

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

### Phase 1: `vuuut_settings`

- Same shape as `settings` (`id, group, key, value, type, flags,
  created_at, created_by, updated_at, updated_by`), so `SettingsCache` loads
  both with the same decoding.
- **Which keys move:** every key not in Ghost's 107 (the `settings` object in
  `crates/vuuut-db/src/ghost_schema.json`). The dev database has 563 rows, so
  about 456 move.
- **Routing:** `SettingsCache::load` reads both tables. `set`/`set_many` and
  `repos::settings::upsert` write to `settings` if Ghost knows the key, else
  to `vuuut_settings`. Readers don't change.
- **The config tables** (`forms_config`, `crm_config`, `podcast_config`,
  `portfolio_config`, `cdn_config`, `click_connection`) become rows under
  their tool's group, with a JSON `object` value or one key per column. Their
  repos read and write through the settings cache. Secrets stay secrets: the
  portable export's `secret_column` rule must still blank them, so check
  `dump_tools`.
- **Also update:** `default-settings.json` (fresh installs),
  `transfer.rs` (content export and import carry vuuut settings),
  `ghost_compat.rs` (already drops unknown keys, so nothing to do but test),
  `settings/advanced.rs` and `settings/danger.rs` table lists, and
  `vuuut-api/src/compat.rs`.
- **Trap (dev-traps memory):** a new settings key needs a row before
  `SettingsCache::set` can write it. That rule now applies to whichever table
  owns the key.

### Phase 2 and 3: per tool and app

See the next section for each one's mapping. Order: tools first, smallest and
least-used first, so the recipe gets proven on easy cases. Then apps whose
tables are empty on the dev database (ims, forums, podcast, portfolio, lms,
booking, jobs, events, support, community, properties, directories). Then
apps with real data on pro tenants (ecom, crm, affiliates) last, when the
recipe is boring.

### Phase 4: squash

**Goal:** about 45 files per engine, numbered from **1001** so old and new
ledgers can never be confused. Proposed files:

- `1001`–`1009` core, by subject, as today's 0001–0009
- `1010` core additions from 0012–0088 that are not a tool or app (SEO,
  multilingual, security, backups, images, admin address, sidebar settings…)
- `1011` `vuuut_settings` and its seeded rows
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
would lose that tool's data without a word. Fix this in phase 0 or before the
first tool step: `restore` should refuse a backup that names tables the
database lacks, with a clear message. Better still, it could restore into a
scratch database built to the backup's schema, migrate that forward, and copy
across. Backups will need to record their migration version for that (decide
when it's reached, and log the decision here).

---

## Per tool and app

The `entity` values are the old table names minus the prefix, singular.
"→ settings" means `vuuut_settings`, done in phase 1.

### Tools (50 → 38)

| Tool | Old tables | New tables | Notes |
|---|---|---|---|
| Ads | `ads`, `ad_advertisers`, `ad_daily` | `ads` (entity ad / advertiser), `ad_daily` | daily stats stay apart (rule 8) |
| Announcements | `announcements` | same | — |
| Builder | `builder_layouts`, `builder_templates`, `builder_revisions` | `builder_items` (layout / template), `builder_revisions` | layout's `post_id` becomes unique with entity |
| Caching | `cdn_config` | → settings | 0 tables |
| Calendars | `calendars`, `calendar_entries` | same | already 2 |
| Click | `click_connection`, `click_outbox` | `click_outbox` | connection → settings. Outbox is a trigger target, and its triggers live in core tables: keep the triggers exactly |
| Cookies | `cookie_declarations`, `cookie_consents` | same | consents are a log |
| Custom fields | `custom_field_groups` | same | — |
| Demo content | `dummy_batches`, `dummy_items` | same | rename to `demo_*`? Only if it's free. Not worth a migration of its own |
| Firewall | `firewall_rules` | same | — |
| Forms | `forms`, `form_submissions`, `forms_config` | `forms`, `form_submissions` | config → settings |
| Maps | `maps`, `map_places` | same | — |
| Media | `media_meta` | same | — |
| Menus | `mega_menus` | same | — |
| Moderation | `moderation_marks` | same | — |
| Notices | `notice_boards`, `notice_categories`, `notices`, `notice_files` | `notice_boards` (board / category), `notices` (notice / file) | a file is a child row of its notice (`parent_id`) |
| People | `people` | same | — |
| Permissions | `staff_roles`, `staff_role_assignments`, `staff_user_overrides`, `permission_events` | `staff_roles`, `staff_access` (assignment / override / event) | role key `slug` gets an `id` |
| Polls | `polls`, `poll_votes`, `poll_picks` | `polls`, `poll_votes` (vote / pick) | a pick is a child row of its vote |
| Popups | `popups`, `popup_leads` | same | — |
| Reviews | `reviews` | same | — |
| Search | `search_queries` | same | — |
| Sliders | `sliders` | same | — |
| Social media | `social_accounts`, `social_shares` | same | — |
| Tables | `data_tables` | same | — |
| Workflows | `workflow_items`, `workflow_checks`, `workflow_notes`, `workflow_events` | `workflow_items` (item / check), `workflow_log` (note / event) | — |

Tools with work to do: ads, builder, caching, click, forms, notices,
permissions, polls, workflows. Everything else is already within the rule.

### Apps (133 → 51)

| App | Old (n) | New tables (entities) |
|---|---|---|
| **Shop** `ecom_` | 17 | `ecom_catalog` (product, variant, file, collection, collection_product, discount, shipping_rate; `payment_products` becomes product columns) · `ecom_orders` (order, cart; invoice number + hosted-payment fields become order columns) · `ecom_order_lines` (item, download grant) · `ecom_customers` · `ecom_log` (order event, download) — **5** |
| **Institute** `ims_` | 16 | `ims_units` (session, department, program, section, subject, grade, fee_plan, exam, period) · `ims_people` (student, staff, application) · `ims_records` (attendance, mark) · `ims_ledger` (invoice, payment) — **4** |
| **Courses** `lms_` | 9 | `lms_courses` (course, category) · `lms_content` (section, lesson, question) · `lms_learning` (enrollment, progress, attempt, submission) — **3** |
| **Booking** `booking_` | 6 | `booking_setup` (category, service, staff, service_staff) · `booking_bookings` (booking, time_off) — **2** |
| **Properties** | 9 | `properties` (listings, unchanged name) · `property_setup` (type, agent) · `property_feeds` (feed, idx_run) · `property_leads` (enquiry, saved_search, alert, favorite) — **4** |
| **Podcast** `podcast_` | 9 | `podcast_shows` (show, person, sponsor, credit, episode_sponsor) · `podcast_episodes` · `podcast_activity` (download, request); config → settings — **3** |
| **Portfolio** `portfolio_` | 11 | `portfolio_projects` · `portfolio_items` (category, service, client, team, entry, skill, project_category, project_service) · `portfolio_enquiries`; config → settings — **3** |
| **CRM** `crm_` | 9 | `crm_contacts` (contact, company) · `crm_deals` · `crm_activity` (activity, event) · `crm_flows` (journey, journey_run, segment); config → settings — **4** |
| **Events** | 4 | `events` (unchanged) · `event_setup` (venue, ticket) · `event_registrations` — **3** |
| **Social network** `community_` | 12 | `community_profiles` · `community_groups` · `community_posts` (post, like, report) · `community_relations` (follow, block, group_member, notification) · `community_messages` (thread, thread_member, message) — **5** |
| **Forums** `forum_` | 10 | `forum_forums` · `forum_topics` · `forum_posts` (post, like, bookmark, report) · `forum_members` (profile, read, subscription, notification) — **4** |
| **Jobs** | 5 | `jobs` (unchanged) · `job_setup` (category, company) · `job_people` (application, alert) — **3** |
| **Affiliates** | 8 | `affiliates` (affiliate, creative) · `affiliate_links` (link, click_day) · `affiliate_activity` (visit, referral, order, payout) — **3** |
| **Live chat** `support_` | 6 | `support_chats` (visitor, conversation, presence) · `support_messages` · `support_library` (article, canned) — **3** |
| **Directory** `directory_` | 2 | unchanged — **2** |

Totals: 133 → 51.

**Cross-app links to keep working.** These columns point into tables that
move, and must point at the same ids afterwards:

- `person_id` on the five staff-like tables → `people`
- `calendar_id` on booking and events → `calendars`
- `map_places.app` / `item_id` → app rows
- `reviews.subject` / `subject_id` → app rows
- `ims_subjects.lms_course_id`
- `ims_fee_plans.product_id`
- `lms_courses.product_id`
- `affiliate_orders.order_id`
- `ecom_*` order ids used by ims payments and lms enrollments

Ids are copied unchanged, so the values stay right. But any code that names
the **table** (`subject = 'lms_courses'`, `app = 'booking'` lookups that
switch on table names) must be found and updated. Grep for each old table
name as a string literal, not just in SQL.

---

## Step recipe

Do these in order for each tool or app. Don't skip the log entry.

1. **Inventory.** `grep -rn '<old_table>' crates` for every old table: SQL,
   string literals, tests, `TOOL_GROUPS`, `TRIGGER_TARGETS`, demo/sample
   loaders, `settings/danger.rs`, `settings/advanced.rs`, `tool_finder.rs`,
   `dashboard`, theme `{{#get}}` resources in `vuuut-front`/`vuuut-render`.
   Note anything surprising in the log.
2. **Pull stray SQL into the repo.** Any query on these tables outside
   `crates/vuuut-db/src/repos/<x>.rs` becomes a repo function first, with
   behaviour unchanged. Build and test that before touching the schema.
3. **Write the migration**, `migrations/sqlite/00NN_<x>_tables.sql`, plus its
   hand-written MySQL twin (`translate.py` must not be run; it's broken).
   Create the new tables, `INSERT … SELECT` every old table across (set
   `entity`, generate ids for rows that had none), then drop the old tables.
   Indexes and foreign keys come after the copy.
4. **Migration test** with the migrate-to-version helper: rows of every old
   table in, the right rows out, foreign keys intact. SQLite always, MySQL
   when the box is up.
5. **Rewrite the repo** against the new tables. Same public functions.
6. **Update the side lists:** `TOOL_GROUPS` (prefixes), `TRIGGER_TARGETS`,
   danger zone, advanced settings, tool finder, demo loaders, `schema_kinds`
   (date and boolean columns, see `migrations/column_kinds.py`), and the
   budget number in `table_budget.rs`.
7. **Test:** `cargo test -p vuuut-db`, the tool's own test files in
   `vuuut-admin-ui/tests` and `vuuut-api/tests`,
   `table_budget` (both engines). Then one release build and a look at the tool's admin
   screen and public pages on the dev site (`./run.sh restart`).
   `CARGO_INCREMENTAL=0` for test runs. `rm -rf target/debug` before a
   release build if disk is tight.
8. **Log it** in § Status: date, tables before → after, migration number,
   what was verified, surprises. Update the Status table (next step, counts,
   next free number).

Known failures that are not regressions are listed in the dev-traps memory
and in § Known failures below. Don't chase them.

---

## Risks

- **Size of the job.** About 337k lines of Rust. SQL is spread across
  `vuuut-admin-ui` (83 files), `vuuut-api` (52) and `vuuut-db` (94). Step 2 of
  the recipe is where the time goes.
- **Live data.** Pro tenants migrate lazily, at their next request after a
  restart. A wrong migration damages real sites. Every data-moving migration
  needs its migration test, and before deploying any of this, take a VPS
  backup as in the deploy memory.
- **MySQL DDL isn't transactional.** A MySQL migration that fails halfway
  leaves half-built tables. Write each MySQL migration so it can be re-run:
  create the new tables before dropping the old ones, and drop last.
- **Wide unions on MySQL** can hit the row-size limit (see the pattern).
- **Old backups** (see Phase 4).

## Known failures (not regressions)

Copied from the dev-traps memory on 2026-12-18:
`mail_usage::tests::simultaneous_reservations_never_exceed_the_limit` (MySQL),
`tests::admin_branding_uses_the_current_site_name_and_escapes_html`,
13 of 14 in `koenig-saving.cjs`, `ecom::tests::addresses_are_cleaned_and_checked`,
`vuuut-render` `ghost_head_emits_the_essential_tags`,
`tests/dummies.rs` full-demo Tags 5 vs 6 flake,
tests needing `content/themes/source` (symlink it in for a run).

## Decisions log

- 2026-12-18: core (0001–0009) stays. Tools 1–2, apps 2–5. Non-Ghost
  settings move to `vuuut_settings`. No cross-app shared tables (rule 7).
  Squash last, with a legacy archive (phase 4).

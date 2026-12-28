# Development

How Vuuut is put together, what it implements, and how to test it. For a
new admin tool, read [How to add an admin module](module-pattern.md); for
themes, [Theme development](themes/README.md).

## What's implemented

| Area | Status |
|---|---|
| Theme engine (Handlebars) | ✅ layouts (`{{!< default}}`), theme partials override builtins, `@site`/`@config` data, `{{^helper}}` inverted sections, ~40 helpers incl. `foreach`, `content`, `excerpt`, `img_url`, `date`, `is`, `has`, `pagination`, `ghost_head`/`ghost_foot`, `asset` fingerprinting, `tags`/`authors`, `navigation`, `{{#get}}` with NQL filters + `{{path}}` interpolation, `prev_post`/`next_post`, `match`, `plural`, `t` |
| Dynamic routing | ✅ `content/routes.yaml` (routes/collections/taxonomies, permalinks, `/page/N/`, RSS mounts), `content/redirects.yaml` (301/302 + regex + `$n` captures) |
| Content API | ✅ `/vuuut/api/content/{posts,pages,tags,authors,settings,tiers,newsletters}` browse + read by id/slug, `?key=` auth (required Content key), NQL `filter=`/`include=`/`order=`/`limit=`/`fields=`/`formats=`, Ghost envelope shapes |
| Admin API | ✅ setup flow, bcrypt session login (DB-backed, `vuuut-admin-session` cookie), posts/pages/tags/users/settings/integrations CRUD, actions audit log, image/media upload |
| Admin UI | ✅ server-rendered: setup wizard, sign in/out, posts/pages list, the Veditor (built on Lexical and the MIT-licensed Koenig cards) with Markdown cards (tags, featured, status), tags, full Ghost-style settings hub — general, meta data, social accounts, analytics, site (announcement bar w/ server-rendered bar), membership (access, tiers, signup portal, newsletters), growth (recommendations, signup forms, native social web and Explore synchronization), advanced (integrations, Ghost-format import/export, code injection, labs), history (audit log), danger zone — plus navigation editor (primary + secondary menus) |
| Integrations | ✅ built-in apps — Zapier (Admin API key + URL), Slack (incoming webhook, test send, notify on publish), Unsplash (editor picker, own access key) — plus custom integrations with a Content and Admin API key each |
| Forms | ✅ Modules → Forms: a form builder (text, email, phone, URL, number, date, long text, dropdown, single/multiple choice, consent) and the responses sent through each form, with a CSV export. A **Form** card in the post/page editor (`+` or `/form`) embeds a form by reference, so edits apply everywhere it is used. After a response a form shows a message, shows a link to a URL or uploaded file, or redirects. Notifications go to the form's own addresses, else the site-wide list, else the owner, through the transactional mail in Settings → Email. Responses pass a same-origin check, per-address and per-form rate limits, a signed single-use token with a minimum fill time, a decoy field and server-side validation against the form's definition. Site-wide switches are in Settings → Forms |
| Markdown | ✅ comrak (GFM + raw HTML) → `html`/`plaintext`/`reading_time`; markdown source round-trips in a `markdown` column |
| Sitemap / RSS | ✅ `/sitemap.xml` + per-resource maps, `/rss/` per collection/taxonomy, `/feed/` → 301 |
| Errors | ✅ theme `error.hbs` hierarchy (`error-<code>` → `error-<N>xx` → `error`) with builtin fallback |
| Database | ✅ SQLite (WAL, FK on), embedded migrations, Ghost-compatible column names (import-friendly), Ghost-style seeding (roles/permissions matrix, ~130 default settings with dynamic secrets, fixture content, builtin integrations) |

AVIF support requires Rust 1.100 or newer; x86 build
hosts also need NASM for the decoder dependency. SVG images remain vector.

---

## Architecture

```
crates/
  vuuut-core      config (Ghost-style layered JSON + VUUUT_* env), errors,
                  24-hex ObjectIds, Ghost slug rules, dates, domain models
                  + Content-API JSON serializers, base-path URL handling
                  (`url`: the subdirectory install's single choke point)
  vuuut-nql       Ghost's NQL filter language: parser → parameterized SQL
                  (virtual keys: primary_tag/author(s)/tag(s)), in-memory
                  evaluation for routing ownership
  vuuut-db        SQLite/MySQL pool + migrations + seeder, repositories
                  (posts/tags/users/settings/api-keys/sessions/…)
  vuuut-routing   routes.yaml/redirects.yaml → router tree with Ghost's
                  dominance order, permalink build/parse, template resolution
  vuuut-render    theme loading/validation, Handlebars registry, preprocessing
                  (@site → @root rewrite, layout extraction, inverted
                  sections), helpers, comrak markdown pipeline
  vuuut-api       AppState, Content API, Admin API, image upload
  vuuut-admin-ui  built-in server-rendered admin area
  vuuut-front     public site: routing → fetch → render, sitemap, RSS,
                  theme assets, /content/* static files
  vuuut           the binary: CLI (setup/doctor/systemd), boot sequence,
                  HTTP composition, and listening — plain, TLS from files,
                  or TLS with automatic certificates
migrations/       embedded SQL migrations (schema mirrors Ghost's columns)
content/          themes/, data/, images/, routes.yaml, redirects.yaml
```

Adding an administrative feature of your own? See
[How to add an admin module](module-pattern.md) — a map of
`vuuut-admin-ui`, the nine places a module registers itself, and the security
and testing rules every module keeps. Forms is the worked example.

---

## Compatibility notes

- **Themes**: Ghost themes run unchanged. handlebars-rust vs express-hbs gaps are
  bridged by preprocessing (`@site` → `@root.site`, `{{^helper}}` →
  `{{#helper}}…{{else}}`) and a `blockHelperMissing` implementation.
- **Database**: Ghost's tables keep Ghost's column names, so a Ghost export
  imports directly. Passwords are bcrypt like Ghost.
- **Config**: `config.development.json` / `config.production.json` in the
  working directory, `VUUUT_…__…` env overrides, defaults like Ghost
  (port 1971, `content/` path).
- **HTTPS**: terminated in-process, with certificates from Let's Encrypt
  requested and renewed automatically (`"ssl": true`). Ghost itself has no
  equivalent — it expects a reverse proxy and an external certbot. A proxy is
  still supported; see [Behind a reverse proxy](install.md#behind-a-reverse-proxy).
- **Subdirectory installs**: a path on `url` works out of the box, which in
  Ghost itself takes a good deal of proxy and asset configuration to approach.
  See [Subdomain or subdirectory](install.md#subdomain-or-subdirectory).

Visitor countries use CDN country headers or a local MMDB database. Put
`dbip-country-lite.mmdb` or `GeoLite2-Country.mmdb` in `content/data/`, or set
`hostSettings.analytics.geoipDatabase` to a database path (relative paths use
the config directory). [DB-IP Country Lite](https://db-ip.com/db/download/ip-to-country-lite)
provides a free monthly database; replace the file and restart to update it.
Forwarded visitor addresses are read only when the connecting peer is a local
or private reverse proxy. Configure that proxy to overwrite forwarding headers.
Direct localhost/private-network visits have no geographic country, and past
unknown visits cannot be located because visitor IPs are not stored.

---

## Tests

```bash
cargo test --workspace
```

About 2,400 tests across the workspace: NQL parsing and SQL compilation
(including injection attempts), routing, templates and helpers, the Content
and Admin APIs, every admin tool end to end, migrations, and the theme
checker. Set `VUUUT_TEST_MYSQL_URL` (for example
`mysql://root:password@127.0.0.1:3306`) to run the database tests against
MySQL as well as SQLite.


Hosted email volumes are enforced at send time through `hostSettings.emailQuota`
and `hostSettings.limits.emails.maxPeriodic`. Transactional and newsletter sends
share persistent monthly reservations across every transport. An operator may
set `emailQuota.autoStop` to false to keep counting without stopping delivery.
`GET /vuuut/api/admin/email_usage/` is private to administrators and Admin API
integrations and reports current-period usage, daily activity and provider totals.
Standalone installs with no host ceiling keep sending without a volume limit.

Native Vuuut Click reporting and privacy-preserving CMS delivery are optional.
See [native connector setup](native-click.md) for standalone/managed setup,
consent, credentials, staff access and transactional event delivery.

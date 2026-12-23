# Changelog

Every change that users, site owners or theme developers will notice is
listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow the policy below.

## [Unreleased]

### Added

- Docs & Updates, a thirteenth app: documentation, a helpdesk and product
  updates, each at its own address, with search, "Was this helpful?",
  members' and paid spaces, Markdown import and export (also
  `vuuut import-docs`), theme templates in `docs/` and the `doc_articles`,
  `doc_sections` and `doc_spaces` resources.
- A theme's demo content can bring documentation, a helpdesk and updates as
  folders of Markdown (`docs` in the manifest), also offered as a version of
  the Docs & Updates sample. `{{#get "doc_articles" order="updated"}}` lists
  the pages changed last.
- A theme's demo content can bring the forms it uses (`forms` in the
  manifest), found by name with `{{#get "forms"}}`, its discount codes
  (`discounts`) and popups (`popups`).
- Booking: a heating and cooling company, a plumber and a restaurant (meals,
  rooms and seats), three more versions of the sample.
  Visits with a drive between them start on the hour.
- Slider & Carousel: words can stand on a card, in a circle or in a
  speedometer dial; a slide can carry a large figure such as a price; a pause
  button for sliders that play by themselves; arrows in the bottom left corner;
  and "Offer dial", a new starting point with all of these. "Keep in view"
  chooses the part of a photo that stays when a phone cuts its sides.
- Events: tour departures, another version of the sample.
- Themes page: a changed screenshot shows at once.
- Portfolio: a factory, another version of the sample, with projects,
  services, clients and a team.

## [7.0.0] - unreleased

The first public release of Vuuut. Numbered 7.0.0 because it follows Ghost
6, whose themes, Content API and Admin API it supports.

### Added

- One `vuuut` binary that serves the site, the admin (`/vuuut/`), the
  Content and Admin APIs (`/vuuut/api/`, also at `/ghost/api/` for Ghost
  clients), newsletters and memberships, on SQLite (built in) or MySQL.
- Ghost theme support, with Vuuut additions: `{{vuuut_head}}`,
  `{{vuuut_foot}}`, `{{#get}}` resources for every app, and the `vscan`
  theme checker.
- Tools: e-commerce, bookings, events, courses, forums, jobs, directories,
  properties, podcasts, portfolios, forms, popups, polls, sliders, tables,
  a page builder, live chat, a CRM, affiliates, ads, notices, reviews,
  calendars, maps, custom fields, workflows, caching, cookies, security,
  maintenance mode and demo content.
- Ghost import and export, so a Ghost site moves over with its content,
  members and theme.
- Automatic HTTPS certificates, `vuuut setup`, `vuuut doctor` and a systemd
  unit generator.

[Unreleased]: https://github.com/anisulkibria/rust-ghost/compare/v7.0.0...HEAD
[7.0.0]: https://github.com/anisulkibria/rust-ghost/releases/tag/v7.0.0

---

## Versioning policy

Vuuut uses [semantic versioning](https://semver.org/): **MAJOR.MINOR.PATCH**.

- **PATCH** (7.0.1): bug and security fixes only. Always safe to install.
- **MINOR** (7.1.0): new features. Existing sites, themes and integrations
  keep working unchanged.
- **MAJOR** (8.0.0): something that worked before may need a change. Each
  breaking change is listed under **Changed** or **Removed** with what to do.

These are the public surface. Breaking any of them means a major version:

| Surface | Breaking means |
|---|---|
| Theme helpers and `{{#get}}` resources | A helper, argument, resource or field a theme can use is removed or renamed, or its output changes shape. |
| Content API and Admin API | An endpoint, parameter or response field is removed or renamed, or its type changes. |
| Configuration | A key in `config.*.json` is removed, renamed or changes meaning. |
| Environment variables | A `VUUUT_*` variable is removed, renamed or changes meaning. |
| Command line | A `vuuut` command or flag is removed or renamed. |
| Database | A migration that an older binary can't run against (a downgrade is never supported; see below). |
| Webhooks | An event is removed or its payload changes shape. |

**Not** public, and free to change in any release: the admin's HTML and
URLs other than `/vuuut/`, the Rust crates' APIs (they are not published
for use by other programs), the database schema itself (use the APIs),
and log messages.

**Migrations** run forward only. Back up before upgrading; to go back to
an older version, restore that backup (see
[upgrading](docs/install.md#upgrading)).

### Adding an entry

Add a line under **Unreleased**, in one of these groups: **Added**,
**Changed**, **Deprecated**, **Removed**, **Fixed**, **Security**. Write it
for the person running a site, not for the code: "Shop: the cart count is
right on cached pages", not "fix cart_count in head.rs".

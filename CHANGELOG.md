# Changelog

Every change that users, site owners or theme developers will notice is
listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow the policy below.

## [Unreleased]

### Added

- The product CSV has the column Short Description, in the export and in the
  import. Before, a product lost its short description when it was moved by CSV.
  A file without the column leaves the text as it is.
- Vuuut Explore, the public directory of sites made with Vuuut, is open:
  Settings → Sharing → Vuuut Explore lists a site there, and nothing is sent
  before that is switched on. Sites hosted on Vuuut Pro are listed by the
  platform and can be taken off on the same page.
- Settings → General → Typography: the heading and body font can be any family
  on Google Fonts, found by name, kind or language and shown in its own
  typeface, besides the fonts a device already has. The choice now reaches the
  site: every page gets `--gh-font-heading` and `--gh-font-body`, the variables
  Ghost themes read, and the matching `gh-font-…` classes on `<body>`. Before,
  the setting was saved and nothing used it. Headings made in the page builder
  follow it too.
- A theme's demo can bring the accent color the theme was designed with
  (`accent_color` in the manifest). Installing the demo sets it under
  Settings → General; removing the demo puts back the one the site had.
- Slider & Carousel: the accent and the color of a panel can be the site's
  accent color, and follow it when it changes. New sliders start that way.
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
  A second button can carry a small picture and stand in the corner of the
  slide, and a centred row that loops shows a neighbour on both sides of
  every slide. Products can be marked in the photo of a slide: each is a round
  + that stays on its spot on every screen.
- Portfolio: a result that is a row of numbers, such as `12k, 18k, 31k, 64k`
  beside "Visits per month; Jan 2025; Apr 2025", is shown as a line chart.
  Themes get it as `charts` on each project, ready to draw without a script.
  Related projects now carry their results, too. A consultant for SEO and
  growth is another version of the sample.
- Themes: `{{#get "posts" order="popular"}}` lists the most read posts of the
  last 30 days. A site without readers yet gets its featured posts, then the
  newest.
- Themes: each amount in a product card's `size_run` carries its own `price`
  and `price_cents`.
- Themes: Cassis, Placket and Trug (beauty, womenswear and grocery stores),
  Cairn, Bellhop and Tandem (documentation and help centers), Upturn and
  Inroads (portfolios for SEO and marketing) and Pastille (a city magazine).
- Events: tour departures, another version of the sample.
- Themes page: a changed screenshot shows at once.
- Portfolio: a factory, another version of the sample, with projects,
  services, clients and a team.
- Page builder: a theme's demo content can bring its homepage as a page called
  "Home", ready to edit in the page builder (`builder_home` in the manifest).
  It is the homepage while that theme is active; removing the demo brings the
  theme's own homepage back.
- Page builder: the words a theme's block draws itself, such as a button or the
  questions of a form, can be edited in the panel (`Word:` lines in the block's
  comment). Theme blocks can also list chosen posts and résumé entries.
- Pages: the page visitors see at the site root is marked "Homepage" in the
  list, and the staff toolbar on the homepage has its edit link.
- Portfolio: a web and brand designer, a designer and photographer, and a
  product designer, three more versions of the sample. Themes get the contact
  form's choices as `portfolio.budgets`.
- Themes: Nudge, Autograph and Pegboard, three personal portfolios.
- Homepage: Settings → General has a Homepage setting: the theme's own, or any
  page. A published page also has a house button in the Pages list that makes
  it the homepage, or gives the theme its own back. Before, the choice was only
  in the page builder's settings.
- One Vuuut can answer in several folders of a website that runs elsewhere,
  such as `/blog`, `/store` and `/events`, with one dashboard. The guide is
  [docs/another-website.md](docs/another-website.md), with a Cloudflare Worker.
  Hosting panels can read and move a site's folders at
  `/.vuuut/platform/folders`.

### Changed

- The general pages an app makes are at the top of the site. A portfolio's
  About, Contact, Services, Résumé and team pages are at `/about/` and
  `/contact/` instead of `/portfolio/about/` and `/portfolio/contact/`; its
  projects stay at `/portfolio/{name}/`. The same goes for the pages of an
  institute (`/admissions/`, `/faculty/`, `/results/`…), the agents of a
  property agency (`/agents/`, `/agent/{name}/`) and a store's policies
  (`/policies/refund/`). The old addresses redirect, and links in menus and in
  pages made with the page builder are updated by themselves. The placeholder
  About page of a new site makes way while nobody has edited it; a page, route
  or redirect of your own at such an address keeps it, and the app's page then
  stays in its folder. Each app's settings have a switch, "General pages at the
  top of the site".
- The accent color under Settings → General reaches every theme. Wayletter and
  Wellspring take all their color from it, and words on it, on buttons, badges
  and the box that asks readers to subscribe, turn dark when the accent is too
  light for white. Apps do the same through `--…-on-accent`, which a theme can
  set.
- Building from source needs Rust 1.100 or newer. `rust-toolchain.toml` picks
  1.101.0, which `rustup` installs by itself.
- A site with no publication icon shows Vuuut's "v" as its favicon instead of
  a "G", and so does the admin's browser tab.
- A post or page whose page builder layout is live opens in the page builder
  from every list. "Settings" in the builder leads to its address, tags and
  search details.
- A page used as the homepage is listed in the sitemap, and named to search
  engines, by the site's own address.

### Fixed

- A site in a subdirectory (`example.com/blog`): links, forms, scripts and
  emails of the apps wrote the folder twice, or left it out.
- Addresses in Bangla, Hindi, Arabic, Russian and every other script stay in
  their script, for posts, pages, tags, authors, listings, products and the
  rest: `আজকের খবর` has the address `/আজকের-খবর/`. They were turned into Latin
  letters, or cut up when they came from WordPress. Links, sitemaps, feeds and
  redirects carry them encoded, as the web asks for. Addresses you have
  already stay as they are.
- Moving a site from WordPress, Ghost or Substack:
  - pictures that were copied show on the site;
  - two pictures with names in another script no longer end in one file;
  - when the old site refuses for a moment, it is asked again, so that no page
    or picture is left behind, and the summary says how many pictures could
    not be fetched;
  - a WordPress that does not take the sign-in gives what is published, with
    a note, instead of failing.
- Pages are quicker on a site with many posts and tags: a page asks the
  database about the posts it shows, no longer about all of them.

### Security

- Contributors and Authors can no longer put scripts on the site: an HTML
  card, a page builder widget or a restored version that brings script is
  refused with a reason. Embeds, iframes and what an Editor added are fine.
  An Author's save also leaves the post's code injection as it was.
- Webhooks and Slack messages do not go to addresses on the server's own
  network. If yours should, turn off "Refuse to fetch private addresses" in
  Settings → Security. On a hosted site the switch no longer opens them.
- One member can post about 30 comments in a row, then has to wait.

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

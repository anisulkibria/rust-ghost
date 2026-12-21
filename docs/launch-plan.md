# Launch plan

Everything to do before Vuuut's first public release, in phases. Work one
phase at a time, in order, and tick each task as it is done. Each phase ends
with one commit (more for big phases); the full test suite runs once per
**stage** (see § Stages), not once per phase. Update § Status and the log at
the bottom as work goes.

Written 2026-12-19, after the table consolidation (phases 0–3, see
`table-consolidation.md`) and the Ghost → Vuuut rebrand.

## Status

| | |
|---|---|
| **Current phase** | Stage 1: phases 1–4 done (3.4/3.5/4.4-agency wait for the user's commits); Stage 1 done (3.4/3.5/4.4/8.2/8.5 leftovers wait for the user's commits); stage 2 (phase 5) in progress |
| **Branch** | `table-consolidation` (merged to `main` in phase 10) |
| **Last updated** | 2026-12-19 |

## Rules for every phase

- **The user edits the same working tree.** Stage explicit paths only (a list
  file + `xargs git add --`); never `git add -A`, never `git stash -u`. Leave
  the user's in-progress files alone (none open since their 2026-12-20
  commit `13bf933`; check `git status` before each phase).
- **Before each phase commit (quick):** `cargo check --workspace --tests`, plus
  `cargo test -p <crate>` for each crate the phase touched (skip both when the
  phase changed only docs or non-Rust files).
- **At the end of each stage (full):** `CARGO_PROFILE_DEV_DEBUG=0
  CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 cargo test --workspace
  --no-fail-fast`, on SQLite, and with `VUUUT_TEST_MYSQL_URL` set from stage 3
  on. Known failures are listed in phase 9; anything else is a regression, and
  is fixed in a commit of its own before the next stage starts.
- Renames: behaviour stays the same. URLs, table names and settings keys
  don't change unless the task says so.
- If the disk fills, delete `target/debug` only.

## Stages

Phases are grouped so the slow full test run happens five times, not fifteen.

| Stage | Phases | Why together | Full test run |
|---|---|---|---|
| 1. Text and identity | 1, 2, 3, 4, 8 | Mostly docs, comments, names and strings; little logic | end of stage |
| 2. Services | 5, 5b | Swapping Ghost's services; the `vuuut-payments` rename and the new broker | end of stage (plus the broker's own tests) |
| 3. Code shape | 6, 7 | Renames and splits across many files; behaviour must not change | end of stage, SQLite and MySQL |
| 4. Quality and open source | 9, 9b | rustfmt/clippy/CI land here, then the real quality pass | end of stage = the release candidate run |
| 5. Release | 10 | Merge, tag, deploy | the CI run on the tag |

---

## Phase 0: decisions (answered 2026-12-19)

| # | Question | Answer |
|---|---|---|
| 0.1 | Copyright / licence | The CMS is **open source**; the **themes are paid**. Holder name still to confirm (default `Vuuut`). Licence: **AGPL-3.0-only** (changed from MIT on 2026-12-20); Ghost's MIT notice is kept in THIRD-PARTY-NOTICES.md. Paid themes get a commercial licence and leave the public repo (phase 2). |
| 0.2 | Version | **7.0.0** |
| 0.3 | Themes store | **vuuut.com/themes** (domain bought, not configured yet) |
| 0.4 | Importer brand names | **Keep** (WordPress, Substack, Medium, Blogger, Shopify CSV), like the Ghost import/export |
| 0.5 | Builder's Elementor CSS translation | **Keep the feature, under our brand/sub-brand name.** It goes on reading pasted `.elementor-*` classes (that is what such CSS contains), but nothing user-facing, no code name and no comment names Elementor; it is presented as Vuuut Builder's "paste CSS from other builders" support. Confirm the sub-brand name when reached (default "Vuuut Builder"). |
| 0.6 | Help URL | **vuuut.com/helpdesk** |
| 0.7 | Unsplash | **Registered.** Application ID `1167769`, Access Key `rALHt8SX0-OagwREu-Z8v90GXSjy9zgJDmxm6uMACKY`. The Access Key is a public client id (browsers send it), so it may live in the code. **The Secret key never goes in the repo, a doc or a memory note**; image search does not use it. Until Unsplash approves the app for production it is limited to 50 requests/hour, shared by every site: the user applies for production status. |
| 0.8 | Stripe Connect | **Build a sibling app, `vuuut-stripe`** (phase 5b). Today `crates/vuuut-stripe` is the CMS's Stripe API client, so that crate is renamed **`vuuut-payments`** (confirmed). |

## Phase 1: quick clean-up

Small, safe, no behaviour change.

- [x] 1.1 `tools/mysql-test-cleanup.sh` still deletes `ghost_test_%`; test
  databases are now `vuuut_test_…` (since the rebrand). Fix the prefix.
- [x] 1.2 Untrack the five committed `.pyc` files
  (`migrations/__pycache__`, `tools/__pycache__`,
  `tools/builder-layouts/__pycache__`); add `__pycache__/` and `*.pyc` to
  `.gitignore`.
- [x] 1.3 Delete `migrations/translate.py` (broken; running it would now
  overwrite the 49 generated MySQL files) and `migrations/column_kinds.py`
  (it only fed `translate.py`; `crates/vuuut-db/src/schema_kinds.rs` is the
  record). Update `migrations/README.md`, `docs/module-pattern.md` and the
  user's standing note about `translate.py`.
- [x] 1.4 `tools/builder-layouts/`: delete the generators for deleted themes
  (`ridgecap.py`, `tempra.py`, `breezeway.py`, `bitewing.py`, `hvac.py`,
  `roofing.py`) and their `snapshots/`. Check `README.md` and `lib.py` there
  for references first; ask before deleting if any live theme uses them.
- [x] 1.5 `crates/vuuut-admin-ui/tests/koenig-saving.cjs`: 13 of 14 checks
  fail. Fix it, or delete it if it tests a flow that no longer exists.
- [x] 1.6 `crates/vuuut-admin-ui/src/modules.rs`: what is left of the old
  Modules hub. Move its analytics helpers into `analytics.rs`, keep the
  redirect where routes live, delete the file.
- [x] 1.7 `Cargo.toml` comments still say "this port" / name Ghost as what
  the crate tracks; reword (the version itself is phase 3).

**Done when:** tests pass; `git ls-files | grep pyc` is empty.

---

## Phase 2: licence and third-party notices

Vuuut started from Ghost's MIT-licensed code and ships vendored Ghost pieces
(Koenig editor bundle, newsletter email templates). MIT requires keeping
Ghost's copyright notice.

- [x] 2.1 `LICENSE`: the verbatim GNU AGPL v3 text (since 2026-12-20; was
  MIT). "Copyright (c) 2027 Vuuut" is in the README; Ghost's copyright line
  and full MIT text are in `THIRD-PARTY-NOTICES.md`.
- [x] 2.2 `THIRD-PARTY-NOTICES.md`: Ghost (MIT, its copyright line), Koenig
  (MIT), React (MIT), Noto Sans Bengali (OFL, file already in assets),
  DB-IP country lite (CC BY 4.0, needs attribution), the email templates,
  emoji data and anything else found by 2.3.
- [x] 2.3 Inventory every vendored file: `crates/*/assets/**` (admin-ui is
  4.5 MB, api 1.5 MB, front 0.7 MB), `*.umd.js`, `*.min.js`, fonts, the
  `.mmdb`. Record source and licence for each in 2.2.
- [x] 2.4 Bundled themes: the free themes, Wayletter and Wellspring (added
  2026-12-21), are MIT with their own `LICENSE`; every other theme has the Vuuut theme EULA as `LICENSE`
  (template `docs/themes/theme-eula.txt`) and `"license": "SEE LICENSE IN
  LICENSE"` in `package.json` (2026-12-20). They still move out at release
  (2.6).
- [x] 2.5 Demo content images: the theme demos hotlink `images.unsplash.com`.
  Fine under the Unsplash licence, but note it in 2.2 and check none are
  committed copies without a licence.

- [ ] 2.6 **Paid themes out of the open-source repo — at release (phase
  10), not now.** User, 2026-12-19: only **Wayletter** ships free with the
  CMS (2026-12-21: **Wellspring** is free and MIT too, so it ships with it); every other theme is sold at vuuut.com/themes under an EULA. All
  themes stay in this repo until launch because they are used for testing.
  At release: the published repo (fresh history, 2.7) holds only Wayletter and Wellspring
  (tests use Wayletter; the fixture themes were removed 2026-12-20); the rest go to a private `vuuut-themes` repo with
  an EULA each. Before that, switch the generic tests that borrow Margin
  (`builder`, `dashboard`, `languages_nav`, `memberships`,
  `newsletter_send`, `social_media`, `headless`) to Wayletter or a fixture,
  and make the 9 `*_theme.rs` tests and the demo tool skip a theme that
  isn't installed (or move them to `vuuut-themes`).
- [ ] 2.7 **Open-source readiness.** (2026-12-19 scan: tree and history
  clean of keys, tokens, `.env`/`.pem`/database files and the VPS address.
  Left: personal local paths in `tools/*.mjs` and three
  `docs/ghost-feature-audit*.md` (phase 8), the README clone URL (phase 10).
  Run the scan again just before publishing.) Before the repo is public: scan the tree
  *and git history* for secrets (API keys, tokens, `.env`, passwords in
  tests), private data (VPS address and tenant ids in docs, real customer
  data in demo files), and the paid themes. If history holds any of these,
  publish from a fresh history (squashed first commit) rather than rewriting
  this one.

**Done when:** every vendored file has a line in the notices; no secret,
private data or paid theme is in what gets published.

---

## Phase 3: Vuuut's own identity (leftovers from the rebrand)

- [x] 3.1 **Version.** The workspace version is `6.75.0`, Ghost's number.
  Set Vuuut's own, **7.0.0** (answer 0.2), in `Cargo.toml`. Keep
  `vuuut_core::GHOST_VERSION` only where Ghost clients and themes check it
  (Admin API site info, `Content-Version`, theme `engines.ghost`). Show
  Vuuut's version in the admin (About / footer) and in `vuuut --version`.
- [x] 3.2 **User-Agents still saying Ghost:** `api/src/mentions.rs`
  (`Ghost/… Webmention`) and `api/src/federation/network.rs`
  (`NativeGhost/… ActivityPub`). Use `Vuuut/<version>`. Check every
  `user_agent(` for consistency.
- [x] 3.3 **Admin Themes page** advertises the ghost-theme.com store
  (`admin-ui/src/themes.rs:173` and the card list at `:296`). Point it at
  **vuuut.com/themes** (answer 0.3). The card list will read the store's
  catalogue once vuuut.com is live; until then, a link only.
- [x] 3.4 (already on `{{vuuut_head}}` when the user committed it) **Brightside** still uses `{{ghost_head}}`/`{{ghost_foot}}`;
  switch to `{{vuuut_head}}`/`{{vuuut_foot}}` (after the user commits their
  Brightside work).
- [x] 3.5 **`GhostError` alias:** (done 2026-12-20) move the user's `dummies.rs` and
  `theme_files.rs` to `VuuutError` (after they commit), then delete the
  alias in `vuuut-core/src/error.rs` and `lib.rs`.
- [x] 3.6 **Stale test:** (already fixed in the rebrand) `vuuut-render/tests/helpers.rs`
  `ghost_head_emits_the_essential_tags` expects generator `Ghost 6.75`;
  the helper emits `Vuuut`. Fix the test.
- [x] 3.7 Remaining Ghost wording in user-facing text: grep the admin UI
  strings for "Ghost" that is not about Ghost import/export or Ghost-theme
  compatibility, and reword.

**Done when:** `rg -i 'ghost' crates --type rust` shows only compatibility,
import/export and Ghost-owned service code (listed in the rebrand memory).

---

## Phase 4: other brand names

Rule, same as for Ghost: a brand name stays only where the feature *is*
about that brand. Comparisons, borrowed names and demo content that
names real products go.

**Keep (necessary):**
- Importers and exporters that name their source: WordPress (WXR),
  Substack, Medium, Blogger, Shopify product CSV (`core/src/shopify_csv.rs`
  and the themes' `demo/*-products.csv`, which are in that format). Subject
  to answer 0.4.
- Real services Vuuut connects to — the user: "not the payment processor
  etc". Payment processors (Stripe, Gumroad, PayPal and any other payment
  method), mail providers (Mailgun, SMTP hosts), and integrations (Slack,
  Zapier, Unsplash, Transistor, Pintura, FirstPromoter, Tinybird) keep
  their names everywhere: settings, labels, code, docs.
- Social link types users fill in: X, Instagram, Facebook, LinkedIn,
  YouTube, TikTok, Threads, Bluesky, Mastodon, Behance, Dribbble, Patreon.

**Remove or replace:**
- [x] 4.1 `admin-ui/src/tool_finder.rs`: the admin search synonyms include
  competitor names (Calendly, Eventbrite, LearnDash, Bookly, Intercom,
  Zendesk, HubSpot, Salesforce, Discourse, Mailchimp…). Remove them and keep
  the generic words. Keep the importer names (WordPress, Substack…) only on
  the Backups/import entry, per 0.4.
- [x] 4.2 Code comments and UI text comparing a tool to a product ("like
  Calendly", "Eventbrite-style", "Discourse-like", "LearnDash", "Bookly",
  "Elementor-Pro-style"): reword to say what the tool does.
  Files found: `core/src/booking.rs`, `core/src/events.rs`,
  `core/src/forums.rs`, `core/src/lms.rs`, `admin-ui/src/booking/services.rs`,
  `admin-ui/src/events/editor.rs`, `core/src/podcast.rs`,
  `admin-ui/src/podcast/shows.rs`.
- [x] 4.3 Builder CSS translation in
  `core/src/builder/vbuilder/style.rs:712-717`: keep it (answer 0.5), but
  rename everything around it to our brand: function and variable names,
  comments, any admin text ("Paste CSS from other page builders"). The
  `.elementor-*` selectors it matches stay as string data.
- [x] 4.4 (agency.rs done 2026-12-20) Demo and sample content naming real products: Figma, Webflow,
  Notion in `admin-ui/src/portfolio/sample.rs`, `portfolio/agency.rs`
  (user's file: wait for their commit), `jobs/sample.rs`,
  `core/src/portfolio.rs`, `front/src/jobs.rs`,
  `tools/theme-demo-content.py`. Replace with generic skills ("design
  tools", "prototyping") or fictional names.
- [x] 4.5 Halyard theme: `partials/bento.hbs` and `partials/tour-screens.hbs`
  show HubSpot, Salesforce, Zendesk, Notion as integrations. Use fictional
  names.
- [x] 4.6 Full sweep, wider than the list above: check theme demo JSON,
  docs, README and memory notes for any other product or company name
  (WooCommerce, Avada, Divi, Squarespace, Wix, Webflow, Kajabi, Teachable…).
  Record what was kept and why in the log.

- [x] 4.7 Code names (files, modules, functions, types, tests), per the
  user: "if necessary for code rename". A code name keeps a brand only when
  the code is about that brand: `shopify_csv.rs`, `content_import::wordpress`,
  `site_migration::substack`, `PaymentMethod::Gumroad`, `ghost_compat` stay.
  Names that borrow a brand as a comparison are renamed, e.g. the test
  `ecom::tests::combinations_follow_shopify_order` →
  `combinations_follow_option_order`. Grep identifiers
  (`fn |struct |enum |mod |const `) for every brand in 4.1–4.6.

**Done when:** a grep for the names in 4.1–4.7 finds only the "keep" list.

---

## Phase 5: services and scripts that still belong to Ghost

- [x] 5.1 **Public scripts from Ghost's CDN.** Portal (signup/login),
  comments-ui, sodo-search, signup-form and announcement-bar load from
  `cdn.jsdelivr.net/ghost/…`. Every visitor's browser calls a third party
  (privacy/GDPR), and a Ghost release can change a live site. Vendor pinned
  copies into `vuuut-front/assets/`, serve them from `/public/…` with a
  content hash, and keep the system-skin injection working
  (`render/src/system_skin.rs`). Check each package's licence (phase 2).
  Done 2026-12-19: Portal 2.72.67, Sodo Search 1.9.11 (+css), comments-ui
  1.6.463, signup-form 0.4.12, announcement-bar 1.1.680 and Leaflet 1.9.4 in
  `vuuut-front/assets/apps/`, served at `/public/apps/<name>-<version>`.
- [x] 5.1b **Admin editor only** (staff, not visitors): the Koenig bundle
  loads emoji-mart data (`@latest`) and codemirror spell-check dictionaries
  from jsDelivr, four icons from `static.ghost.org`, and links to
  `ghost.org/help/…` and `ghost.org/docs/config/#tenor`. Vendoring means
  rewriting URLs inside the minified bundle (base-path aware); do it as one
  careful change with the editor tested by hand.
  Done (editor assets 1.8.53): checked live in Chrome first. Emoji made
  no outside requests (data is bundled, native set), and the email
  templates' `static.ghost.org` images never run (the bridge renders
  `target: 'html'`); both are left in place and noted. The Markdown card
  did reach out: spell-check dictionaries (jsDelivr) **and Font Awesome
  4.7 (maxcdn, not in the original list)**. Both are now in
  `admin-ui/assets/` beside the bundle. The bundle records its own URL in a
  first line (`window.__vuuutKoenigAssets`, so it's base-path aware). The
  dictionary is converted from Latin-1 to UTF-8; the CDN served it as UTF-8,
  so accented words were broken before. The 4 help links now point to
  vuuut.com/helpdesk. Checked in Chrome on a scratch site: no outside
  requests, toolbar icons render, the spell-check toggle marks 7/7
  misspellings.
- [x] 5.2 **Unsplash key.** `DEFAULT_UNSPLASH_KEY` in
  `admin-ui/src/editor.rs` is Ghost's. Replace it with Vuuut's Access Key
  (answer 0.7). Check the editor sends Unsplash's required attribution and
  the download-tracking ping (needed for production approval). Done: key
  swapped, `utm_source=vuuut` in our picker and the 3 credit links in the
  Koenig bundle (noted in THIRD-PARTY-NOTICES), both send the download
  ping. **The user:** the app is in Unsplash's demo tier (50 requests an
  hour); apply for production in the Unsplash dashboard before launch.
- [x] 5.3 **Help link.** `DEFAULT_HELP_LINK` in `vuuut-db/src/limits.rs`
  (`ghost.org/help/`) → **vuuut.com/helpdesk** (answer 0.6). Same for any
  other ghost.org help or docs link in the admin.
- [x] 5.4 **Integrations directory link.** (now "Integration help" → vuuut.com/helpdesk) Settings → Integrations has
  "Browse integrations" → `ghost.org/integrations/`. Point it at
  vuuut.com/helpdesk (or remove) until vuuut.com has an integrations page.
- [x] 5.1c **Wayletter loads Google Fonts** (`fonts.googleapis.com`,
  Instrument Serif and Mulish). It is the free theme every new site starts
  with, so every visitor's browser calls Google (a GDPR problem in the EU).
  Self-host the fonts in `assets/fonts/` like the other themes do.
  Done: 8 woff2 files (latin + latin-ext) and both OFL licences in
  `wayletter/assets/fonts/`, `@font-face` at the top of `screen.css`.
- [x] 5.1d **Other Google Fonts:** the admin shell (`admin-ui/src/shell.rs`:
  Outfit, Fraunces, Roboto Mono; staff only), the LMS certificate page
  (`front/src/lms.rs`: Fraunces, Inter; public), and the page builder when
  a layout picks a Google font (`core/src/builder/mod.rs`; the site owner's
  choice). Self-host the first two; for the builder, offer to download a
  chosen Google font into the site instead of linking Google.
  Done for the admin and certificates: woff2 files, OFL texts and two
  stylesheets (`admin.css`, `certificate.css`) in
  `front/assets/apps/fonts/`, served at `/public/apps/fonts/`. The
  builder's "Load Google Fonts" stays the owner's choice; downloading a
  font into the site is a later feature.
- [ ] 5.5 **Stripe Connect** moves to Vuuut's own broker: see phase 5b.
- [x] 5.6 **Official Ghost themes list** (`api/src/themes.rs`, thumbnails
  from `ghost.org/images/marketplace`). It installs Ghost's free themes from
  GitHub. **User (2026-12-19): keep, labelled** as Ghost's free themes,
  with thumbnails that don't load from ghost.org. Done: headed "Free Ghost
  themes". GitHub has screenshots for only a few of them, so the server
  still fetches each thumbnail once from ghost.org and serves it from its
  own cache; no browser contacts ghost.org.
- [x] 5.7 Explore (`api/src/explore.rs`) is off and posts to Ghost's
  directory if turned on. **User (2026-12-19): point it at vuuut.com**, so a
  Vuuut directory can be built there later without changing the CMS. The
  contract (endpoint, payload, what the app must do) is in
  [`docs/explore.md`](explore.md); the CMS code follows it.

**Done when:** a public page loads no script from a Ghost URL (check the
network tab on the dev site), and no server code calls a Ghost host except
for importing from a Ghost site.

---

## Phase 5b: `vuuut-stripe`, Vuuut's Stripe Connect broker

Today "Connect with Stripe" in Settings → Membership sends the owner to
Stripe's OAuth page with **Ghost's** Connect platform id; Stripe returns to
Ghost's broker `stripe.ghost.org`, which turns the code into keys and shows
them as one token the owner pastes back (`api/src/stripe_connect.rs`).
`vuuut-stripe` replaces Ghost's broker with Vuuut's.

- [x] 5b.1 **Name.** Rename the CMS crate `crates/vuuut-stripe` (the Stripe
  API client) to **`vuuut-payments`** (confirmed): directory, package name,
  `vuuut_stripe::` paths in every crate, docs and memory notes. The sibling
  app then takes the name `vuuut-stripe`.
  Done: `crates/vuuut-payments`, 92 paths in vuuut-api and vuuut-admin-ui.
  vuuut-pro and vuuut-cli never used the crate.
- [ ] 5b.2 **The user, in Stripe:** create Vuuut's Connect platform (Stripe
  Dashboard → Connect, Standard accounts, OAuth on), set the redirect URI to
  `https://stripe.vuuut.com/` (live and test), and keep the platform's
  `client_id` (`ca_…`, public) and secret key (private: the broker's server
  only, never a repo).
- [x] 5b.3 **The app:** a new sibling repo `../vuuut-stripe` (Rust, axum,
  same style as vuuut-pro), deployed at `stripe.vuuut.com`:
  - `GET /` with `code` + `state` from Stripe: exchange the code at
    `connect.stripe.com/oauth/token` with the platform secret, then show the
    result as one copyable token (same token shape the CMS already parses,
    so the CMS side stays small). Test and live mode both.
  - No database. Nothing stored: the keys exist only in the page shown to
    the owner. Rate limits, HTTPS only, CSRF `state` passed through.
  - A plain error page for every Stripe error; logs without keys.
  - Config by env (`VUUUT_STRIPE_CLIENT_ID`, `VUUUT_STRIPE_SECRET`,
    test-mode twins); a systemd unit and an nginx block like vuuut-pro's.
  Done (local repo `../vuuut-stripe`, commit `3f8e6e1`, no remote yet):
  axum app on 127.0.0.1:1985; picks the live or test secret from the
  site's `state` (`{"mode"}`), falls back live → test when unreadable;
  only the secrets are configured (`VUUUT_STRIPE_SECRET`,
  `VUUUT_STRIPE_TEST_SECRET`): the `client_id`s are public and live in the
  CMS. `no-store`/`no-referrer`/strict CSP, `X-Real-IP` rate limit,
  nginx access log off (the query carries the code). 14 tests against a
  fake Stripe. Deploy files in `deploy/`; still to deploy (needs 5b.2).
- [ ] 5b.4 **The CMS side:** `stripe_connect.rs` uses Vuuut's `client_id`
  and `REDIRECT_URI = https://stripe.vuuut.com`; tests updated; Settings →
  Membership text unchanged otherwise. Manual key entry stays as the
  alternative.
- [x] 5b.5 **vuuut-pro:** tenants use the same broker; check its billing
  code does not also point at Ghost.
  Done: tenants run the CMS, so they use its broker; pro-billing has no
  Ghost hosts (two ghost.org mentions in `pro-core/src/plans.rs` are
  comments).
- [ ] 5b.6 **End to end** in Stripe test mode: connect from a dev site,
  token pasted, a test checkout, a webhook received.

**Done when:** a test-mode connection goes CMS → Stripe → stripe.vuuut.com →
CMS with no Ghost host involved.

---

## Phase 6: names that disagree (code only)

No URL, table or settings-key changes. One commit per row.

| # | Now | To | Notes |
|---|---|---|---|
| 6.1 | `dummies` in admin-ui (`dummies.rs`, `dummies/`), core, `db/repos/dummies.rs`, tests | `demos` | The tool is "Demo content" at `/vuuut/demos/`. Rename `vuuut-db/src/demo.rs` (seeding) to avoid a clash. **Done 2026-12-20:** `demos` in core, db `repos/demos.rs`, admin-ui `demos.rs` + `demos/`, `tests/demos.rs`; db seeding is `demo_seed.rs`; the three aliases (6.2, 6.4) removed. Tool key `"dummies"`, the `/dummies/` redirect and the `dummy_*` tables unchanged. |
| 6.2 | admin-ui `communities` | `community` | Every other crate says `community`. **Done** (module, folder, test file; the tool key `"communities"` and URLs unchanged). A temporary `use community as communities` in `lib.rs` keeps the user's uncommitted `dummies.rs` building; remove it in 6.1. |
| 6.3 | admin-ui `directories` | `directory` | Same. **Done** (module, folder, test file). |
| 6.4 | Menus: core `megamenu.rs` + `megamenu/` + `navmenus.rs`; admin-ui `megamenu.rs`, `nav_extra.rs`, `navigation.rs`; db `megamenus.rs`; front `megamenu.rs` | one `menus` module per crate | 5 names for 1 tool. **Done:** core `menus/{mega,nav}.rs` (+ `menus/mega/*.json`), admin-ui `menus/{navigation,extra,mega}.rs`, db `repos/menus.rs`, front `menus.rs`. Asset file names (`megamenu.css/js`, `megamenu-editor.js`) unchanged. Temporary aliases `vuuut_core::{megamenu,navmenus}` and `repos::megamenus` keep the user's uncommitted `theme_files.rs` building; remove in 6.1. |
| 6.5 | `properties_idx` (core, api) vs `property_idx` (db) | `property_feeds` everywhere (matches the table) | **Done:** core, api, db repo + test, and admin-ui `properties/feeds.rs`. Settings keys `properties_idx_*`, table `property_idx_runs` and `/properties/idx/` URLs unchanged. |
| 6.6 | admin-ui `calendars.rs`, `calendar_all.rs`, `calendar_apps.rs` | `calendars/` folder | **Done:** `calendars.rs` + `calendars/{all,apps}.rs`. |
| 6.7 | api `announce.rs` (publish pings) beside `announcements.rs` | `pings.rs` |**Done.** |
| 6.8 | `.js` inside `src/` (`front/src/staff_toolbar.js`, `render/src/transistor.js`); `db/src/ghost_schema.json` | each crate's `assets/` || **Done:** `front/assets/staff_toolbar.js`, `render/assets/transistor.js`, `db/assets/ghost_schema.json`. Not moved: core's `builder/builder.{css,js}` and `menus/mega/*.json`, which sit beside the one module that uses them (and core's dev-asset test pins the builder path). |

**Done when:** tests pass after each row.

---

## Phase 7: splitting and grouping

- [x] 7.1 `vuuut-api/src` (83 files, flat): group into folders:
  `admin/` (`admin`, `admin_rest`, `admin_comments`, `admin_members`),
  `members/` (`members`, `member_events`, `member_subscriptions` — removes
  the `#[path]` workaround in `members.rs:31` — `password_reset`),
  `automations/` (`automations`, `automations_engine`,
  `automation_designs`, `automation_tracking`, `automated_emails`),
  `stripe/` (`stripe_connect`, `stripe_tiers`, `payments`,
  `machine_payments`), `newsletters/` (`newsletter_audience`,
  `newsletter_events`, `email_analytics`). Others as they fit.
  Done: `admin/{rest,comments,members}`, `members/{events,subscriptions,
  password_reset}` (the `#[path]` workaround is gone),
  `automations/{engine,designs,tracking,emails}`,
  `stripe/{connect,tiers,machine_payments}`,
  `newsletters/{audience,events,analytics}`. **`payments.rs` stayed at
  the top level:** it's Gumroad and Polar checkout, not Stripe. Others left
  flat for now.
- [x] 7.2 Split files over 2,000 lines by subject, behaviour unchanged:
  `render/src/helpers.rs` (4,160), `api/src/members.rs` (3,406),
  `front/src/shop.rs` (2,275), `api/src/admin.rs` (2,215),
  `render/src/get_helper.rs` (2,141), `db/src/repos/ecom.rs` (2,085).
  `vscan_rules.rs` (3,782) is a data table: leave it.
  Done, one commit per file: `render/helpers/` (10 modules),
  `api/members/{auth,checkout,gifts,portal,profile}`,
  `front/shop/{catalogue,cart,orders}`,
  `api/admin/{session,posts,settings,integrations}`,
  `render/get_helper/{shop,apps,neighbours}`,
  `db/repos/ecom/{products,orders,carts,downloads}`. Also over 2,000 and
  split: `render/vscan/{files,package,templates}` and admin-ui
  `members/{import_export,editor}`. Each parent re-exports its children
  (`pub use child::*`), so outside paths are unchanged; items that cross
  sections became `pub(crate)`. Left as is: the `api/tests/headless.rs`
  test file (2,499 lines, 75 interleaved tests). **No test covers the
  admin members import/export/editor routes**; checked by hand in the
  stage 3 run (2026-12-20): list, add, edit, CSV export, CSV import with
  column mapping and labels, delete.
- [x] 7.3 Theme tests in admin-ui (`civic_theme.rs`, `dovetail_theme.rs`,
  `groundswell_theme.rs`, `kantha_theme.rs`, `porchlight_theme.rs`,
  `shortlist_theme.rs`, `stride_theme.rs`, `sundial_theme.rs` (removed
  2026-12-20 with the theme),
  `threshold_theme.rs`): one `themes/` test target with a module each.
  Done: `tests/themes/main.rs` + `tests/themes/<name>.rs` (run with
  `--test themes`).

**Done when:** no source file over 2,000 lines except `vscan_rules.rs`.

---

## Phase 8: docs and tools

- [x] 8.1 (deleted, user's choice) Ghost-port history: `ghost-feature-audit.md`,
  `ghost-feature-audit-2026-10-29.md`, `ghost-feature-audit-2026-10-30.md`,
  `parity-implementation-progress.md`, `native-parity-worklog.md` → delete
  (git keeps them) or `docs/archive/`. Ask the user which.
- [x] 8.2 (podcast-and-portfolio moved to `docs/themes/podcast-and-portfolio.md` 2026-12-20) Theme-developer guides → `docs/themes/` (`events-for-themes.md`,
  `people-for-themes.md`, `podcast-and-portfolio-for-themes.md`), plus a new
  index of every `{{#get}}` resource and helper Vuuut adds over Ghost's,
  with `{{vuuut_head}}`/`{{vuuut_foot}}`.
- [x] 8.3 README (38 KB): keep a short overview and quick start; move
  install/deploy to `docs/install.md` and the configuration reference to
  `docs/configuration.md`. **The README covers all three major OSes**
  (the user): Linux, macOS and Windows each get install, build-from-source,
  run (`run.sh` / `run.ps1` / `run.cmd`), where data lives, and running as
  a service (systemd on Linux, launchd on macOS, a Windows service or Task
  Scheduler). Every command shown is tested on that OS (phase 9.5).
- [x] 8.4 `docs/table-consolidation.md` (1,100+ lines, finished): trim to the
  outcome and rules for new tables; the step logs live in git history.
- [x] 8.5 (done 2026-12-20: generators in `tools/demos/`, screenshots in `tools/screenshots/`) `tools/`: per-theme demo generators (`*-demo.py`,
  `theme-demo-content.py`) → `tools/demos/`; screenshot scripts
  (`shot-*.mjs`) → `tools/screenshots/`. Fix paths that call them
  (`run.sh`, docs, memory notes).

---

## Phase 9: quality before release

- [x] 9.1 Known failures to fix (`koenig-saving.cjs` fixed in 1.5):
  - ~~admin-ui `bundled_theme_demos_are_discovered_with_their_manifests`~~
    Fixed 2026-12-20 together with the fixture themes' removal: user,
    2026-12-20, "remove them… test with wayletter". `tests/fixtures/themes`
    (atrium, plinth, sundial) is gone; the ~33 tests that borrowed Atrium
    load Wayletter; the demo-content tests build a test-only
    `wayletter-studio` theme in their scratch content folder (Wayletter's
    templates plus a demo with the booking sample, a theme setting and a
    product CSV); the cart-badge test uses a Wayletter copy with a badge in
    its header; `sundial` theme test removed.
  - ~~vuuut-render vscan tests share a temp dir and flake on full runs.~~
    Fixed 2026-12-20: the temp-dir name used the clock (microseconds on
    macOS); it uses a counter now. 5/5 clean runs.
  - ~~core `ecom::tests::addresses_are_cleaned_and_checked`~~ passes now
    (2026-12-20); the dev-traps memory entry was stale.
  - admin-ui `tests/dummies.rs`
    `removal_keeps_tags_in_use_by_other_batches_and_edits_with_the_same_timestamp`
    (flaked once on 2026-12-19): not reproduced in 6 targeted and 4 full
    runs on 2026-12-20, then failed once on MySQL. Cause: the 4 generated
    posts pick tags at random from the generated tag and the seeded "news"
    tag, so all 4 missed the generated one about 1 run in 50. Now 12 posts
    (~1 in 130,000). Fixed 2026-12-20.
- [x] 9.2 **MySQL end to end.** vuuut-db is 284/0 on MySQL, but the whole
  workspace has not run on MySQL since the fix pass. Run every crate with
  `VUUUT_TEST_MYSQL_URL`, fix what fails, then boot the real server on MySQL
  and click through admin, every tool and app, and the public site.
  Update the stale memory note `ghost-rust-mysql-port-state.md`.
  **Tests done 2026-12-20:** the stage 3 run's 41 MySQL failures are fixed
  (whole workspace on MySQL: only the known `theme_files` test fails). The
  release server then booted on MySQL, loaded the full demo and every tool
  sample, and a crawl of every linked admin and public page (716 pages, 435
  distinct screens) returned no errors and the server logged no warnings.
  The crawl found two more MySQL bugs (tier edit page and automation runs
  list read an integer as `bool`) and five dead admin links on both engines
  (`/vuuut/editor/…` ×3, `/vuuut/settings/design/` ×2 places, properties
  CSV export). What the run
  found, all invisible on SQLite: ~25 reads of `MEDIUMTEXT` columns as
  `String` (custom roles, automation emails, scheduled-post email filter,
  demo removal, danger-zone settings links, history retention, CRM
  segments, revision restore, post audience); `SUM()` read as i64 (29
  queries, now `CAST(… AS SIGNED)`); `||` concatenation, which is OR on
  MySQL (5 queries, now `CONCAT()`); a scalar `MAX(a,b)`; `a IS b`; a
  derived table without an alias; ONLY_FULL_GROUP_BY (a repeated `?`, a
  correlated subquery); dashed JSON path keys; JSON `true` unquoting to
  `'true'`; `COALESCE(col, ?)` arriving as a blob; double-quoted names and
  `?N` placeholders (Tinybird sync); `dummy_batches.label varchar(20)` too
  short for `tool:events-university` (migration 1050). Also fixed: the
  legacy→squashed ledger move marked *every* migration applied, which would
  have skipped 1050+ on an older site; it now stops at `LAST_SQUASHED`.
  Not covered by any test yet: a `dialect_coverage` rule for `||`.
- [x] 9.3 **Security review** of everything added since the 2026-11-16 audit
  (most tools and all apps): auth on every admin route, CSRF on POSTs,
  upload checks, SQL built from strings, secrets in logs, public endpoints'
  rate limits.
  **Done 2026-12-20.** Probed on a scratch release server with the full demo:
  - Auth: all 1003 admin-ui routes refuse a request with no session (the 15
    flags were moved-page redirects). Of 248 Admin API routes only the
    public ones answer (setup status, password-reset request, session
    DELETE, site). A Contributor reaches only dashboard, omnisearch, posts
    and pages; none of the 1003 POSTs succeeds for them.
  - **CSRF gap, fixed.** The staff cookie is `SameSite=Lax`, which browsers
    still send from a *same-site* page (a sibling subdomain, e.g. another
    vuuut-pro tenant). Such a page could make a signed-in Owner change the
    site title through both the admin and the Admin API; members could have
    their email changed or subscription cancelled the same way. Now
    `admin::same_origin_guard` (on everything under `/vuuut`) and
    `members::member_same_origin_guard` refuse a write that carries a login
    cookie and a foreign or `null` Origin / cross-site `Sec-Fetch-Site`
    with 403. Requests from the site's own pages, cookie-less API
    integrations, webhooks and embedded signup forms (`send-magic-link`,
    `verify-otc` are exempt) are unaffected. Verified live; test
    `a_login_cookie_only_changes_things_from_this_sites_own_pages`.
  - SQL: every interpolated identifier comes from an allow-list or a literal.
  - Uploads: zip extraction refuses path traversal (`safe_entry_path` /
    `enclosed_name`).
  - Logs: no secrets (the startup Content API key is public; the DB
    password is masked).
  - Public anonymous POSTs: each has a brute budget, a honeypot, or needs a
    signed-in member.
- [x] 9.4 **Performance:** the remaining copies of the slow `page_views`
  slug join (see the memory note); a release build timed on a site with
  real content.
  **Done 2026-12-20.** The last two copies (stats `top-posts-views`, Admin
  API posts CSV export) now match distinct paths to slugs first. On the dev
  site plus 150k synthetic views (137 paths, 63 posts) the results are
  identical: 1.66s → 0.09s and 1.0s → 0.01s. Tests for these found three
  MySQL/SQLite bugs nobody had hit: the export returned only its header on
  MySQL (`COALESCE` over an unsigned column is DECIMAL),
  `newsletter-basic-stats` was always empty on MySQL (`CAST … AS REAL`) and
  empty on SQLite whenever a published post had not been emailed (`ELSE 0`
  made the rate an integer). Release build (incremental, one crate
  changed): 34s, binary 182 MB. Timed on that 150k-view site, release
  binary, second load: dashboard 16ms, posts 17ms, themes 14ms, Analytics
  overview 0.24s, web 0.31s, top-posts API 94ms, export 10ms, home 24ms,
  a post 4ms, sitemap 3ms, RSS 9ms; no `slow statement` warnings.
- [ ] 9.5 **Fresh install test, on Linux, macOS and Windows each:** an empty machine, `vuuut setup`,
  systemd unit, first owner, a theme from each family, a demo import,
  a newsletter sent through Mailgun test mode, a Stripe test checkout.

---

## Phase 9b: open-source project essentials

What a public repo needs so people can trust it, use it, report problems
and contribute. None of these exist today (checked 2026-12-19: no
`.github/`, no format or lint config, no changelog, no contributor or
security docs).

**Community files (repo root unless noted):**
- [x] 9b.1 `README.md`: what Vuuut is, a screenshot, features, quick start
  **for Linux, macOS and Windows**, links to docs, licence, vuuut.com, how to
  get help. Short (phase 8.3 moves the long parts out).
- [x] 9b.2 `CONTRIBUTING.md`: how to build and test (SQLite and MySQL), the
  module pattern, migrations (`1050_<word>.sql`, both engines, never edit an
  old one), code style, commit messages, how PRs are reviewed.
- [x] 9b.3 `CODE_OF_CONDUCT.md` (Contributor Covenant) with a contact
  address on vuuut.com.
- [x] 9b.4 `SECURITY.md`: how to report a vulnerability privately (an email
  or GitHub private advisories), what versions get fixes, response times.
- [x] 9b.5 `CHANGELOG.md` (Keep a Changelog format), starting at 7.0.0, and
  a versioning policy: semver; what counts as breaking (theme helpers,
  Admin/Content API, config keys, `VUUUT_*` env vars, migrations).
- [x] 9b.6 `.github/`: issue templates (bug, feature, theme compatibility),
  a PR template with a checklist (tests, both engines, docs, changelog),
  `CODEOWNERS`, `FUNDING.yml` if wanted, labels incl. `good first issue`.
- [x] 9b.7 **Trademark policy** (`TRADEMARK.md`): the code is AGPL v3, but the
  name "Vuuut" and the logo are not. Forks must rename; say what use is
  fine. Matters because the themes are sold under the brand.
- [x] 9b.8 **Contributor terms**: DCO sign-off (simple) or a CLA (lets you
  relicense or sell a commercial edition later). Decide before the first
  outside PR is merged; it cannot be added for past contributions.

**Code health, enforced by CI:**
- [x] 9b.9 `rust-toolchain.toml` pinning the toolchain, and `rust-version`
  (MSRV) in `Cargo.toml`. Consider edition 2024.
- [x] 9b.10 (done 2026-12-20: `dc2cdd2`, in `.git-blame-ignore-revs`; CI fmt check now fatal) **Formatting.** `rustfmt.toml`, then one `cargo fmt --all`
  commit (about 16,000 places change today) done when no one has local
  edits, so nothing conflicts. Add that commit to
  `.git-blame-ignore-revs`. Also `.editorconfig`.
- [x] 9b.11 (done 2026-12-20: 472 → 0; allow-list with reasons in `Cargo.toml` `[workspace.lints.clippy]`; CI runs `-D warnings`) **Lints.** `cargo clippy --workspace --all-targets` clean (or a
  documented allow-list in `Cargo.toml` `[workspace.lints]`).
- [x] 9b.12 **Dependency checks.** `cargo-deny` (`deny.toml`: licences
  allowed, banned crates, duplicate versions, advisories) and `cargo-audit`.
  This also double-checks the licence list from phase 2.
- [x] 9b.13 **CI** (`.github/workflows/ci.yml`) on every PR: fmt, clippy,
  tests on SQLite, tests on MySQL (service container), `cargo-deny`,
  vscan over every bundled free theme, on Linux, plus a macOS and Windows
  build (Windows is supported: `run.ps1`, `run.cmd`). Cache `target/`.
- [x] 9b.14 **Dependabot** (or Renovate) for Cargo and GitHub Actions.

**Releases:**
- [x] 9b.15 **Release workflow** on a `v*` tag: build `vuuut` for Linux
  (x86_64, aarch64, musl static), macOS (Intel, Apple Silicon) and Windows;
  attach archives with SHA-256 checksums (and signatures, e.g. cosign or
  minisign) and the changelog section to the GitHub release.
- [x] 9b.16 **Install paths**: the release binaries, `vuuut-cli`, and
  decide on a Docker image (optional; the project promises SQLite needs no
  Docker) and a Homebrew tap. **Done 2026-12-20 (user chose all three):**
  `install.sh` / `install.ps1` (checksum-verified), `Dockerfile` (source) +
  `Dockerfile.release` (ghcr.io, amd64+arm64, from the release binaries),
  `packaging/homebrew/` formula rendered by the release workflow into
  `<owner>/homebrew-vuuut`. The binary embeds Wayletter (`crates/vuuut/build.rs`)
  and writes it into an empty themes folder on first start; the default
  `active_theme` is now `wayletter` (was the deleted `source`).
  **The user, before the tag:** create the public repo
  `anisulkibria/homebrew-vuuut` and a `HOMEBREW_TAP_TOKEN` secret (without it
  the Homebrew job does nothing); the install URLs assume the repo is
  `anisulkibria/vuuut` (10.4).
- [x] 9b.17 **Upgrade notes**: how a site moves between versions (backup,
  replace binary, restart; migrations run themselves), and how to roll back.

**Documentation and policies:**
- [ ] 9b.18 **Docs site** at vuuut.com (or `docs.vuuut.com`): install,
  configuration, admin guide per tool and app, theme development
  (`{{vuuut_head}}`, every `{{#get}}` resource, vscan rules), Admin and
  Content API, migrating from Ghost/WordPress/Substack. Source in `docs/`.
- [x] 9b.19 **Privacy statement** (`docs/privacy.md`, 2026-12-20; on by default: IndexNow on publish and Let's Encrypt, nothing in visitors' browsers): what a Vuuut site sends to third parties
  by default (after phase 5: nothing except services the owner turns on),
  no telemetry. Owners need this for their own GDPR notices.
- [x] 9b.20 (GitHub Discussions still to be switched on by the user) **Support channels**: where users ask questions (GitHub
  Discussions or a forum on vuuut.com), where paid theme buyers get support
  (vuuut.com/helpdesk), and what is out of scope for GitHub issues.
- [x] 9b.21 **Public roadmap** (`ROADMAP.md`, 2026-12-20: Next / Later / Under the hood, no dates; ideas via Discussions): a short `ROADMAP.md` or GitHub project, so
  contributors see what is planned (`docs/roadmap-suggestions.md` is the
  starting point).
- [ ] 9b.22 **Example and starter theme**: a small free theme under MIT
  that shows the Vuuut helpers, for theme developers (separate from the
  paid ones) (2026-12-20: the user will decide later whether it is the second free theme.)

**Done when:** a stranger can clone, build, test, report a bug, report a
vulnerability privately and open a PR using only what is in the repo; CI is
green on `main`.

**Progress 2026-12-20.** User decisions: one contact for now,
**support@vuuut.com** (security, conduct, trademark); **DCO** sign-off (CI
job `sign-off` checks every PR commit). Done: README help/contributing/
trademark links; CONTRIBUTING, CODE_OF_CONDUCT (Covenant 2.1), SECURITY
(GitHub private advisory or email; 3/10 working days; latest minor only),
CHANGELOG (7.0.0 + semver policy listing the public surface), TRADEMARK;
issue forms (bug, feature, theme compatibility; blank issues off; links to
Discussions, private advisory, helpdesk), PR template, CODEOWNERS,
Dependabot (cargo weekly grouped, actions monthly); `rust-toolchain.toml`
(1.99.1), `rust-version = "1.99"`, `publish = false` on every crate;
`rustfmt.toml` (max_width 120), `.editorconfig`; `deny.toml`; `ci.yml`
(fmt and clippy report-only for now, cargo-deny, tests on SQLite + MySQL
service, macOS + Windows builds, DCO); `release.yml` (6 targets incl. musl,
archives + SHA-256 + SHA256SUMS, notes from the changelog section);
install.md before-upgrade + rollback; test `free_themes_scan_clean`
(vscan over Wayletter, no errors or warnings).
**cargo-deny found 25 advisories in Cargo.lock, now fixed:** lettre
0.11.23→0.11.26 (SMTP command/header injection, STARTTLS injection, DoS),
serde_json →1.0.157, url →2.5.9, curve25519-dalek →5.1, rustls-webpki,
webpki-roots (distrusted CAs), yanked serde/pin-project-lite/ecdsa, zip
2→9 (5 extraction advisories; our code never called `extract`, three call
sites adapted to fallible names), rsa 0.9→0.10 for federation signing
(Marvin timing attack; JWK `n`/`e` now trimmed of limb padding),
rustls-pemfile (unmaintained) replaced by rustls's own PEM reader with a
new test. Documented exceptions in `deny.toml`: rsa 0.9 left only in
sqlx-mysql (public key only), crypto-bigint 0.5 via mpp/alloy, SQLite CVE
(needs an attacker-written db + wal; Vuuut opens only its own) until
**sqlx 0.9**, unmaintained chrono/chrono-tz (→ jiff) and ttf-parser
(→ skrifa).
**Left in 9b:** 9b.10 run `cargo fmt --all` + `.git-blame-ignore-revs`,
and 9b.11 `cargo clippy --fix` (474 warnings) — both when the user's tree
is clean, then make CI strict; release signing (cosign/minisign key);
GitHub settings: enable Discussions and private vulnerability reporting,
create labels (`good first issue`, `theme compatibility`); 9b.16, 9b.18, 9b.20, 9b.22.

---

## Phase 10: release

- [x] 10.1 Merge `table-consolidation` into `main` (done 2026-12-20 at `13bf933`; merge again before the tag).
- [ ] 10.2 The user renames their dev database:
  `cd content/data && for e in "" -wal -shm; do [ -f ghost-dev.db$e ] && mv ghost-dev.db$e vuuut-dev.db$e; done`
- [ ] 10.3 VPS: backup first (deploy memory recipe), then rebuild vuuut
  **and** vuuut-pro together (the CMS reads only `VUUUT_*` now). Tenants
  convert to the squashed ledger on their next start; check
  `select min(version) from _sqlx_migrations` is 1001 on each.
- [ ] 10.4 The user renames the GitHub repo `rust-ghost` → `vuuut`; then
  update the URLs in README, `vuuut-cli` (`src/main.rs`, README) and
  vuuut-pro (`INSTALL.md`, `settings.rs` default repository, tests).
- [ ] 10.5 Tag the release **v7.0.0**.
- [ ] 10.6 vuuut.com: configure DNS and hosting; `/themes` (store),
  `/helpdesk`, and `stripe.vuuut.com` (phase 5b) live before the release
  links to them.

---

## Later (not before launch)

The short list for the next session, including the user's tasks, is
[`docs/future-work.md`](future-work.md).

- Delete `migrations/legacy/` and the legacy step in `pool.rs` once every
  known database has a ledger at 1001+.
- Table renames to match code: `dummy_*` → `demo_*` (migration 1050+).
- Split `vuuut-admin-ui` (130k lines) into more crates if build times hurt.
- **`vuuut-explore`**: a sibling app (like `vuuut-pro`) for the public
  directory of Vuuut sites on vuuut.com. The CMS already sends to it once
  Explore is switched on; the contract and the app's job list are in
  [`docs/explore.md`](explore.md).

---

## Log

Newest first. Date, phase/task, what was done, what was verified, anything
surprising.

- 2026-12-20: 9.1 (all but the user's `theme_files` test): vscan temp-dir
  flake fixed; the ecom address test passes; the dummies flake did not
  reproduce.
- 2026-12-20: **9.2 done.** Release build on MySQL: demo + all tool samples
  loaded, 716-page crawl clean. Fixed what it found (two `bool` decodes on
  MySQL, five dead links). admin-ui + db: 972 passed, 1 failed (known) on
  both engines. Not exercised by the crawl: form submissions beyond the
  demo loaders (the test suites cover those on both engines now).
- 2026-12-20: 9.2 tests part. MySQL workspace run from 41 failures to the
  known one; SQLite unchanged (known one). Fixes listed under 9.2; migration
  1050 widens `dummy_batches.label` on MySQL. Also: top posts never ranked
  by signups on either engine (`ORDER BY 4 + 5` is a constant).
- 2026-12-20: **stage 3 done.** SQLite: 2391 passed, 1 failed (the known
  `theme_files` test in the user's file). MySQL: 2351 passed, 41 failed,
  all MySQL-port gaps listed under 9.2 (none are in moved code paths;
  every one passes on SQLite). Admin members screens checked by hand on a
  scratch site (release build). 6.1 still waits for the user's
  `dummies.rs`/`theme_files.rs` commit; three temporary aliases remain
  until then.
- 2026-12-20: 7.2 eight files split (render, api, front and db tests pass
  after each). Largest non-test file now `vscan_rules.rs`; next 1,981
  (`admin-ui/saving.rs`).
- 2026-12-20: 7.3 nine theme tests → one `themes` test target.
- 2026-12-20: 7.1 vuuut-api grouped into admin/, members/, automations/,
  stripe/, newsletters/ (workspace check clean first try).
- 2026-12-19: 6.8 stray `src/` files → `assets/`.
- 2026-12-19: 6.7 api `announce` → `pings` (seo tests pass).
- 2026-12-19: 6.6 calendars folder (calendar tests pass).
- 2026-12-19: 6.5 `property_feeds` (property tests pass).
- 2026-12-19: 6.4 menus: one `menus` module per crate (workspace check clean).
- 2026-12-19: stage 3 started. 6.2 + 6.3 (one commit): admin-ui modules
  `community`, `directory`. Quick check: admin-ui lib + community +
  porchlight tests pass (bar the known `theme_files` one).
- 2026-12-19: 5.1b editor assets self-hosted (Font Awesome + en_US
  dictionary beside the Koenig bundle, help links → vuuut.com/helpdesk);
  new admin-ui test pins it.
- 2026-12-19: 5b.3 broker built in `../vuuut-stripe` (14 tests, clippy
  clean, key and error pages checked in Chrome); 5b.5 checked. 5b.4 waits
  for the user's Connect `client_id`s (5b.2). 5b.1 quick check: payments +
  api 308 passed, 0 failed.
- 2026-12-19: 5b.1 crate rename `vuuut-stripe` → `vuuut-payments`
  (workspace check clean).
- 2026-12-19: 5.1d admin and certificate fonts self-hosted; Wayletter's
  fonts self-hosted (5.1c). Front + admin-ui tests: 755 passed, 1 failed
  (the known `theme_files` demo test).
- 2026-12-19: phase 5 (all but 5.1b/5.1c and 5.5/5b). Explore → vuuut.com
  (`EXPLORE_URL`, payload gains `vuuut`); help and integrations links →
  vuuut.com/helpdesk; Unsplash key swapped and credits tagged `vuuut`
  (editor asset version 1.8.52); "Free Ghost themes" label; Ghost's five
  frontend apps and Leaflet vendored and served from `/public/apps/`. Caught
  in review: the page-builder canvas stripped Portal by the name
  `portal.min.js`, which the versioned file no longer matched; the pattern
  now matches both. Tests: 2390 passed, 1 failed (known). Live check on the
  dev site: Portal opens, no request to a Ghost or CDN host; Wayletter's
  Google Fonts found (5.1c).
- 2026-12-19: **stage 1 done.** Full workspace run: 2390 passed, 1 failed
  (the known `theme_files` test in the user's file). Explore contract
  written (`docs/explore.md`) for the future `vuuut-explore` app; 5.6 and
  5.7 answered.
- 2026-12-19: phase 8. Deleted the five Ghost-port docs (user). Theme
  guides in `docs/themes/` (`events.md`, `people.md`) with a new index
  `docs/themes/README.md`: `{{vuuut_head}}`, the seven placeholder helpers,
  custom fields, every added `{{#get}}` resource by tool. README 901 → ~150
  lines: overview, quick start for Linux, macOS and Windows (tools, clone,
  run, data location, run scripts), doc index; the rest moved verbatim to
  `docs/install.md` (+ new "Running as a service": systemd, launchd plist,
  Windows Task Scheduler), `docs/configuration.md` (+ MySQL) and
  `docs/development.md` (stale test count and flux note fixed).
  `table-consolidation.md` 1,122 → 100 lines (kept its name: the legacy
  migration archives cite it and can't change). Screenshot scripts →
  `tools/screenshots/`; they and `builder-layouts/editor-shot.mjs` no longer
  hard-code a local Playwright or Chrome path (`PLAYWRIGHT`, `CHROME_PATH`).
  No tracked file contains a personal path now. The three-OS commands are
  still untested on Linux and Windows (9.5).
- 2026-12-19: flaky under load: admin-ui `tests/dummies.rs`
  `removal_keeps_tags_in_use_by_other_batches_and_edits_with_the_same_timestamp`
  failed once in a parallel run and passed 3/3 alone (phase 9.1). Phase 3
  quick tests: 1739 passed, 1 failed (known `theme_files`); `social_media`
  could not start (disk at 99%, `target/debug` cleared) and passed in the
  phase 4 run (1440 passed, 2 failed: `theme_files` and that flake).
- 2026-12-19: phase 4 (user: theme names and theme folder names are not
  touched). Removed 34 competitor names from the admin search synonyms
  (forums, support, events, booking, LMS, CRM); reworded the module headers
  of booking, events, forums, lms and support; Figma/Webflow/Illustrator/…
  in sample data became generic skills (portfolio, jobs, LMS, demo product,
  placeholders, two tests); Halyard's fake integrations became Chat,
  Payments, Email, CRM, Docs, Helpdesk, Issues, Billing; the demo script's
  "week without Figma" and "Webflow, Framer" lines; one line in
  `table-consolidation.md`. Test `combinations_follow_shopify_order` →
  `combinations_follow_option_order`. Builder (4.3) was already "VBuilder";
  only the `.elementor-*` selectors it reads remain, as data. **Kept:** the
  event "joining link (Zoom, Meet…)" and "sign-up link (Eventbrite…)"
  hints and the booking "Already use Calendly…? Paste the link" hint (real
  services the field links to), Mailchimp in the members CSV import, the
  Figma portfolio link type, React/SwiftUI-style frameworks, "Illustrator"
  as a job title, importer code names. Brightside and `agency.rs` wait for
  the user's commit. Memory notes are private and not published, so left.
- 2026-12-19: phase 3 (all but 3.4/3.5, which wait for the user's
  Brightside and demo-content commits). Version 7.0.0; About shows Vuuut's
  version first and "Ghost compatibility" below it; danger-zone footer says
  Vuuut. `vuuut_core::VERSION` + `user_agent(purpose)`: every outgoing
  request sends `Vuuut/7.0.0 (purpose; +https://vuuut.com)` (oEmbed keeps a
  browser-shaped one). Themes page: the ghost-theme.com gallery and the
  Lemon Squeezy script are gone; one card links to vuuut.com/themes.
  Reworded: Slack default name, Zapier heading, webhook note, journeys,
  newsletters, email transport, routes default, popups, social web, image
  version labels ("Imported original/size"), llms.txt intro. Kept on
  purpose: the Zapier "Ghost" app name, the redirects format, importers,
  gscan rule text, the official Ghost themes list (phase 5).
- 2026-12-19: phase 2. `LICENSE` (2027 Vuuut + Ghost Foundation) and
  `THIRD-PARTY-NOTICES.md` (Ghost files, Koenig 1.8.51, gscan rules, React
  18.3.1, Noto fonts, Natural Earth, Unsplash links, host-provided MMDB).
  Removed 27 test-upload images committed under
  `crates/vuuut-admin-ui/content/` and ignored `crates/*/content/`. Secret
  scan of tree and history clean. 2.6 moved to release time: only Wayletter
  ships free; the other themes stay here for testing until then.
- 2026-12-19: phases grouped into five stages (user: tests take too long).
  The full suite runs at the end of each stage; each phase commit gets a
  quick check plus its crates' tests. Stage 1 baseline after phase 1:
  2390 passed, 1 failed (the known `theme_files` test).
- 2026-12-19, **phase 1 done.** 1.1 cleanup script prefix `vuuut_test_`.
  1.2 five `.pyc` untracked, `__pycache__/` + `*.pyc` ignored. 1.3
  `translate.py` and `column_kinds.py` deleted; `schema_kinds.rs` is now
  kept by hand (header says so), README/module-pattern updated. 1.4 deleted
  the bitewing, breezeway, ridgecap, tempra and hvac generators and three
  snapshots; kept `roofing.py` + `snapshots/stormline.html`, which the live
  stormline theme's generator uses; README examples now use whereas.
  1.5 `koenig-saving.cjs` was failing on its own fake page, not the editor:
  it lacked `documentElement` (dark mode) and the save button, still used
  `/ghost/posts/`, and expected "Save post" where a clean editor now says
  "Saved". 14/14 pass. 1.6 `modules.rs` → `charts.rs` (the chart and number
  helpers several screens share; a better fit than growing `analytics.rs`),
  the `/modules/` redirect inlined in `lib.rs`. 1.7 Cargo.toml comments.
- 2026-12-19: crate rename confirmed: `crates/vuuut-stripe` → `vuuut-payments`.
- 2026-12-19: added phase 9b (open-source essentials: community files,
  trademark and contributor terms, fmt/clippy/deny/CI, release builds,
  docs site, privacy statement). The code is not rustfmt-formatted today.
- 2026-12-19: phase 0 answered (see the table). Added 2.6 (paid themes leave
  the public repo), 2.7 (open-source readiness), phase 5b (`vuuut-stripe`),
  10.6 (vuuut.com).
- 2026-12-19: plan written. Phase 4 scope set by the user: remove other
  brand names, but not payment processors and other connected services;
  code names change only where the brand is a comparison (task 4.7).
- 2026-12-20: **stage 4 done** (phases 6.1, 8, 9 and 9b, everything not
  waiting on the user). Full workspace after fmt + clippy: SQLite 2398
  passed, 0 failed; MySQL 2397 passed, 1 failed (`sitemap` migration hit
  "error reading communication packets" from the local MySQL; reran 3/3
  green). Remaining work: [future-work.md](future-work.md).
- 2026-12-20: CMS licence changed from MIT to AGPL-3.0-only (LICENSE, Cargo `license`, Homebrew formula, README, notices, trademark, contributing). Ghost's MIT text kept in THIRD-PARTY-NOTICES.md; themes keep their own licences.
- 2026-12-20: 2.4 done. Wayletter MIT, the other 32 themes under the theme EULA; Vuuut copyright year is 2027 everywhere (launch year).

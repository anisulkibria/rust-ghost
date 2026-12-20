# Future work

What is left after the 2026-12-20 sessions, grouped by who does it and
when. The checklist with the details is [launch-plan.md](launch-plan.md);
this page is the short list to start the next session from.

**Status (2026-12-20):** every agent-side phase is done (70 of 85 plan
items). All commits through `0cf84d2` are pushed to `table-consolidation`
and `main`. **Next comes a round of admin-ui refinements and theme work;
this list waits until that is finished.** When this list is picked up again,
merge `main` back first: the refinements will have landed since.

## 1. The user (blocks the release)

- **Stripe Connect platform** (plan 5b.2): create Vuuut's Connect platform
  in Stripe and give its `client_id`s (live and test). Then 5b.4 (the CMS
  uses them), 5b.6 (end-to-end test in test mode) and 5.5 follow.
- **Fresh installs on Linux, macOS and Windows** (9.5): an empty machine,
  the install script or a release binary, `vuuut setup`, first post,
  restart. Every command in the README and `docs/install.md` must work as
  written.
- **GitHub settings:** turn on Discussions and private vulnerability
  reporting; create the labels `good first issue` and
  `theme compatibility`; decide on release signing.
- **Homebrew:** create the public repo `anisulkibria/homebrew-vuuut` and a
  `HOMEBREW_TAP_TOKEN` secret (fine-grained, contents: write on that repo).
  Without it the release's Homebrew job does nothing.
- **Check CI** on GitHub's Actions tab after the next push (the `gh` CLI
  is not installed locally).
- **Starter theme** (9b.22): decide whether the second free theme is a
  small MIT starter theme for theme developers.
- **AGPL follow-ups** (licence changed 2026-12-20): consider an "About /
  Source code" link in the admin that shows the copyright, the no-warranty
  line and a link to the source (AGPL §0 "Appropriate Legal Notices" and
  §13 for modified network copies), and decide whether the paid-theme EULA
  should say themes are separate works that only interact with Vuuut through
  templates.

## 2. Release day (plan phase 10)

1. Merge `table-consolidation` into `main` again (10.1).
2. Move the paid themes to a private `vuuut-themes` repo with an EULA
   each; switch the tests that still borrow Margin and other paid themes
   to Wayletter; make the `*_theme.rs` tests and the demo tool skip a
   theme that is not installed (2.4, 2.6).
3. Scan the tree and git history for secrets once more, then publish a
   fresh-history public repo (2.7).
4. The user renames the dev database `ghost-dev.db` → `vuuut-dev.db`
   (10.2) and the GitHub repo `rust-ghost` → `vuuut` (10.4); update the
   URLs in README, `vuuut-cli` and vuuut-pro. The install scripts, Docker
   image and Homebrew formula already assume `anisulkibria/vuuut`.
5. VPS: back up, then rebuild vuuut and vuuut-pro together (10.3).
6. vuuut.com DNS and hosting: `/themes`, `/helpdesk`, `stripe.vuuut.com`
   live before the release links to them (10.6).
7. Tag **v7.0.0** (10.5). The release workflow builds six targets, the
   Docker image and the Homebrew formula.

## 3. After launch

- **Docs site** at vuuut.com or docs.vuuut.com (9b.18).
- **Dependencies:** sqlx 0.8 → 0.9 (clears the SQLite CVE exception and
  rsa 0.9 in sqlx-mysql); chrono/chrono-tz → jiff; ttf-parser → skrifa
  (PDF invoices). Each is an exception in `deny.toml`; remove it when done.
- **A `dialect_coverage` rule for `||`** string concatenation (it means OR
  on MySQL; see the MySQL traps).
- **Clippy allow-list** in the root `Cargo.toml`: revisit `result_large_err`
  (boxing `VuuutError`) if error handling is ever reworked.
- **Docker image:** build and run it once locally (Docker was not running
  when it was written).
- Delete `migrations/legacy/` once every known database is at 1001+.
- Table renames to match code: `dummy_*` → `demo_*`.
- Split `vuuut-admin-ui` into more crates if build times hurt.
- **`vuuut-explore`**, the public directory of Vuuut sites
  ([explore.md](explore.md)).
- Separate contact addresses (security@, conduct@) instead of
  support@vuuut.com for everything.

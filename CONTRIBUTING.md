# Contributing to Vuuut

Thank you for helping. This page covers how to build and test Vuuut, the
rules the code follows, and how a change gets merged.

Questions about *using* Vuuut belong in
[GitHub Discussions](https://github.com/anisulkibria/rust-ghost/discussions),
not issues. Security problems never go in a public issue: see
[SECURITY.md](SECURITY.md).

## Before you start

- **Bugs:** open an issue with the bug template first, unless the fix is a
  one-liner.
- **Features:** open an issue to discuss it before writing code. Vuuut is
  large, and a feature that fits one site may not belong in every site.
- **Small fixes** (typos, docs, an obvious bug) can go straight to a pull
  request.
- Issues labelled `good first issue` are small and self-contained.

## Building

You need Rust, Git, a C compiler and NASM; the [README](README.md#1-install-the-tools)
lists the commands for Linux, macOS and Windows. The toolchain version is
pinned in `rust-toolchain.toml`, and `rustup` installs it on first build.

```bash
cargo run                 # build and start on http://localhost:1971
cargo check --workspace --tests
```

A debug build of the whole workspace with its tests needs about 25 GB of
disk. To keep that down:

```bash
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
```

## Testing

```bash
cargo test --workspace                    # everything, on SQLite
cargo test -p vuuut-admin-ui --test ecom  # one crate, one test file
```

**Every change that touches SQL is tested on both engines.** SQLite is the
default; MySQL needs a server:

```bash
docker run -d --name vuuut-mysql -e MYSQL_ROOT_PASSWORD=rootpw -p 13306:3306 mysql:8.4
export VUUUT_TEST_MYSQL_URL='mysql://root:rootpw@127.0.0.1:13306'
cargo test --workspace
```

Each test creates and drops its own database. SQLite hides many mistakes
that MySQL rejects, so a change that passes only on SQLite is not done. The
common traps:

- Long text columns (`MEDIUMTEXT` on MySQL) are read through
  `vuuut_db::types::Text`, not `String`.
- `SUM()`, and `COALESCE()` over an unsigned column, return `DECIMAL` on
  MySQL: wrap them in `CAST(… AS SIGNED)`.
- `||` is OR on MySQL; use `CONCAT()`.
- SQLite-only syntax (`datetime('now')`, `INSERT OR IGNORE`, `ON CONFLICT`,
  JSON functions) goes through `vuuut_db::dialect::sql(…)`.
  `crates/vuuut-db/tests/dialect_coverage.rs` fails if you forget.

Tests use the free **Wayletter** theme (`content/themes/wayletter`). Don't
write a test that depends on any other bundled theme; those are paid themes
and are not in every checkout.

## The rules the code follows

- **Admin tools** follow one pattern: read
  [docs/module-pattern.md](docs/module-pattern.md) before adding one.
- **Migrations** live in `migrations/sqlite/` and `migrations/mysql/`. A
  schema change is a new file with the next free number, in *both*
  directories. Never edit a migration that has been merged.
  [migrations/README.md](migrations/README.md) has the details.
- **New settings** go in `site_settings` and
  `crates/vuuut-db/assets/default-settings.json`.
- **Ghost compatibility** matters: the Content and Admin APIs and the theme
  helpers behave like Ghost's. If you change one, say so in the pull request.
- **Formatting:** `rustfmt.toml` and `.editorconfig` hold the settings.
  Run `cargo fmt --all` before committing; CI fails on unformatted code.
- **Lints:** `cargo clippy --workspace --all-targets -- -D warnings` must pass.
  Allowed lints, each with its reason, are in the root `Cargo.toml`
  (`[workspace.lints.clippy]`); add to that list only with a reason.
- **Comments** explain *why*, not *what*. Keep them short.
- **No new dependencies** without saying why in the pull request. Every
  dependency's licence must be on the list in `deny.toml`.

## Commits and sign-off

Write the commit subject as what the change does, in the present tense
("Fix the cart count on cached pages"), and use the body to explain why.

Every commit must be **signed off** under the
[Developer Certificate of Origin](https://developercertificate.org/): by
adding the line below you confirm that you wrote the change, or have the
right to submit it, under the project's licence, the GNU AGPL v3 (AGPL-3.0-only).

```
Signed-off-by: Your Name <you@example.com>
```

`git commit -s` adds it for you. A pull request with unsigned commits can't
be merged; `git rebase --signoff main` fixes existing commits.

## Pull requests

1. Fork, then branch from `main`.
2. Make the change, with tests.
3. Run `cargo test` for the crates you touched, on SQLite and MySQL.
4. Add a line under **Unreleased** in [CHANGELOG.md](CHANGELOG.md) if users
   or theme developers will notice the change.
5. Open the pull request and fill in the checklist.

CI runs formatting, lints, the tests on both engines, the dependency checks
and the theme checker. A maintainer reviews every pull request; expect
questions. Small, focused pull requests are reviewed fastest.

## Code of conduct

Everyone taking part follows the [code of conduct](CODE_OF_CONDUCT.md).

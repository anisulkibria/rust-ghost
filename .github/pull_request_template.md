## What this changes

<!-- What does this pull request do, and why? Link the issue: "Fixes #123". -->

## Checklist

- [ ] Tests added or updated for the change.
- [ ] `cargo test` passes for the crates I touched on **SQLite**.
- [ ] …and on **MySQL** (`VUUUT_TEST_MYSQL_URL`), if the change touches SQL.
- [ ] A schema change is a new migration in **both** `migrations/sqlite/` and `migrations/mysql/`; no merged migration was edited.
- [ ] Docs updated, if behaviour or configuration changed.
- [ ] A line under **Unreleased** in `CHANGELOG.md`, if users or theme developers will notice.
- [ ] Every commit is signed off (`git commit -s`), as described in `CONTRIBUTING.md`.

## Compatibility

<!-- Does this change a theme helper, the Content or Admin API, a config key, a VUUUT_* variable or a command? If so, which, and is it breaking? -->

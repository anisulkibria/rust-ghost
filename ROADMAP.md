# Roadmap

What we plan to work on after 7.0. It's a direction, not a promise: order
and scope change with what people using Vuuut ask for. Nothing here has a
date.

Want something that isn't here, or care a lot about something that is?
Say so in [GitHub Discussions](https://github.com/anisulkibria/rust-ghost/discussions)
(Ideas). Before starting work on a roadmap item, open an issue so we can
agree on the approach.

## Next

- **Quizzes and surveys.** Multi-page surveys, scored quizzes and
  personality quizzes, built on the Polls engine.
- **Notifications.** One place to choose who gets which email or admin
  alert: new members, orders, bookings, form responses, comments.
- **Privacy and legal.** Members can export or delete their own data
  (GDPR requests); privacy and terms page templates; how long each kind of
  data is kept.
- **Accessibility.** WCAG 2.1 AA for the free theme and the admin, a
  contrast check of the active theme, and warnings for missing alt text.

## Later

- **Donations and fundraising.** Campaigns with goals, recurring gifts and
  donor receipts.
- **Translations.** Posts and pages in more than one language (today,
  Languages covers menus and the interface).
- **Storage.** Uploads on S3-compatible storage, with a CDN address.
- **Activity log.** Who changed what, in every tool.
- **Content calendar.** Scheduled posts, newsletters, social shares and
  events in one month view.
- **Broken link checker.** Finds dead links and missing images in posts
  and offers a redirect.

## Under the hood

- **Dependencies.** Move to sqlx 0.9, replace `chrono` with `jiff`, and
  replace `ttf-parser` with `skrifa` (the last two are no longer
  maintained; see `deny.toml`).
- **Code health.** One formatting pass over the whole codebase, then
  formatting and lints enforced in CI.
- **Signed releases.** Signatures alongside the SHA-256 checksums.
- **A starter theme.** A small MIT-licensed theme showing every Vuuut
  helper, for theme developers.

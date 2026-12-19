# Third-party notices

Vuuut is MIT-licensed (see `LICENSE`). It began as a Rust port of
[Ghost](https://github.com/TryGhost/Ghost), and it ships some files made by
others. This file lists them, where they came from and their licences.

Rust crate dependencies are not listed here. Each one carries its own
licence, shown by `cargo deny list` or on crates.io.

## Ghost

Vuuut's APIs, theme engine, card output, settings and database schema follow
Ghost, and several files are taken from it directly.

- **Licence:** MIT. Copyright (c) 2013-2026 Ghost Foundation. The full text
  is in `LICENSE`.
- **Files taken directly:**
  - `crates/vuuut-mail/assets/email-templates/**`: newsletter templates and
    partials.
  - `crates/vuuut-mail/assets/comment-templates/**`: comment notification
    emails.
  - `crates/vuuut-render/src/transistor.js`: the Transistor embed script.
  - `crates/vuuut-render/tests/ghost-card-output.*`: reference card output,
    used by tests.
  - `crates/vuuut-db/src/ghost_schema.json`: Ghost 6.76 schema, used for
    Ghost import and export.

## Koenig editor

- **File:** `crates/vuuut-admin-ui/assets/koenig-lexical.umd.js`, the post
  editor (`@tryghost/koenig-lexical` 1.8.51).
- **Source:** https://github.com/TryGhost/Koenig
- **Licence:** MIT. Copyright (c) 2013-2026 Ghost Foundation.
- **Bundled inside it:** Lexical (MIT, Meta Platforms, Inc.) and Koenig's
  other npm dependencies, under their own permissive licences (see Koenig's
  `package.json`).

## gscan

- **Files:** `tools/vscan-rules.js` and the rule table it writes for
  `vscan`. The rule codes, levels and wording come from gscan 6.6.1.
- **Source:** https://github.com/TryGhost/gscan
- **Licence:** MIT. Copyright (c) 2013-2026 Ghost Foundation.

## React

- **Files:** `crates/vuuut-admin-ui/assets/react.production.min.js` and
  `react-dom.production.min.js` (React 18.3.1).
- **Source:** https://github.com/facebook/react
- **Licence:** MIT. Copyright (c) Facebook, Inc. and its affiliates.
- `react-jsx-runtime.js` beside them is Vuuut's own small shim.

## Noto fonts

- **Files:**
  - `crates/vuuut-api/assets/fonts/NotoSans-Regular.ttf` and
    `NotoSans-Bold.ttf`: invoice and slip PDFs.
  - `crates/vuuut-api/assets/fonts/NotoSansBengali-Regular.ttf`
  - `crates/vuuut-admin-ui/assets/noto-sans-bengali-v33.woff2`: admin
    Bengali text.
- **Source:** https://github.com/notofonts
- **Licence:** SIL Open Font License 1.1. Copyright 2022 The Noto Project
  Authors. The full text ships beside the fonts: `fonts/OFL.txt` and
  `noto-sans-bengali-OFL.txt`.

## Natural Earth

- **Files:** `crates/vuuut-admin-ui/assets/world-map.json` (country outlines
  for the analytics map) and the country names in
  `crates/vuuut-core/src/countries.rs`. Both come from Natural Earth v5.1.2.
- **Source:** https://www.naturalearthdata.com
- **Licence:** Public domain.

## Images in demo content

The demo content and theme demos link to photos on `images.unsplash.com`
rather than shipping them. Those photos are under the
[Unsplash License](https://unsplash.com/license). They are free to use, and
attribution is not required.

## Data the site owner adds

Vuuut can read an IP-to-country database the host provides
(`dbip-country-lite.mmdb` or `GeoLite2-Country.mmdb`). It is not shipped.
DB-IP Lite is CC BY 4.0, so a site that uses it should credit DB-IP
(https://db-ip.com). GeoLite2 has its own MaxMind licence.

# Third-party notices

Vuuut is licensed under the GNU Affero General Public License, version 3
(see `LICENSE`). It began as a Rust port of
[Ghost](https://github.com/TryGhost/Ghost), and it ships some files made by
others. This file lists them, where they came from and their licences.

Rust crate dependencies are not listed here. Each one carries its own
licence, shown by `cargo deny list` or on crates.io.

## Ghost

Vuuut's APIs, theme engine, card output, settings and database schema follow
Ghost, and several files are taken from it directly.

- **Licence:** MIT. Copyright (c) 2013-2026 Ghost Foundation. The full text
  is [at the end of this file](#ghost-mit-licence); it covers the files
  below and the parts of Vuuut derived from Ghost.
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

## Ghost's frontend apps

Served by every Vuuut site from `/public/apps/`, so visitors' browsers do not
load them from a CDN. Copied unchanged from the `umd` builds on jsDelivr.

- **Files** in `crates/vuuut-front/assets/apps/`:
  - `portal-2.72.67.min.js`: `@tryghost/portal`, member signup, sign-in
    and account.
  - `sodo-search-1.9.11.min.js` and `.css`: `@tryghost/sodo-search`, the
    search overlay.
  - `comments-ui-1.6.463.min.js`: `@tryghost/comments-ui`.
  - `signup-form-0.4.12.min.js`: `@tryghost/signup-form`, the embeddable
    signup form.
  - `announcement-bar-1.1.680.min.js`: `@tryghost/announcement-bar`.
- **Source:** https://github.com/TryGhost/Ghost (`apps/`)
- **Licence:** MIT. Copyright (c) 2013-2026 Ghost Foundation.

## Leaflet

- **Files:** `crates/vuuut-front/assets/apps/leaflet-1.9.4/` (script,
  stylesheet, five images, and its `LICENSE`), for the Maps tool. They match
  the published integrity hashes of Leaflet 1.9.4.
- **Source:** https://leafletjs.com
- **Licence:** BSD 2-Clause. Copyright (c) 2010-2023, Volodymyr Agafonkin;
  Copyright (c) 2010-2011, CloudMade.

## Koenig editor

- **File:** `crates/vuuut-admin-ui/assets/koenig-lexical.umd.js`, the post
  editor (`@tryghost/koenig-lexical` 1.8.51).
- **Source:** https://github.com/TryGhost/Koenig
- **Licence:** MIT. Copyright (c) 2013-2026 Ghost Foundation.
- **Modified:**
  - The three Unsplash credit links say `utm_source=vuuut` instead of
    `ghost`, as Unsplash requires the registered app's name.
  - The Markdown card loads Font Awesome and the spell-check dictionaries
    from beside the bundle (the files below) instead of maxcdn and jsDelivr.
    A line at the top of the bundle records its own URL for this.
  - Its help links point to https://vuuut.com/helpdesk/.
  - Left as they are, because Vuuut never runs them: emoji-mart's jsDelivr
    fallbacks (the emoji data is bundled and the native set is used) and
    the `static.ghost.org` images in Koenig's email templates (Vuuut
    renders cards with `target: 'html'` and builds emails itself).
- **Bundled inside it:** Lexical (MIT, Meta Platforms, Inc.) and Koenig's
  other npm dependencies, under their own permissive licences (see Koenig's
  `package.json`).

## Markdown card: Font Awesome and spell-check dictionary

- **Files:** `crates/vuuut-admin-ui/assets/font-awesome-4.7.0.min.css` and
  `fontawesome-webfont-4.7.0.woff2` (the Markdown card's toolbar icons),
  `spellcheck-en_US.aff` and `spellcheck-en_US.dic` (its spell checker).
  They're served with the editor at `/vuuut/assets/<version>/`.
- **Font Awesome 4.7.0** by Dave Gandy (http://fontawesome.io): the font is
  under the SIL Open Font License 1.1 and the CSS under MIT. The CSS keeps
  only the woff2 source. Licence: `font-awesome-LICENSE.txt`.
- **en_US dictionary:** Hunspell en_US from SCOWL, the copy distributed with
  codemirror-spell-checker 1.1.2 (MIT), converted from Latin-1 to UTF-8. Copyright 2000-2018 Kevin Atkinson
  and others, under the permissive SCOWL and Ispell (BSD) terms in
  `spellcheck-en_US-LICENSE.txt`.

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

## Admin and certificate fonts

- **Files:** `crates/vuuut-front/assets/apps/fonts/`: Outfit, Fraunces and
  Roboto Mono (the admin), Fraunces and Inter (course certificates), as
  latin and latin-ext variable woff2 files from Google Fonts, served at
  `/public/apps/fonts/`.
- **Licence:** SIL Open Font License 1.1. The full text for each family is
  beside the files (`*-OFL.txt`).

## Wayletter's fonts

- **Files:** `content/themes/wayletter/assets/fonts/`: Instrument Serif and
  Mulish.
- **Licence:** SIL Open Font License 1.1, with the texts beside the files.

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

## Ghost MIT licence

The licence of Ghost, kept as its terms require:

```
MIT License

Copyright (c) 2013-2026 Ghost Foundation

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

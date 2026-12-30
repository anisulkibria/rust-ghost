# Vuuut Explore

[Explore](https://explore.vuuut.com) is the public directory of sites built on
Vuuut. Readers browse it by topic and language, and go from there to the site.
It is an app of its own, **`vuuut-explore`**, a sibling repo like `vuuut-pro`.

This file is the contract between the CMS and that app.

## How a site gets there

| The site | How Explore learns of it | Listed |
|---|---|---|
| Hosted on Vuuut Pro (customers' sites, the owner's own, theme demos) | Explore reads the platform's list, `GET /api/platform/explore`, every ten minutes | Unless its owner switches it off |
| On a server of its own | The daily update below | Once its owner switches it on |
| Any | Somebody types its address at `/add/` | Unless its owner switched it off |

Never listed: private sites, sites with a password before them, staging copies
and sites on local addresses.

## In the CMS

- **Settings → Sharing → Vuuut Explore** (`admin-ui/src/settings/growth.rs`,
  `explore_page`) has the switches.
- **`explore_listing`** (`site_settings`, migration 1054) holds the choice:
  `on`, `off`, or empty while nobody has chosen. `vuuut_api::explore::listed`
  says what follows from it.
- **`explore_ping_growth`** (Ghost's key): also send growth numbers. Off by
  default. Ghost's other key, `explore_ping`, is on in every database that
  was ever made, so it says nothing about what the owner wants and is not read.
- **`crates/vuuut-api/src/explore.rs`** sends the update: `spawn` once a day,
  and the switch itself right away.
- **`GET /members/api/site/`** has two fields for Explore: `explore` (`true`,
  `false`, or `null` without a choice) and `theme` (only from a listed site).

## The daily update

```
POST https://explore.vuuut.com/api/update
Content-Type: application/json
User-Agent: Vuuut/<version> (explore; +https://vuuut.com)
```

```json
{
  "vuuut": "7.0.0",
  "ghost": "6.75.0",
  "site_uuid": "a1b2c3d4-…",
  "url": "https://example.com/",
  "theme": "wayletter",
  "facebook": "examplepage",
  "twitter": "@example",
  "posts_total": 128,
  "posts_first": "2025-01-04 09:00:00",
  "posts_last": "2026-12-18 16:30:00",

  "members_total": 5400,
  "mrr": [{ "currency": "usd", "mrr": 182000 }]
}
```

`members_total` is sent only with `explore_ping_growth` on, and `mrr` only when
there is also a live Stripe connection: monthly recurring revenue per currency,
in the smallest unit, yearly plans divided by 12.

**Never sent:** by a hosted site, a staging copy, a private site, or one whose
address is `localhost` or a private, loopback or link-local IP.

**Response:** any 2xx means accepted. The CMS logs anything else and tries
again the next day. The body is ignored.

## What Explore does with it

The request has no credentials, so nothing in it is shown. It only says that
there is a site. Explore then looks at the site itself:

1. `<url>/members/api/site/` for its name, description, icon, cover, accent
   color, `site_uuid` and the owner's choice, the home page for the rest, and
   `/rss/` for the latest posts. A site that is not made with Vuuut is refused.
2. Every site is looked at about once a day. One that does not answer for three
   days leaves the pages, and after 30 days it is forgotten. The same happens
   to a site whose daily updates stop for 30 days.
3. A second address with the same `site_uuid` is taken for the site only when
   the first one leads there or no longer answers.
4. Growth decides about the order of the lists. The numbers are never shown.

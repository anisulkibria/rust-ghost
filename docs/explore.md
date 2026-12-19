# Vuuut Explore

Explore is a public directory of sites built on Vuuut, at vuuut.com. Readers
browse it by topic and subscribe to a site in one click, and a site can choose
to be listed. It will be its own app, **`vuuut-explore`**, a sibling repo like
`vuuut-pro`, built after launch.

This file is the contract between the CMS and that app. The CMS side is
written to it now, so `vuuut-explore` can be built and deployed later without
changing the CMS.

## What the CMS has today

- **Settings → Sharing → Vuuut Explore** (`admin-ui/src/settings/growth.rs`,
  `explore_page`) is a "Coming soon" page describing what Explore will do.
  Nothing on it can be switched on yet.
- **`crates/vuuut-api/src/explore.rs`** holds the sender:
  - `spawn` would start the daily sync. It does nothing until Explore opens.
  - `ping` builds the payload below and posts it to `EXPLORE_URL`.
- **Settings keys** (Ghost's, kept): `explore_ping` (list the site) and
  `explore_ping_growth` (also share growth numbers). Both are off by default.

## The request

Once a day, a site that has opted in sends:

```
POST https://vuuut.com/explore/api/update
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

| Field | Meaning |
|---|---|
| `vuuut` | The site's Vuuut version |
| `ghost` | The Ghost release it is compatible with |
| `site_uuid` | The site's permanent id (setting `site_uuid`). Use it as the key: the URL can change |
| `url` | The public address |
| `theme` | Active theme's folder name |
| `facebook`, `twitter` | The site's social handles, or empty |
| `posts_total`, `posts_first`, `posts_last` | Published posts: count, first and latest publish time (UTC) |
| `members_total` | Only with `explore_ping_growth` on |
| `mrr` | Only with `explore_ping_growth` on and a live Stripe connection: monthly recurring revenue per currency, in the smallest unit (cents); yearly plans divided by 12 |

**Never sent:** sites marked private, and sites whose address is `localhost`
or a private, loopback or link-local IP. The CMS checks both before sending.

**Response:** any 2xx means accepted. The CMS logs anything else and tries
again the next day. The body is ignored.

## What `vuuut-explore` needs to do

1. **Receive** `POST /explore/api/update`, validate the JSON, and upsert the
   site by `site_uuid`.
2. **Verify the site before listing it.** The request has no credentials,
   so anyone could post any URL. Before a site appears, fetch
   `<url>/members/api/site/` and check that it answers as a Vuuut site; a
   site that stops answering drops out. (A signed request can be added to
   the contract later if needed, as `X-Vuuut-Signature`, the way webhooks
   are signed.)
3. **Enrich** from the site's public pages: title, description, icon, cover
   and accent colour from `/members/api/site/`, and topics from its tags.
4. **Publish the directory** on vuuut.com: browse by topic, search, and a
   "subscribe" button that opens the site's own Portal signup.
5. **Rank** by activity (`posts_last`, `posts_total`) and, for sites that
   opted in, growth (`members_total`, `mrr`). Show ranks only, never the
   raw numbers.
6. **Remove** a site on request, and when its updates stop for 30 days.

## What changes in the CMS when Explore opens

- `explore::spawn` starts the daily `ping` (with a random delay so sites
  don't all send at once).
- The Explore settings page gets the two switches (`explore_ping`,
  `explore_ping_growth`) in place of "Coming soon".
- If vuuut.com moves the endpoint, change `EXPLORE_URL` in `explore.rs`.

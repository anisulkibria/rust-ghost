# Privacy: what a Vuuut site sends elsewhere

This page is for site owners writing their own privacy notice. It lists
every way a Vuuut site, or its visitors' browsers, contacts another
service, and which of those happen without you turning anything on.

**Vuuut has no telemetry.** It doesn't report usage, errors, or anything
else to vuuut.com or to anyone else, and it doesn't check for updates.

## Your visitors' browsers

**By default, a page on a Vuuut site loads nothing from another site.** The
scripts for sign-up, search, comments and announcements, and the fonts of
the free Wayletter theme, are served by your site itself.

Third parties appear only when you add them:

| You add | The visitor's browser contacts |
|---|---|
| An embedded video, post or player (YouTube, Vimeo, Spotify, X, …) | That service, when the page is shown |
| A map (Maps tool) | The tile server of the map style you pick (OpenStreetMap or Esri) |
| A Google font in the page builder | Google Fonts |
| Paid memberships or the shop with Stripe | Stripe (`js.stripe.com`) on the checkout page |
| Tracking or analytics code (Settings → Code injection, Ads, Cookies) | Whatever that code loads; the Cookies tool can hold it back until the visitor agrees |
| A different theme | Whatever that theme loads; check it before using it |

## The server

### On without you doing anything

| What | When | What is sent |
|---|---|---|
| **IndexNow** (`api.indexnow.org`) | A post is published on a site with a public domain name | The post's public address and your site's IndexNow key, so search engines pick it up sooner. Turn it off by clearing the key in Settings → SEO. |
| **Let's Encrypt** | The site is set up to get its own HTTPS certificate | Your domain name, to issue and renew the certificate |

### When a staff member uses a feature

| Feature | Contacts |
|---|---|
| Settings → Themes → Free Ghost themes | GitHub (the theme list and downloads) and ghost.org (thumbnails, fetched once by the server and cached) |
| Unsplash picker in the editor | Unsplash (searches, and the download notice Unsplash requires) |
| Pasting a link to embed or preview | The site the link points to |
| Looking up an address on a map (Maps tool) | OpenStreetMap's Nominatim service, from the staff member's browser |
| Connect with Stripe | Stripe, and Vuuut's Stripe connection service, which turns Stripe's answer into keys and stores nothing |

### Only when you turn it on

- **Email delivery:** Mailgun or your SMTP server (member and staff
  addresses, and the emails themselves).
- **Payments:** Stripe, Gumroad or Polar (customer and order details as
  those services need them).
- **Social sharing:** the networks you connect (X, Bluesky, Mastodon,
  Threads, Facebook, LinkedIn, Telegram, Discord, Slack): the post you share.
- **Webmentions and the social web (ActivityPub):** the sites your posts
  link to, and the servers of people who follow your site.
- **Vuuut Explore:** your site's public details, once a day, to the directory
  at explore.vuuut.com. Off until you switch it on in Settings → Sharing →
  Vuuut Explore. (Sites hosted on Vuuut Pro are listed there by the platform
  and can be taken off on the same page.)
- **Webhooks and integrations:** the addresses you enter.
- **Hosted analytics** (Vuuut Click, Tinybird) and **Cloudflare** cache
  purging, if configured.

## Data that stays on your server

Members, staff, orders, form entries, analytics and everything else are
stored in your own database (SQLite file or your MySQL server) and your
`content/` folder. Vuuut's own page-view analytics count visits on your
server; they don't use a third party.

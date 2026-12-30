# Vuuut inside another website

Your website at `example.com` stays where it is, on whatever it runs
(WordPress, PHP, Shopify, a site builder, your own code), on its own server.
Vuuut runs on another server and answers in the folders you choose:

| Address | Served by |
|---|---|
| `example.com/` and every other page | your website, as before |
| `example.com/blog/` | Vuuut: the blog |
| `example.com/store/` | Vuuut: the Store app |
| `example.com/events/` | Vuuut: the Events app |
| `example.com/forums/` | Vuuut: the Forums app |
| `example.com/vuuut/` | Vuuut: one dashboard for all of them |

It is one Vuuut, with one database, one set of members and one sign-in.

This guide uses a **Cloudflare Worker**, for a domain whose DNS is at
Cloudflare. For nginx, Apache and Caddy see
[Without Cloudflare](#without-cloudflare).

- [How it works](#how-it-works)
- [What you need](#what-you-need)
- [On Vuuut Pro](#on-vuuut-pro)
- [On your own server](#on-your-own-server)
  - [1. Give Vuuut an address of its own](#1-give-vuuut-an-address-of-its-own)
  - [2. Install Vuuut](#2-install-vuuut)
  - [3. Put the blog and the apps in their folders](#3-put-the-blog-and-the-apps-in-their-folders)
  - [4. Create the Worker](#4-create-the-worker)
  - [5. Add the routes](#5-add-the-routes)
  - [6. Check it](#6-check-it)
- [The same with wrangler](#the-same-with-wrangler)
- [Everything in one folder](#everything-in-one-folder)
- [Search engines](#search-engines)
- [Changing it later](#changing-it-later)
- [Turning it off](#turning-it-off)
- [Troubleshooting](#troubleshooting)
- [Without Cloudflare](#without-cloudflare)

## How it works

DNS can send a whole hostname to a server. It cannot send one folder of it, so
adding a DNS record is not enough. Something in front of `example.com` has to
look at each address and decide. At Cloudflare that is a Worker:

```
                      ┌─ /blog/…  /store/…  /vuuut/… ──► Vuuut
visitor ─► Cloudflare ┤
                      └─ everything else ──────────────► your website
```

The visitor sees only `example.com`. Your website needs no change, and the
Worker never runs for the rest of its pages.

## What you need

- The domain at Cloudflare. The free plan is enough.
- The DNS record of the website set to **Proxied** (the orange cloud). A
  Worker does not run on a record that is **DNS only**.
- A server for Vuuut, or a site on Vuuut Pro.

Decide first which address your website uses, `example.com` or
`www.example.com`, and use the same one everywhere below. If one redirects to
the other, take the one visitors end up at.

## On Vuuut Pro

The panel does all of this for you, including the Worker.

1. Open the site, then **Domains**, then **Another website**. If you had
   already added `example.com` as a domain of the site, its row has a link to
   the same page.
2. Type the address of your website and choose the folders: the blog, and each
   app that is switched on. Save.
3. Under Cloudflare, follow **Make a token at Cloudflare**. The page opens
   with the permissions chosen: edit Workers scripts and Workers routes, read
   the zone and its DNS. Create the token, copy it, paste it into the panel
   and choose **Set up**.
4. The panel adds the Worker and its routes, then asks for every folder
   through your website. When all of them arrive, the site moves to
   `example.com/blog/` and the page says so.

Nothing changes for visitors before that last step. If a folder does not
arrive, the page names it and says why, and **Check** tries again.

The menus of the site follow: links to tags, authors and the feed get the new
folder. Links typed inside older posts do not.

Change the folders on the same page later, and the Worker is updated with
them. **Turn off** gives the site its own address back and removes the Worker
and its routes. If you would rather not give a token, the page also shows the
finished script to paste into Cloudflare yourself.

The rest of this guide is for a server of your own.

## On your own server

The example uses `example.com` for the website and `203.0.113.10` for the
server Vuuut runs on.

### 1. Give Vuuut an address of its own

The Worker has to reach Vuuut somewhere. In Cloudflare, open the domain, then
**DNS → Records**, and add:

| Type | Name | Content | Proxy status |
|---|---|---|---|
| A | `vuuut` | `203.0.113.10` | DNS only (grey cloud) |

That is `vuuut.example.com`. Visitors never see it. Leave the record of
`example.com` as it is, but make sure it says **Proxied**.

### 2. Install Vuuut

Follow [Production server](install.md#production-server-with-a-domain-and-https).
The difference is in `config.production.json`: `url` is the address visitors
use, and the certificate is for the address the Worker uses.

```json
{
  "url": "https://example.com",
  "server": { "trustedProxies": ["cloudflare"] },
  "ssl": {
    "domains": ["vuuut.example.com"],
    "email": "you@example.com"
  }
}
```

- `url` has **no folder** in it. Each part of Vuuut gets its own folder in the
  next step. (For all of Vuuut inside a single folder, see
  [Everything in one folder](#everything-in-one-folder).)
- `trustedProxies` lets Vuuut take the visitor's address from the Worker, so
  that rate limits count visitors and not Cloudflare.

If nginx or Caddy holds the certificates on that server, set `"ssl": false` and
send `vuuut.example.com` to Vuuut's port there.

Restart Vuuut. Until the Worker runs, open the dashboard at
`https://vuuut.example.com/vuuut/`.

### 3. Put the blog and the apps in their folders

**The blog** starts at `/`, which belongs to your website. Open
**Tools → Routes & Redirects** and save this as the routes:

```yaml
routes:

collections:
  /blog/:
    permalink: /blog/{slug}/
    template: index

taxonomies:
  tag: /blog/tag/{slug}/
  author: /blog/author/{slug}/
```

**The apps** each have their address in their own settings. Switch on the ones
you want under **Apps**, then set:

| App | Starts at | For example |
|---|---|---|
| Store | `/shop/` | `/store/` |
| Events | `/events/` | `/events/` |
| Forums | `/forums/` | `/forums/` |
| Booking | `/book/` | `/book/` |
| Courses | `/courses/` | `/courses/` |
| Jobs | `/jobs/` | `/careers/` |
| Directory | `/directory/` | `/directory/` |

In the settings of the Store, the Portfolio, Real Estate and the Institute,
switch off **General pages at the top of the site**. Their About, Contact or
policy pages are then in the app's folder, such as `/work/contact/`. At the top,
`/contact/` is your website's.

The Store and the Directory have a second address, for a single product or
listing. Keep it inside the first, such as `/store/products/`, or add it to the
lists below too. Affiliates also uses `/go/`.

**Pages** you make in Vuuut, such as `/contact/`, are only reached when their
address is in the list too. Usually those stay with your website.

**Menus and links** keep the addresses they were typed with. In
**Navigations & Menus**, change links such as `/tag/news/` and `/rss/` to
`/blog/tag/news/` and `/blog/rss/`. A link to `/` now leads to the front page
of your website, which is usually what you want. Links inside older posts to
other posts need `/blog` in front, too.

Choose folders your website does not use. A folder in the list goes to Vuuut,
including pages your website had there.

### 4. Create the Worker

In Cloudflare, open **Workers & Pages**, choose **Create**, then create a
Worker from the starter ("Hello World") and name it, for example,
`vuuut-folders`. Deploy it, choose **Edit code**, and replace everything with:

```js
// Passes some folders of this website on to a Vuuut site on another server.
// Everything else goes to the website as before.

// Where the Vuuut site is.
const VUUUT = "https://vuuut.example.com";

// Folders that belong to Vuuut.
const FOLDERS = ["blog", "store", "events", "forums", "vuuut"];

// Folders Vuuut needs for its pictures, styles and sign-in. When it has
// nothing at an address in one of these, this website is asked instead.
const SHARED = [
  "content", "assets", "public", "members", "private", "p", "r",
  "webmentions", ".ghost", "ads/api", "calendars", "cookies/api",
  "crm/unsubscribe", "doc-spaces", "forms/api", "maps/assets",
  "megamenu/assets", "notice-boards", "polls/api", "polls/assets",
  "popups/api", "reviews/api", "reviews/assets", "search/api",
  "sliders/assets", "social/share", "support/api", "tables",
];

const inside = (path, folders) =>
  folders.some((folder) => path === `/${folder}` || path.startsWith(`/${folder}/`));

export default {
  async fetch(request) {
    const url = new URL(request.url);
    const own = inside(url.pathname, FOLDERS);
    // Vuuut's lists of pages for search engines: /sitemap-posts.xml and others.
    const shared = inside(url.pathname, SHARED) || /^\/sitemap-[a-z-]+\.xml$/.test(url.pathname);
    if (!own && !shared) return fetch(request);

    const headers = new Headers(request.headers);
    const visitor = request.headers.get("CF-Connecting-IP") || "";
    headers.set("X-Forwarded-For", visitor);
    headers.set("X-Forwarded-Host", url.host);
    headers.set("X-Forwarded-Proto", url.protocol.replace(":", ""));

    const ask = () =>
      fetch(VUUUT + url.pathname + url.search, {
        method: request.method,
        headers,
        body: request.body,
        redirect: "manual",
      });
    const reads = request.method === "GET" || request.method === "HEAD";
    if (own || !reads) return ask();

    // A shared folder: this website's own files keep working in it, even
    // while Vuuut cannot be reached.
    const answer = await ask().catch(() => null);
    return !answer || answer.status === 404 || answer.status >= 502 ? fetch(request) : answer;
  },
};
```

Put your own address in `VUUUT`, and your own folders in `FOLDERS`. Keep
`vuuut` in that list: it is the dashboard. If you gave the dashboard another
address, add that too and leave `vuuut` where it is, because the APIs use it.
Choose **Deploy**.

What the script does:

- An address in `FOLDERS` always goes to Vuuut.
- An address in `SHARED` goes to Vuuut first. If Vuuut has nothing there, your
  website answers. So a website with an `/assets/` folder of its own keeps it.
- Anything else goes to your website, untouched.

### 5. Add the routes

A route tells Cloudflare which addresses run the Worker. Open the domain, then
**Workers Routes → Add route**, choose the Worker, and add one route for every
folder in both lists.

Cloudflare has no way to write "this folder and everything in it", so each
route is the folder with a `*` directly after it, with no slash. That also
matches `/blogging`, which is fine: the Worker looks again and leaves that to
your website.

```
example.com/blog*
example.com/store*
example.com/events*
example.com/forums*
example.com/vuuut*
example.com/content*
example.com/assets*
example.com/public*
example.com/members*
example.com/private*
example.com/p*
example.com/r*
example.com/webmentions*
example.com/.ghost*
example.com/ads/api*
example.com/calendars*
example.com/cookies/api*
example.com/crm/unsubscribe*
example.com/doc-spaces*
example.com/forms/api*
example.com/maps/assets*
example.com/megamenu/assets*
example.com/notice-boards*
example.com/polls/api*
example.com/polls/assets*
example.com/popups/api*
example.com/reviews/api*
example.com/reviews/assets*
example.com/search/api*
example.com/sliders/assets*
example.com/social/share*
example.com/support/api*
example.com/tables*
example.com/sitemap-*
```

Leave out the folders of apps you do not use. If your website is at
`www.example.com`, write that instead.

**The short way** is a single route, `example.com/*`. The Worker then runs for
every request to your website, including its pictures, and passes them on. It
works the same, but it counts every one of them: the free plan has 100,000
Worker requests a day. For a small website that is fine. For a busy one add the
routes one by one, or with [wrangler](#the-same-with-wrangler).

If the daily limit is reached, Cloudflare can either show an error or skip the
Worker. In the route's settings choose **Fail open** to skip it, so that your
website is never affected.

### 6. Check it

Open these in a private window:

| Address | You should see |
|---|---|
| `https://example.com/` | your website, unchanged |
| `https://example.com/blog/` | the blog, with its styles and pictures |
| `https://example.com/blog/rss/` | the blog's feed |
| `https://example.com/store/` | the store. Put something in the cart, too |
| `https://example.com/vuuut/` | the dashboard's sign-in |

Then sign in at `https://example.com/vuuut/`, publish a post and open it. From
now on use this address for the dashboard.

If you take payments, open the payment settings once more and check that the
webhook address starts with `https://example.com/`. It is made from `url`, so
it is right unless it was copied before you changed that.

## The same with wrangler

[Wrangler](https://developers.cloudflare.com/workers/wrangler/) is
Cloudflare's command line tool, and saves adding the routes by hand. Make a
folder with two files: `worker.js`, with the script from step 4, and
`wrangler.toml`:

```toml
name = "vuuut-folders"
main = "worker.js"
compatibility_date = "2026-12-01"
workers_dev = false

routes = [
  { pattern = "example.com/blog*", zone_name = "example.com" },
  { pattern = "example.com/store*", zone_name = "example.com" },
  { pattern = "example.com/events*", zone_name = "example.com" },
  { pattern = "example.com/forums*", zone_name = "example.com" },
  { pattern = "example.com/vuuut*", zone_name = "example.com" },
  { pattern = "example.com/content*", zone_name = "example.com" },
  { pattern = "example.com/assets*", zone_name = "example.com" },
  { pattern = "example.com/public*", zone_name = "example.com" },
  { pattern = "example.com/members*", zone_name = "example.com" },
  { pattern = "example.com/private*", zone_name = "example.com" },
  { pattern = "example.com/p*", zone_name = "example.com" },
  { pattern = "example.com/r*", zone_name = "example.com" },
  { pattern = "example.com/webmentions*", zone_name = "example.com" },
  { pattern = "example.com/.ghost*", zone_name = "example.com" },
  { pattern = "example.com/ads/api*", zone_name = "example.com" },
  { pattern = "example.com/calendars*", zone_name = "example.com" },
  { pattern = "example.com/cookies/api*", zone_name = "example.com" },
  { pattern = "example.com/crm/unsubscribe*", zone_name = "example.com" },
  { pattern = "example.com/doc-spaces*", zone_name = "example.com" },
  { pattern = "example.com/forms/api*", zone_name = "example.com" },
  { pattern = "example.com/maps/assets*", zone_name = "example.com" },
  { pattern = "example.com/megamenu/assets*", zone_name = "example.com" },
  { pattern = "example.com/notice-boards*", zone_name = "example.com" },
  { pattern = "example.com/polls/api*", zone_name = "example.com" },
  { pattern = "example.com/polls/assets*", zone_name = "example.com" },
  { pattern = "example.com/popups/api*", zone_name = "example.com" },
  { pattern = "example.com/reviews/api*", zone_name = "example.com" },
  { pattern = "example.com/reviews/assets*", zone_name = "example.com" },
  { pattern = "example.com/search/api*", zone_name = "example.com" },
  { pattern = "example.com/sliders/assets*", zone_name = "example.com" },
  { pattern = "example.com/social/share*", zone_name = "example.com" },
  { pattern = "example.com/support/api*", zone_name = "example.com" },
  { pattern = "example.com/tables*", zone_name = "example.com" },
  { pattern = "example.com/sitemap-*", zone_name = "example.com" },
]
```

Then, in that folder:

```bash
npx wrangler login
npx wrangler deploy
```

Run `npx wrangler deploy` again after each change.

## Everything in one folder

If all of Vuuut may live under one folder, the setup is much shorter. The store
is then at `example.com/blog/store/` and the dashboard at
`example.com/blog/vuuut/`.

1. Set `"url": "https://example.com/blog"` in `config.production.json`, and
   leave the rest of step 2 as it is.
2. Skip step 3. The blog keeps its usual routes; the folder is added for you.
3. In the Worker, use:

   ```js
   const FOLDERS = ["blog"];
   const SHARED = [];
   ```

4. Add one route: `example.com/blog*`.

You cannot use a name Vuuut needs itself, such as `content`, `assets`,
`members` or `vuuut`, for the folder. Vuuut refuses to start with one of those
and says so.

## Search engines

- Every page names its address at `example.com` as the original, so the copy at
  `vuuut.example.com` does not compete with it.
- `example.com/sitemap.xml` and `example.com/robots.txt` stay your website's.
  Vuuut's lists are at `example.com/sitemap-posts.xml`,
  `example.com/sitemap-pages.xml` and so on. Open
  `https://vuuut.example.com/sitemap.xml` to see which there are, then add them
  in Google Search Console, or to your website's `robots.txt`:

  ```
  Sitemap: https://example.com/sitemap-posts.xml
  ```

- With everything in one folder there is a single list, at
  `example.com/blog/sitemap.xml`.

## Changing it later

- **Another app:** switch it on, set its address, then add its folder to
  `FOLDERS` and a route for it.
- **Another folder for the blog:** change the routes from step 3, `FOLDERS`,
  and the route at Cloudflare. Add a redirect from the old folder in
  **Tools → Routes & Redirects**, and keep the old folder in the Worker so that
  the redirect is reached.
- **A new server for Vuuut:** change the `vuuut` DNS record. The Worker does
  not change.
- **A new version of Vuuut:** compare `SHARED` with this page. A new app or
  widget can need a folder more.

## Turning it off

Delete the routes first, then the Worker, then set `url` back to an address
that belongs to Vuuut and restart it. Your website never changed, so there is
nothing to undo there.

## Troubleshooting

**`example.com/blog/` shows my website's "page not found".**
The Worker did not run. Check that the DNS record of `example.com` is Proxied,
that the route has the same hostname as the address bar (with or without
`www`), and that it ends in `*`.

**Error 522, 523 or 525.**
Cloudflare cannot reach Vuuut. Open `https://vuuut.example.com/blog/`
directly. If that fails too, the server, its firewall or its certificate is
the problem and not the Worker.

**The page has no styles or pictures.**
A shared folder has no route. Open the browser's developer tools, look at the
addresses that failed under **Network**, and add the first part of each. The
usual ones are `/assets`, `/content` and `/public`.

**The page keeps redirecting.**
Vuuut's `url` and the address in the browser differ: `www` or not, `http` or
`https`. Set `url` to exactly what visitors use. If your website redirects one
of the two to the other, make the routes for the one it ends at.

**The dashboard does not open, or signing in returns to the sign-in page.**
The `/vuuut*` route is missing, or another rule at Cloudflare caches
`/vuuut/`. Exclude `/vuuut`, `/members` and the store's folder from any "cache
everything" rule.

**Signing in as a member, commenting or paying does nothing.**
`/members*` has no route, or a firewall rule blocks its POST requests. Look
under **Security → Events**.

**My website's own page in one of the folders disappeared.**
A name in `FOLDERS` always goes to Vuuut. Choose another folder for the app.

**Many visitors are told they tried too often.**
`trustedProxies` is missing (step 2), so Vuuut takes all of them for one.

**The Fediverse address `@you@example.com` is not found.**
Looking one up asks for `example.com/.well-known/webfinger`, which stays your
website's. If your website does not use it, add `.well-known/webfinger` and
`.well-known/nodeinfo` to `SHARED`, with a route for each.

## Without Cloudflare

Any server that can pass a folder on will do. Use the same folders, and add
these lines to the server of `example.com`. Only the first few folders are
written out here; put in all of yours, including the shared ones from the
Worker above.

**nginx**, inside the `server` block:

```nginx
location ~ "^/(blog|store|events|forums|vuuut|content|assets|public|members)(/|$)" {
    proxy_pass https://vuuut.example.com;
    proxy_http_version 1.1;
    proxy_ssl_server_name on;
    proxy_set_header Host vuuut.example.com;
    proxy_set_header X-Forwarded-Host $host;
    proxy_set_header X-Forwarded-Proto $scheme;
    proxy_set_header X-Forwarded-For $remote_addr;
    client_max_body_size 100m;
}
```

**Apache**, inside the `VirtualHost`, with the modules `rewrite`, `proxy`,
`proxy_http`, `ssl` and `headers`:

```apache
SSLProxyEngine On
RewriteEngine On
RewriteRule "^/(blog|store|events|forums|vuuut|content|assets|public|members)(/|$)" "https://vuuut.example.com%{REQUEST_URI}" [P,L]
```

**Caddy**, inside the site's block:

```caddy
@vuuut path_regexp ^/(blog|store|events|forums|vuuut|content|assets|public|members)(/|$)
handle @vuuut {
    reverse_proxy https://vuuut.example.com {
        header_up Host vuuut.example.com
    }
}
```

These send a shared folder to Vuuut only. If your website has files of its own
in `/assets` or another shared folder, name the parts Vuuut needs instead of
the whole folder.

Put the address of that server in `trustedProxies` instead of `cloudflare`.

If the website is on a hosted service that has neither (most site builders),
and the domain is not at Cloudflare, folders are not possible. Move the
domain's DNS to Cloudflare, which is free and changes nothing on the website,
or give Vuuut subdomains such as `blog.example.com`.

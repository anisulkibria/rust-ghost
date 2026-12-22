# Integrations and headless frontends

Ghost's [integration directory](https://ghost.org/integrations/) contains several
kinds of connections. API clients use a custom integration's keys, automation
and build services subscribe to webhooks, and many analytics, forms, community,
and ecommerce tools use code injection or HTML/embed cards. They are configured
individually; creating an API key does not install a third-party service.

## Connect a frontend

Open **Settings → Integrations**, add a custom integration, and copy its Content
API key and API URL. Content keys are publishable. Admin keys stay on your server.
Both keys are created together, including when an integration is created through
the Admin API.

This example uses `fetch` and works in a server-side Next.js, Nuxt, Astro, or other
JavaScript build. `VUUUT_URL` is the site origin, including any installation
subdirectory, without `/vuuut/api`.

```js
const origin = process.env.VUUUT_URL.replace(/\/$/, '');
const key = process.env.VUUUT_CONTENT_API_KEY;
let page = 1;
const posts = [];
do {
    const query = new URLSearchParams({
        key, limit: '100', page: String(page), include: 'tags,authors',
        formats: 'html,plaintext'
    });
    const response = await fetch(`${origin}/vuuut/api/content/posts/?${query}`, {
        headers: {'Accept-Version': 'v6.0'}
    });
    if (!response.ok) throw new Error(`Ghost API returned ${response.status}`);
    const result = await response.json();
    posts.push(...result.posts);
    page = result.meta.pagination.next;
} while (page);
```

Read one post with `/vuuut/api/content/posts/slug/{slug}/?key=...`.
`fields=title,slug,url` selects the returned fields on reads and lists.
`formats=plaintext` requests text instead of HTML. `include=authors,tags` includes
relations and their primary values. Returned post, author, tag, and image URLs
are absolute; embedded image URLs in post HTML also point to the Ghost origin.

A Content key exposes published content only. It does not unlock paid or
members-only bodies. A post with a `<!--members-only-->` marker exposes its
public preview; otherwise its restricted body is empty. Internal tags and
Lexical source are excluded. Use Ghost's own frontend for its membership flows;
headless frontends need their own implementation of frontend functionality.
See the [Ghost headless guide](https://docs.ghost.org/jamstack/).

## Publish from an integration

Use the Admin API with `Authorization: Ghost <JWT>`. Split the Admin key at `:`,
put the id in the JWT `kid` header, and sign with HS256 using the secret decoded
from hex. Set `iat` to now, `exp` to at most five minutes later, and `aud` to
`/admin/`. The official `@tryghost/admin-api` client handles this for you.

```json
{"posts":[{"title":"Hello","html":"<p>Published through the API</p>","status":"published"}]}
```

POST this to `/vuuut/api/admin/posts/?source=html`. PUT edits to
`/vuuut/api/admin/posts/{id}/`. Use `formats=lexical` to read saved Lexical source,
or `formats=html,plaintext` to read rendered formats. Explicit null metadata
values clear those fields; omitted fields retain their current values.
Scheduled posts require a future ISO8601 `published_at` date.

Staff API requests enforce role and authorship restrictions: contributors can
save their own drafts, authors can publish their own posts, editors can manage
other authors' posts, and site-wide settings require an administrator. Lower
staff roles receive only public settings. Staff password changes require the
current password; integration keys cannot change staff profiles or passwords.

Use `"visibility":"tiers"` with `"tiers":[{"id":"PAID_TIER_ID"}]` to limit
a post to selected paid tiers. Publishing requires at least one valid tier.
The same tier grants protect frontend content, comments, and newsletter sends.
Drafts may be saved before choosing a tier. Tier-restricted legacy imports
without mapped tiers are kept as drafts until their access is configured.
Markdown exports and the LLM index expose only public text or public previews,
even when the browser has a member session.

The standard paths work with or without a trailing slash. The server also
accepts legacy `/vuuut/api/v5/content/` and `/vuuut/api/v5/admin/` prefixes.
Content responses allow cross-origin reads, including `Accept-Version`
preflights. Responses include `Content-Version`.

## Trigger rebuilds and automations

Add a webhook in the custom integration screen, or POST to
`/vuuut/api/admin/webhooks/` with an integration token:

```json
{"webhooks":[{"event":"post.published","target_url":"https://frontend.example/hooks/ghost","secret":"your-webhook-secret"}]}
```

The integration is inferred from the token. An integration can edit and delete
its own webhooks. A staff administrator can manage integrations and their hooks.
API publishing sends publish events just as editor publishing does. Published
edits, unpublishing, deletion, scheduling, and tag attachment changes also notify
listeners. Public content changes send `site.changed` for whole-site rebuilds.

Signed deliveries include `X-Ghost-Signature: sha256=<digest>, t=<milliseconds>`.
Verify the HMAC-SHA256 of the raw request body followed by the timestamp using
your webhook secret. Reject old timestamps in your receiver. Delivery failures
are recorded in the integration screen and transient failures are retried.

## Built-in services

Configure Slack's incoming webhook, Unsplash, FirstPromoter, Pintura, and
Transistor in their individual settings screens. FirstPromoter's account id is
passed to Portal when enabled. Pintura requires your licensed JavaScript and
stylesheet URLs; those assets are loaded before the Veditor and passed to its image
cards. Transistor requires a private-feed URL template and member provisioning
in the external service.

External accounts, licences, deployed webhook receivers, and provider-specific
credentials are still required. The automated checks cover the local API and
webhook protocols; they do not certify every external service in the directory.

## Publication name

The separate publication **Name** is editable in **Settings → General** and
available in every theme as `{{@site.name}}` (also `name` in Content API settings).
It controls the admin sidebar and browser tab branding. A blank name falls back
to the current title; `{{@site.title}}` continues to use the title field.

## Editor snippets

Select text or a card in the editor, choose **Save as snippet**, and give it a
name. Type `/` and the snippet's name to insert a copy in another post or page.
Saving under an existing name asks before replacing it. The card menu's remove
action also asks before deleting a snippet; existing posts keep their copies.
Owners, administrators, and editors can manage snippets. Authors and
contributors can insert existing snippets.

The authenticated Admin API supports `GET`/`POST /snippets/` and
`GET`/`PUT`/`DELETE /snippets/{id}/`, using the `snippets` envelope. Request
`formats=lexical,mobiledoc` for both content representations.

## Membership signup and Stripe

The free tier must be active with public signup visibility. The membership plan
selector and the free tier editor now keep that choice synchronized. Fresh
installs offer the free tier by default.

For paid subscriptions, open **Settings → Membership → Stripe**, enter your
Stripe secret and publishable keys, and click **Save API keys**. Use matching
test keys for testing and live keys to accept payments. The hosted Ghost
connection flow is hidden pending our own Stripe Connect integration.

Existing paid tiers are synchronized after connection. Checkout also repairs
missing Stripe price references, and unchanged prices are reused. Reconnecting
the same account and mode preserves the configured webhook, including a local
Stripe CLI signing secret.

Portal reads the current site title from publication settings. As in Ghost,
Stripe supplies Checkout's business identity from the connected account; the
app does not hard-code a publication name or overwrite the Stripe account name.
Stripe can refuse Checkout until that account's business details are complete,
even with test keys. Such failures appear as an administrator-facing diagnostic
in Membership settings and a payment-unavailable message in Portal.

Free signup can be tested with MailHog: receive the confirmation email and
follow its link to create and sign in the free member. Stripe Checkout testing
is a separate flow; successful payment fulfillment also requires Stripe's
webhooks to reach the application.

## Verify locally

```sh
cargo test -p vuuut-api --test headless
cargo test -p vuuut-api -p vuuut-admin-ui -p vuuut-render --lib
node --test crates/vuuut-admin-ui/tests/veditor-saving.cjs
```

The webhook test opens an isolated localhost HTTP listener. All API tests use
in-memory databases and do not publish content on your running site.

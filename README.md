# Vuuut

A Rust port of the [Ghost](https://ghost.org) publishing platform, converted
from the Node.js source in `Ghost-main`. It runs real Ghost themes, exposes the Content and Admin REST APIs, and ships
a built-in server-rendered admin UI.

SQLite is the default database. MySQL and Docker are not required to build or
run this project. Any future MySQL backend must remain optional.

## Install

Three guides. Pick the one that matches what you are doing:

| | Guide | Result |
|---|---|---|
| **1** | [Local install](#guide-1--local-install) | Running on your own machine in a couple of minutes |
| **2** | [Production server](#guide-2--production-server-with-a-domain-and-https) | A real site on your domain, with HTTPS |
| **3** | [Subdomain or subdirectory](#guide-3--subdomain-or-subdirectory) | `blog.example.com` or `example.com/blog` |

Running more than one site on the same server? See
[Several sites on one server](#several-sites-on-one-server).

---

## Guide 1 — Local install

For trying it out, writing a theme, or development. No configuration needed.

### Step 1 — Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Rust needs a C linker to produce a binary, which you already have if you build
software on this machine. If not: `xcode-select --install` on macOS,
`sudo apt install build-essential` on Debian or Ubuntu.

Nothing else is required: no Node, no database server, no system OpenSSL.

### Step 2 — Download the code and run it

```bash
git clone https://github.com/anisulkibria/rust-ghost.git vuuut
cd vuuut
cargo run
```

The first build takes a few minutes. After that you should see:

```
INFO vuuut: database ready at .../content/data/ghost-dev.db
INFO vuuut: seeded initial data (roles, settings, fixture posts)
INFO vuuut: theme 'source' activated
INFO vuuut: Vuuut ready in 0.6s — http://localhost:1971 (admin at http://localhost:1971/vuuut/)
```

### Step 3 — Create your account

Open **http://localhost:1971/vuuut/** and fill in the setup form. That creates
the owner account and names the site.

The owner can change the admin path in **Settings → General → Admin address**.
The default `/vuuut/` address can temporarily redirect to the current one.

The site itself is at **http://localhost:1971**.

> **Port 1971 already taken?** `cargo run` with no config file insists on it
> and stops with `Address in use`, because the port is part of the url every
> link is built from. To put this install somewhere else, write a config that
> says so — `vuuut setup` finds a free port on its own:
>
> ```bash
> cargo run -- setup --env development --no-ssl --url http://localhost:1971
> cargo run
> ```
>
> It starts at the port in the url and walks upwards until one is free, then
> writes that port **and** the matching url, so links stay correct. Add
> `--port 4000` to choose a port instead of searching for one.

### Step 4 — Optional: fill it with demo content

```bash
cargo run -- seed-demo
```

Adds ten posts across seven tags, so archives, tag pages and theme layouts
have something to show.

**That's it.** The database, images and themes all live under `content/`.
Delete `content/data/ghost-dev.db` to start over.

To try the Content API, the seeded key is printed to the boot log and shown in
Admin → Integrations:

```bash
curl "http://localhost:1971/vuuut/api/content/posts/?key=<content key>"
```

The API also answers at `/ghost/api/…`, so Ghost SDKs, themes and the Portal
and Search scripts work unchanged. Every other `/ghost/…` address is a 404.

---

## Guide 2 — Production server with a domain and HTTPS

A real site: your domain, a trusted certificate, running as a service that
starts on boot.

HTTPS is handled by the server itself — certificates come from Let's Encrypt
and renew automatically. There is **no nginx to configure and no certbot to
schedule**. (If you would rather use a reverse proxy, you still can — see
[Behind a reverse proxy](#behind-a-reverse-proxy).)

**Before you start, you need:**

- A server with a public IP — any Linux distribution with systemd.
- A domain name whose DNS you can edit.
- Ports 80 and 443 reachable from the internet.
- Root or `sudo` on the server.

**Sizing.** The running site is small: 1 vCPU and 512 MB of RAM is plenty, and
the binary is 33 MB. *Compiling* it is the demanding part — around 470 crates,
so budget roughly 2 GB of RAM and 5 GB of free disk for the build. On a server
smaller than that, build somewhere else and copy the binary across (Step 4
covers both routes).

The examples use `example.com` and `/var/www/example.com`. Substitute your own.

### Step 1 — Point your domain at the server

At your DNS provider, add an `A` record for the domain pointing at the
server's IPv4 address (and an `AAAA` record if you have IPv6):

| Type | Name | Value |
|---|---|---|
| A | `example.com` | `203.0.113.10` |

**Do this first.** A certificate cannot be issued until the domain resolves to
the server, and DNS changes take anywhere from a minute to an hour to spread.

Check it from the server:

```bash
dig +short example.com
```

It should print your server's IP. If it prints nothing, wait and try again.

> **Using Cloudflare?** Set the record to **DNS only** (grey cloud), not
> Proxied (orange cloud). The orange-cloud proxy intercepts the certificate
> challenge and issuance will fail.

### Step 2 — Install the build tools

Git to fetch the code, and a C linker, which Rust needs to produce a binary. A
minimal server image has neither:

```bash
# Debian / Ubuntu
sudo apt update && sudo apt install -y git curl build-essential

# RHEL / Fedora / Alma
sudo dnf install -y git curl gcc
```

Then Rust itself:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustc --version
```

Nothing else is needed — no Node, no database server, no system OpenSSL.

### Step 3 — Download the CMS

```bash
git clone https://github.com/anisulkibria/rust-ghost.git ~/vuuut
cd ~/vuuut
```

That is the whole CMS: server, admin UI, two themes, and the migrations. There
is no separate package to fetch.

### Step 4 — Build and install the binary

```bash
cargo build --release
```

This compiles ~470 crates and takes a few minutes the first time. When it
finishes, put the binary on the system path:

```bash
sudo install -m 755 target/release/vuuut /usr/local/bin/vuuut
vuuut version
```

> **If the build runs out of memory** — the usual symptom on a 512 MB–1 GB
> server is the compiler being killed with `signal: 9` — either add swap
> temporarily:
>
> ```bash
> sudo fallocate -l 2G /swapfile && sudo chmod 600 /swapfile
> sudo mkswap /swapfile && sudo swapon /swapfile
> ```
>
> or skip Steps 2–4 on the server entirely: run `cargo build --release` on
> another machine with **the same OS and CPU architecture**, then copy just the
> binary over and carry on from Step 5:
>
> ```bash
> scp target/release/vuuut you@example.com:/tmp/vuuut
> ssh you@example.com 'sudo install -m 755 /tmp/vuuut /usr/local/bin/vuuut'
> ```
>
> You will still need the repository's `content/themes/` directory on the
> server for Step 5, so copy that across too. A binary built on macOS will not
> run on Linux.

### Step 5 — Create a service user and a site directory

Running as a dedicated account with no login shell keeps the site's files
separate from the rest of the machine:

```bash
sudo useradd --system --create-home --shell /usr/sbin/nologin ghost
sudo mkdir -p /var/www/example.com
sudo chown -R ghost:ghost /var/www/example.com
```

Copy the bundled themes into the site directory (the server needs at least
one, and `source` is the default):

```bash
sudo -u ghost mkdir -p /var/www/example.com/content/themes
sudo cp -r ~/vuuut/content/themes/source /var/www/example.com/content/themes/
sudo cp -r ~/vuuut/content/themes/casper /var/www/example.com/content/themes/
sudo chown -R ghost:ghost /var/www/example.com/content
```

This directory is everything that is yours — config, database, uploads,
themes. It is the only place the server writes, and the only thing you need to
back up.

### Step 6 — Write the config

```bash
cd /var/www/example.com
sudo -u ghost vuuut setup --url https://example.com --ssl --email you@example.com
```

That writes `config.production.json`:

```json
{
  "url": "https://example.com",
  "ssl": { "email": "you@example.com" },
  "server": { "host": "0.0.0.0" },
  "database": {
    "client": "sqlite3",
    "connection": { "filename": "content/data/ghost.db" }
  },
  "paths": { "contentPath": "content" },
  "mail": { "transport": "Direct" }
}
```

- `--ssl` turns on automatic certificates. The domain comes from `--url`, the
  port is 443, and port 80 redirects to HTTPS.
- `--email` is where Let's Encrypt sends expiry warnings if renewal ever
  breaks. Optional, but worth setting.
- `--port <n>` if you need a different one. With HTTPS you rarely do: 443 is
  the port `https://example.com` means, so it is not searched for or stepped
  past — if something else already holds it, that is a decision to make (stop
  it, or [put it in front](#behind-a-reverse-proxy)) rather than a number to
  avoid.
- Leave off the flags and `vuuut setup` asks you for each value instead.

> **Also want `www.example.com` to work?** Add a `CNAME` record for `www`
> pointing at `example.com`, then list both names so the certificate covers
> them — a certificate is only valid for the names it was issued for:
>
> ```json
> "ssl": {
>   "email": "you@example.com",
>   "domains": ["example.com", "www.example.com"]
> }
> ```
>
> Links the site writes always use the `url` you set, so visitors arriving on
> `www` see `example.com` links. That is deliberate: one canonical hostname.

### Step 7 — Check the server can serve it

```bash
sudo -u ghost GHOST_ENV=production vuuut doctor
```

```
  ok    config         loaded for env 'production'
  ok    url            https://example.com
  ok    content        /var/www/example.com/content is writable
  ok    database       /var/www/example.com/content/data/ghost.db (migrated)
  ok    themes         2 installed
  ok    port           0.0.0.0:443 is free
  ok    port           0.0.0.0:80 is free
  ok    dns            example.com → 203.0.113.10
  --    certificates   none cached yet — one will be requested on the first HTTPS request

All checks passed.
```

**Do not skip this.** It catches the two things that actually break installs —
DNS pointing somewhere else, and ports already taken — and it names the fix for
anything it finds. Re-run it after any config change.

### Step 8 — Open the firewall

```bash
# Debian / Ubuntu
sudo ufw allow 80,443/tcp

# RHEL / Fedora / Alma
sudo firewall-cmd --permanent --add-service={http,https} && sudo firewall-cmd --reload
```

If your server is on a cloud provider, check its own firewall or security
group as well.

### Step 9 — Install the service

```bash
cd /var/www/example.com
sudo GHOST_ENV=production vuuut systemd --user ghost --write
sudo systemctl enable --now ghost
systemctl status ghost
```

The generated unit runs as the `ghost` user, restarts on failure, starts on
boot, and grants `CAP_NET_BIND_SERVICE` so an unprivileged account can bind
ports 80 and 443 without running as root.

Run `vuuut systemd` without `--write` to read the unit before installing it.

> The unit is sandboxed: `ProtectSystem=strict` makes the filesystem read-only
> apart from the site directory, and `ProtectHome=yes` hides `/home`. If you
> keep your site under `/home` rather than `/var/www`, delete the
> `ProtectHome` line — otherwise the service starts but cannot read its own
> files.

### Step 10 — Create your account

Open **https://example.com/vuuut/** and fill in the setup form.

The first HTTPS request is also when the certificate is issued, so that first
page load takes a few seconds. Watch it happen:

```bash
journalctl -u ghost -f
```

Your site is now live at **https://example.com**.

### Step 11 — Set up email

Email carries staff invitations, password resets and member sign-in links, so
a site with members needs it. Configure it in the admin at **Settings →
Email** — not in the config file. See [Email](#email) for which transport to
pick.

---

## Guide 3 — Subdomain or subdirectory

### On a subdomain — `blog.example.com`

**Exactly the same as [Guide 2](#guide-2--production-server-with-a-domain-and-https).**
A subdomain is just a hostname, so there are no extra steps. Two things change:

1. **Step 1**, the DNS record is for the subdomain:

   | Type | Name | Value |
   |---|---|---|
   | A | `blog.example.com` | `203.0.113.10` |

2. **Step 6**, the url is the subdomain:

   ```bash
   sudo -u ghost vuuut setup --url https://blog.example.com --ssl --email you@example.com
   ```

Everything else — the service user, `doctor`, `systemd`, the firewall, the
certificate — is identical. The admin ends up at
`https://blog.example.com/vuuut/`.

### Under a subdirectory — `example.com/blog`

Also the same as Guide 2, with **one** change: put the path on the url.

```bash
sudo -u ghost vuuut setup --url https://example.com/blog --ssl --email you@example.com
```

That moves the whole install:

```
https://example.com/blog/          site
https://example.com/blog/vuuut/    admin
https://example.com/blog/rss/      feed
```

The DNS record is for `example.com`, as in Guide 2 — a path is not something
DNS knows about.

Three things are worth knowing:

- **Reserved paths.** `/vuuut`, `/ghost`, `/content`, `/assets`, `/members`, `/public`,
  `/rss` and the other segments the app serves itself cannot be used as the
  base path. Picking one is refused at startup with the reason.

- **Nothing is served at the domain root.** `https://example.com/` redirects to
  `https://example.com/blog/`. If something else already lives at the root,
  put a reverse proxy in front — see
  [Proxying a subdirectory](#proxying-a-subdirectory).

- **Moving the site later is a config change, not a migration.** Internal URLs
  are stored *without* the base path (`/content/images/x.png`, `/about/`) and
  it is applied when a page is rendered. The same database serves correctly
  from `example.com`, from `example.com/blog`, or back again — change `url`
  and restart.

Cookies are scoped to the base path rather than to `/`, so two installs can
share one domain under different paths without logging each other out.

---

## Several sites on one server

Each instance is a directory: its own config, database, uploads and themes.
Nothing is shared and nothing is global, so running more than one is a matter
of giving each one its own directory, port and service name.

```bash
# first site
sudo mkdir -p /var/www/first.com && sudo chown -R ghost:ghost /var/www/first.com
cd /var/www/first.com
sudo -u ghost vuuut setup --url https://first.com --no-ssl
sudo vuuut systemd --write --name first
sudo systemctl enable --now first

# second site — same commands, different directory and name
sudo mkdir -p /var/www/second.com && sudo chown -R ghost:ghost /var/www/second.com
cd /var/www/second.com
sudo -u ghost vuuut setup --url https://second.com --no-ssl
sudo vuuut systemd --write --name second
sudo systemctl enable --now second
```

Three things make this work:

- **Ports sort themselves out.** `vuuut setup` without `--port` starts at 1971
  and walks upwards until it finds a port nothing is listening on, then writes
  that port *and* the matching url. The second install lands on 1972, the third
  on 1973, and so on. Pass `--port` to choose instead.

- **`--name` gives each instance its own service.** Without it every install
  writes `ghost.service`, and the second would take over the first. `vuuut
  systemd --write` now refuses to overwrite a unit that belongs to another
  directory, and tells you the name flag — but it is simpler to pass it from
  the start. The name is also what `systemctl` uses: `systemctl status first`.

- **Sessions do not leak.** Admin cookies are scoped per host and per base
  path, so signing in to one site does not sign you in to another — including
  two installs on one domain under different paths (`/blog` and `/shop` get
  `Path=/blog/vuuut` and `Path=/shop/vuuut`).

### HTTPS for several sites

Only one process can hold port 443, so built-in certificates work for **one**
site per IP address. For several HTTPS sites on one server, terminate TLS once
in a proxy and give each instance `--no-ssl` on its own port. Caddy does the
certificates for every domain with no extra configuration:

```caddy
first.com  { reverse_proxy 127.0.0.1:1971 }
second.com { reverse_proxy 127.0.0.1:2369 }
```

The same pattern routes several sites on one domain by path — see
[Proxying a subdirectory](#proxying-a-subdirectory).

### Alongside an existing Ghost (or anything else)

A stock Ghost install usually holds 2368 — often several, on 2368, 2369, 2370
— with nginx owning 80 and 443. Nothing has to move: this server defaults to
1971 precisely so the two can run side by side on one machine.

```bash
cd /var/www/new-site
sudo -u ghost vuuut setup --url https://new-site.com --no-ssl
```

The port search steps over whatever is already listening, including the
loopback-only sockets Node's Ghost binds, and reports the port it settled on.
Then add a server block to the nginx you already have, pointing at that port,
exactly as in [Behind a reverse proxy](#behind-a-reverse-proxy).

`vuuut doctor` is worth running in each site's directory afterwards: it checks
that instance's own ports, database and certificate state.

---

## Commands

| Command | What it does |
|---|---|
| `vuuut` | Run the server |
| `vuuut setup` | Write a config file: domain, HTTPS, port |
| `vuuut doctor` | Check this machine can serve the configured site |
| `vuuut systemd` | Print a systemd unit, or install it with `--write`. `--name` per instance |
| `vuuut seed-demo` | Fill the site with demo content |
| `vuuut version` | Print the version |
| `vuuut --help` | All of the above, with every flag |

`vuuut doctor` exits non-zero when something must be fixed, so it works in a
provisioning script.

Which config file is read depends on `GHOST_ENV`: `config.production.json`
when it is `production`, `config.development.json` otherwise (the default).
`vuuut setup` writes the production one unless you pass `--env development`.

---

## Email

Configure this in the admin at **Settings → Email**, then send yourself a test
from that screen before relying on it.

| Transport | When to use it |
|---|---|
| **Direct** (default) | Delivers straight to the recipient's mail server. Needs no account, but mail from a new IP is usually spam-filtered — fine for testing, not for members. |
| **SMTP** | Any mail provider: Fastmail, Postmark, SES, your own server. Needs host, port, user, password, and STARTTLS or TLS. **Use this in production.** |
| **Amazon SES** | Transactional mail and newsletters using regional SES SMTP credentials, with STARTTLS on port 587. |
| **Mailgun** | Bulk newsletter sending, configured separately under Settings → Newsletters. |

A `mail.transport: "SMTP"` block in `config.<env>.json` supplies the default
transactional relay until a site configures its own SMTP or SES relay. Deployment
credentials stay out of the settings database, survive cache reloads, and remain
available when saving the email form with an unchanged host/user and blank password.
Hosted `managedMail` settings take precedence over these defaults.

For a standalone installation, select **Amazon SES** in **Settings → Email**,
enter the AWS region, SES SMTP username and password, optionally the SMTP endpoint from a Mail Manager credentials CSV, and a sender address verified
in that region. Save and send a test. In **Settings → Newsletters**, choose
**Amazon SES** or **Mailgun** explicitly to control newsletter delivery. Automatic
prefers configured Mailgun, then the transactional relay. Selecting a provider
explicitly reports missing credentials instead of falling back to another provider.
Blank credential fields preserve saved values; a single `-` clears them.

SES SMTP credentials are regional and differ from AWS API credentials; see
[Amazon's SMTP setup guide](https://docs.aws.amazon.com/ses/latest/dg/send-email-smtp.html).
SES account quotas and sandbox restrictions still apply. Newsletter bodies and
unsubscribe links are personalized for each subscriber before sending. SES
newsletters reuse SMTP connections, include a per-subscriber `List-Unsubscribe`
header, and retry explicit temporary SMTP refusals with backoff. Set **Newsletter
messages per second** in Email settings to the rate allocated to this site
(default 1). This is a per-newsletter limit: when sites share a platform SES
account, allocate the account quota across concurrent sends and reserve capacity
for transactional mail. AWS account quotas remain the final limit.

On vuuut-pro, the operator can manage SES or Mailgun for all sites. The tenant
screens show that delivery is managed, disable provider fields, and the Admin API
rejects changes to locked settings. Platform credentials are resolved from
`hostSettings.managedMail`, take precedence over stored tenant values, survive
cache reloads and previews, and are excluded from public settings and portable
exports. Removing the platform policy restores the tenant's saved configuration.

---

## Certificate options

`"ssl": true` is the whole configuration for a normal site. Certificates are
cached in `content/acme/` and survive restarts; renewal happens inside the
running process.

The expanded form, when you need it:

```json
"ssl": {
  "email": "you@example.com",
  "domains": ["example.com", "www.example.com"],
  "staging": false,
  "redirect_http": 80,
  "cache_dir": "content/acme"
}
```

| Field | Meaning |
|---|---|
| `email` | Where expiry warnings go if renewal breaks. |
| `domains` | Hostnames to cover. Defaults to the host in `url`. |
| `staging` | Use Let's Encrypt's test CA (see below). |
| `redirect_http` | Port for the HTTP→HTTPS redirect. `0` disables it. |
| `cache_dir` | Where issued certificates are stored. |

**Test with `"staging": true` first** if you are iterating on a setup.
Let's Encrypt rate-limits failed orders on the production CA; the staging CA is
far looser. Its certificates are deliberately not trusted by browsers — once a
staging run succeeds, remove the flag and restart.

### Bringing your own certificate

```json
"ssl": {
  "mode": "manual",
  "cert": "/etc/ssl/example.com/fullchain.pem",
  "key":  "/etc/ssl/example.com/privkey.pem"
}
```

This is also how to get HTTPS on `localhost`, which no public CA will issue
for — generate a certificate with
[mkcert](https://github.com/FiloSottile/mkcert) and point `mode: "manual"` at
it.

---

## Behind a reverse proxy

Terminating TLS in the server is simpler, but a proxy is fully supported. Turn
`ssl` off and listen on loopback:

```json
{
  "url": "https://example.com",
  "ssl": false,
  "server": { "host": "127.0.0.1", "port": 1971 }
}
```

`url` stays `https://` because that is what visitors use and what every link
the site writes must say. `ssl: false` only means *this* process serves plain
HTTP to the proxy.

Caddy, which handles its own certificates:

```caddy
example.com {
    reverse_proxy 127.0.0.1:1971
}
```

nginx:

```nginx
server {
    listen 443 ssl;
    server_name example.com;
    ssl_certificate     /etc/letsencrypt/live/example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/example.com/privkey.pem;

    client_max_body_size 100m;   # theme and media uploads

    location / {
        proxy_pass http://127.0.0.1:1971;
        proxy_set_header Host              $host;
        proxy_set_header X-Real-IP         $remote_addr;
        proxy_set_header X-Forwarded-For   $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_http_version 1.1;
    }
}
```

### Proxying a subdirectory

Both nginx conventions work, so you do not have to know which one you wrote —
the app accepts requests whether or not the prefix was stripped:

```nginx
# forwards /blog/ through (no trailing slash on proxy_pass)
location /blog/ { proxy_pass http://127.0.0.1:1971; }

# strips /blog/ before forwarding (trailing slash)
location /blog/ { proxy_pass http://127.0.0.1:1971/; }
```

Either way the URLs the app writes carry `/blog`, so links stay correct.

---

## Backups

Everything that matters is the site directory. Stop the server for a consistent
SQLite copy, or use `sqlite3 .backup`, which is safe on a running database:

```bash
sqlite3 content/data/ghost.db ".backup '/backup/ghost-$(date +%F).db'"
tar czf /backup/content-$(date +%F).tar.gz content/images content/media content/files content/themes
```

Keep `config.production.json` too. `content/acme/` does not need backing up —
certificates are re-requested if missing.

The admin also has **Settings → Advanced → Export** for a Ghost-format JSON
export of posts and tags, which is what you want for moving content between
installs rather than for disaster recovery.

---

## Upgrading

Local development installs use the release binary managed by `run.sh`.

```bash
git pull
./run.sh upgrade
```

The script builds the release binary before restarting it. Startup applies
pending database migrations. Git carries the code and bundled themes. Each
device keeps its own database, uploaded files, and local configuration.
To move an existing shop, transfer its database and content backup to the
other device.

Systemd installations use the system service. For a service installed
before the executable was renamed, update its `ExecStart` to
`/usr/local/bin/vuuut` before starting it again.

```bash
cd vuuut && git pull && cargo build --release
sudo systemctl stop ghost
sudo install -m 755 target/release/vuuut /usr/local/bin/vuuut
sudo systemctl daemon-reload
sudo systemctl start ghost
journalctl -u ghost -n 50
```

Database migrations run automatically at startup. Back the database up first.

---

## Troubleshooting

| Symptom | Cause and fix |
|---|---|
| `cannot listen on 0.0.0.0:443: Permission denied` | Ports under 1024 need a capability. Use the systemd unit from `vuuut systemd`, or `sudo setcap 'cap_net_bind_service=+ep' $(which vuuut)`. |
| `cannot listen on …: Address in use` | Something else holds the port — often an existing nginx or Apache. Find it with `sudo lsof -i :443`. To move this install instead, re-run `vuuut setup --force --port <n>`, or drop `--port` and let it find a free one. The server itself never changes port on its own: the port is part of the url every link is built from, so moving silently would break them all. |
| Browser shows a certificate warning | Either `"staging": true` is still set, or the certificate has not been issued yet. Check `journalctl -u ghost` for the ACME exchange. |
| Certificate never issues | Almost always DNS or a blocked port 443. Run `vuuut doctor`; it checks both. Cloudflare's orange-cloud proxy also intercepts the challenge — set that record to "DNS only". |
| `ssl is on but url is 'http://…'` | Change `url` to `https://`. The message names the exact value. |
| `'/ghost' is reserved … as a base path` | Those path segments belong to the app. Pick another, e.g. `/blog`. |
| Admin loads but sign-in bounces back to the form | The session cookie is scoped to the base path; make sure you are visiting the `url` from the config, not an IP or a different hostname. |
| Images 404 after moving the site | Re-check `url`. Image paths are stored without the base path and prefixed at render time, so a wrong `url` breaks them all at once. |
| Theme fails to load | The server falls back to another installed theme and logs the reason, so the admin stays reachable. Fix it in Settings → Themes. |
| Members never get magic-link emails | The default `Direct` transport is usually spam-filtered. Configure SMTP in Settings → Email. |

Raise the log level for more detail:

```bash
sudo systemctl edit ghost     # add: Environment=RUST_LOG=debug
```

---

## Configuration reference

`config.<env>.json` in the working directory, where `<env>` is `GHOST_ENV`
(default `development`; `vuuut setup` writes `production`). Every key can also
be set as an environment variable with `GHOST_` and `__` for nesting —
`GHOST_SERVER__PORT=8080`, `GHOST_DATABASE__CONNECTION__FILENAME=/data/g.db`.

| Key | Default | Meaning |
|---|---|---|
| `url` | `http://localhost:1971` | Public url, including any subdirectory. Decides the base path and every URL the site writes. |
| `ssl` | `false` | `true` for automatic certificates, `false` for plain HTTP, or an object (see above). |
| `server.host` | `127.0.0.1` | Address to bind. `vuuut setup` writes `0.0.0.0` when serving the public directly. |
| `server.port` | 443 with TLS, else the port in `url`, else 1971 | Port to bind. Left unset, a port in `url` is used, so the listener and every link the site writes always agree. |
| `database.connection.filename` | `content/data/ghost.db` | SQLite file, relative to the config's directory. |
| `paths.contentPath` | `content` | Themes, images, data, the ACME cache. |
| `mail.transport` | `Direct` | Starting value only; email is configured in the admin. |

## What's implemented

| Area | Status |
|---|---|
| Theme engine (Handlebars) | ✅ layouts (`{{!< default}}`), theme partials override builtins, `@site`/`@config` data, `{{^helper}}` inverted sections, ~40 helpers incl. `foreach`, `content`, `excerpt`, `img_url`, `date`, `is`, `has`, `pagination`, `ghost_head`/`ghost_foot`, `asset` fingerprinting, `tags`/`authors`, `navigation`, `{{#get}}` with NQL filters + `{{path}}` interpolation, `prev_post`/`next_post`, `match`, `plural`, `t` |
| Dynamic routing | ✅ `content/routes.yaml` (routes/collections/taxonomies, permalinks, `/page/N/`, RSS mounts), `content/redirects.yaml` (301/302 + regex + `$n` captures) |
| Content API | ✅ `/vuuut/api/content/{posts,pages,tags,authors,settings,tiers,newsletters}` browse + read by id/slug, `?key=` auth (required Content key), NQL `filter=`/`include=`/`order=`/`limit=`/`fields=`/`formats=`, Ghost envelope shapes |
| Admin API | ✅ setup flow, bcrypt session login (DB-backed, `ghost-admin-api-session` cookie), posts/pages/tags/users/settings/integrations CRUD, actions audit log, image/media upload |
| Admin UI | ✅ server-rendered: setup wizard, sign in/out, posts/pages list, Koenig/Lexical editor with Markdown cards (tags, featured, status), tags, full Ghost-style settings hub — general, meta data, social accounts, analytics, site (announcement bar w/ server-rendered bar), membership (access, tiers, signup portal, newsletters), growth (recommendations, signup forms, native social web and Explore synchronization), advanced (integrations, Ghost-format import/export, code injection, labs), history (audit log), danger zone — plus navigation editor (primary + secondary menus) |
| Integrations | ✅ built-in apps — Zapier (Admin API key + URL), Slack (incoming webhook, test send, notify on publish), Unsplash (editor picker, own access key) — plus custom integrations with a Content and Admin API key each |
| Forms | ✅ Modules → Forms: a form builder (text, email, phone, URL, number, date, long text, dropdown, single/multiple choice, consent) and the responses sent through each form, with a CSV export. A **Form** card in the post/page editor (`+` or `/form`) embeds a form by reference, so edits apply everywhere it is used. After a response a form shows a message, shows a link to a URL or uploaded file, or redirects. Notifications go to the form's own addresses, else the site-wide list, else the owner, through the transactional mail in Settings → Email. Responses pass a same-origin check, per-address and per-form rate limits, a signed single-use token with a minimum fill time, a decoy field and server-side validation against the form's definition. Site-wide switches are in Settings → Forms |
| Markdown | ✅ comrak (GFM + raw HTML) → `html`/`plaintext`/`reading_time`; markdown source round-trips in a `markdown` column |
| Sitemap / RSS | ✅ `/sitemap.xml` + per-resource maps, `/rss/` per collection/taxonomy, `/feed/` → 301 |
| Errors | ✅ theme `error.hbs` hierarchy (`error-<code>` → `error-<N>xx` → `error`) with builtin fallback |
| Database | ✅ SQLite (WAL, FK on), embedded migrations, Ghost-compatible column names (import-friendly), Ghost-style seeding (roles/permissions matrix, ~130 default settings with dynamic secrets, fixture content, builtin integrations) |

Current feature coverage and provider configuration are tracked in
[the parity implementation worklog](docs/native-parity-worklog.md) and
[the October 29 audit](docs/ghost-feature-audit-2026-10-29.md). Membership,
newsletters, comments, Stripe offers, oEmbed, Koenig/Lexical, and native image
resizing are implemented. AVIF support requires Rust 1.98 or newer; x86 build
hosts also need NASM for the decoder dependency. SVG images remain vector.

## Integrations and headless

See [Integrations and headless frontends](docs/integrations-and-headless.md) for
Content and Admin API usage, custom integration keys, signed webhooks, frontend
builds, and provider configuration. The guide also describes what the automated
compatibility checks cover.

## Architecture

```
crates/
  vuuut-core      config (Ghost-style layered JSON + GHOST_* env), errors,
                  24-hex ObjectIds, Ghost slug rules, dates, domain models
                  + Content-API JSON serializers, base-path URL handling
                  (`url`: the subdirectory install's single choke point)
  vuuut-nql       Ghost's NQL filter language: parser → parameterized SQL
                  (virtual keys: primary_tag/author(s)/tag(s)), in-memory
                  evaluation for routing ownership
  vuuut-db        SQLite pool + migrations + seeder, repositories
                  (posts/tags/users/settings/api-keys/sessions/…)
  vuuut-routing   routes.yaml/redirects.yaml → router tree with Ghost's
                  dominance order, permalink build/parse, template resolution
  vuuut-render    theme loading/validation, Handlebars registry, preprocessing
                  (@site → @root rewrite, layout extraction, inverted
                  sections), helpers, comrak markdown pipeline
  vuuut-api       AppState, Content API, Admin API, image upload
  vuuut-admin-ui  built-in server-rendered admin area
  vuuut-front     public site: routing → fetch → render, sitemap, RSS,
                  theme assets, /content/* static files
  vuuut           the binary: CLI (setup/doctor/systemd), boot sequence,
                  HTTP composition, and listening — plain, TLS from files,
                  or TLS with automatic certificates
migrations/       embedded SQL migrations (schema mirrors Ghost's columns)
content/          themes/, data/, images/, routes.yaml, redirects.yaml
```

Adding an administrative feature of your own? See
[How to add an admin module](docs/module-pattern.md) — a map of
`vuuut-admin-ui`, the nine places a module registers itself, and the security
and testing rules every module keeps. Forms is the worked example.

## Compatibility notes

- **Themes**: `content/themes/flux` runs unchanged (its own `routes.yaml` is
  copied to `content/routes.yaml`). handlebars-rust vs express-hbs gaps are
  bridged by preprocessing (`@site` → `@root.site`, `{{^helper}}` →
  `{{#helper}}…{{else}}`) and a `blockHelperMissing` implementation.
- **Database**: same table/column names as Ghost's SQLite schema (plus a
  `posts.markdown` column), so a future `INSERT INTO … SELECT` import from a
  real Ghost database works. Passwords are bcrypt like Ghost.
- **Config**: `config.development.json` / `config.production.json` in the
  working directory, `GHOST_…__…` env overrides, defaults like Ghost
  (port 1971, `content/` path).
- **HTTPS**: terminated in-process, with certificates from Let's Encrypt
  requested and renewed automatically (`"ssl": true`). Ghost itself has no
  equivalent — it expects a reverse proxy and an external certbot. A proxy is
  still supported; see [Behind a reverse proxy](#behind-a-reverse-proxy).
- **Subdirectory installs**: a path on `url` works out of the box, which in
  Ghost itself takes a good deal of proxy and asset configuration to approach.
  See [Guide 3](#guide-3--subdomain-or-subdirectory).

Visitor countries use CDN country headers or a local MMDB database. Put
`dbip-country-lite.mmdb` or `GeoLite2-Country.mmdb` in `content/data/`, or set
`hostSettings.analytics.geoipDatabase` to a database path (relative paths use
the config directory). [DB-IP Country Lite](https://db-ip.com/db/download/ip-to-country-lite)
provides a free monthly database; replace the file and restart to update it.
Forwarded visitor addresses are read only when the connecting peer is a local
or private reverse proxy. Configure that proxy to overwrite forwarding headers.
Direct localhost/private-network visits have no geographic country, and past
unknown visits cannot be located because visitor IPs are not stored.

## Tests

```bash
cargo test --workspace
```

265 unit tests: NQL parser/SQL compilation (incl. injection attempts), slug
rules, routes.yaml parsing + router matching, redirects, template resolution,
preprocessor rewrites, markdown pipeline, handlebars helper mechanics,
base-path joining/stripping with the HTML rewrite in both directions,
`url` + `ssl` resolving into a listening plan, install-time port selection,
per-instance service naming, and Slack webhook validation.


Hosted email volumes are enforced at send time through `hostSettings.emailQuota`
and `hostSettings.limits.emails.maxPeriodic`. Transactional and newsletter sends
share persistent monthly reservations across every transport. An operator may
set `emailQuota.autoStop` to false to keep counting without stopping delivery.
`GET /vuuut/api/admin/email_usage/` is private to administrators and Admin API
integrations and reports current-period usage, daily activity and provider totals.
Standalone installs with no host ceiling keep sending without a volume limit.

Native Vuuut Click reporting and privacy-preserving CMS delivery are optional.
See [native connector setup](docs/native-click.md) for standalone/managed setup,
consent, credentials, staff access and transactional event delivery.

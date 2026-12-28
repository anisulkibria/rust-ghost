# Installing Vuuut on a server

For running Vuuut on your own machine, see the [quick start](../README.md#quick-start).
This guide covers a real site: a server, a domain, HTTPS, and keeping it
running.

- [Other ways to install](#other-ways-to-install): install script, Homebrew, Docker
- [Production server with a domain and HTTPS](#production-server-with-a-domain-and-https)
- [Subdomain or subdirectory](#subdomain-or-subdirectory)
- [Several sites on one server](#several-sites-on-one-server)
- [Running as a service](#running-as-a-service) (Linux, macOS, Windows)
- [Certificate options](#certificate-options)
- [Behind a reverse proxy](#behind-a-reverse-proxy)
- [Backups](#backups)
- [Upgrading](#upgrading)
- [Troubleshooting](#troubleshooting)

## Production server with a domain and HTTPS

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

> **Skip Steps 2–4 with a release binary.** Once 7.0.0 is out, this
> downloads the build for your machine, checks its SHA-256 and puts `vuuut`
> in `/usr/local/bin`; then carry on from Step 5:
>
> ```bash
> curl -fsSL https://raw.githubusercontent.com/anisulkibria/vuuut/main/install.sh | sh
> ```

### Step 3 — Download the CMS

```bash
git clone https://github.com/anisulkibria/rust-ghost.git ~/vuuut
cd ~/vuuut
```

That is the whole CMS: server, admin UI, the free Wayletter theme, and the migrations. There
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
> The binary carries the free Wayletter theme, so nothing else needs
> copying. A binary built on macOS will not run on Linux.

### Step 5 — Create a service user and a site directory

Running as a dedicated account with no login shell keeps the site's files
separate from the rest of the machine:

```bash
sudo useradd --system --create-home --shell /usr/sbin/nologin vuuut
sudo mkdir -p /var/www/example.com
sudo chown -R vuuut:vuuut /var/www/example.com
```

There is no theme to copy: on first start, when `content/themes/` has no
theme in it, Vuuut writes the free Wayletter theme there. Add others later
under Settings → Themes.

This directory is everything that is yours — config, database, uploads,
themes. It is the only place the server writes, and the only thing you need to
back up.

### Step 6 — Write the config

```bash
cd /var/www/example.com
sudo -u vuuut vuuut setup --url https://example.com --ssl --email you@example.com
```

That writes `config.production.json`:

```json
{
  "url": "https://example.com",
  "ssl": { "email": "you@example.com" },
  "server": { "host": "0.0.0.0" },
  "database": {
    "client": "sqlite3",
    "connection": { "filename": "content/data/vuuut.db" }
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
sudo -u vuuut VUUUT_ENV=production vuuut doctor
```

```
  ok    config         loaded for env 'production'
  ok    url            https://example.com
  ok    content        /var/www/example.com/content is writable
  ok    database       /var/www/example.com/content/data/vuuut.db (migrated)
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
sudo VUUUT_ENV=production vuuut systemd --user vuuut --write
sudo systemctl enable --now vuuut
systemctl status vuuut
```

The generated unit runs as the `vuuut` user, restarts on failure, starts on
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
journalctl -u vuuut -f
```

Your site is now live at **https://example.com**.

### Step 11 — Set up email

Email carries staff invitations, password resets and member sign-in links, so
a site with members needs it. Configure it in the admin at **Settings →
Email** — not in the config file. See [Email](configuration.md#email) for which transport to
pick.

---

## Other ways to install

Each of these gives you the same `vuuut` binary as building from source.
Then make a folder for the site, `cd` into it and follow
[Step 6](#step-6--write-the-config) onwards. Release builds exist for Linux
(x86_64, arm64), macOS (Intel, Apple silicon) and Windows (x86_64).

**Install script (Linux, macOS).** Downloads the right archive from GitHub
Releases, checks its SHA-256 and installs to `/usr/local/bin` (or
`~/.local/bin`):

```bash
curl -fsSL https://raw.githubusercontent.com/anisulkibria/vuuut/main/install.sh | sh
```

Set `VUUUT_INSTALL_VERSION=v7.0.0` for a particular release, or
`VUUUT_INSTALL_DIR` for another folder. Read the script first if you prefer:
it is [install.sh](../install.sh) in this repository.

**Install script (Windows, PowerShell).** Installs to
`%LOCALAPPDATA%\Programs\Vuuut` and adds it to your user `PATH`:

```powershell
irm https://raw.githubusercontent.com/anisulkibria/vuuut/main/install.ps1 | iex
```

**Homebrew (macOS, Linux).**

```bash
brew install anisulkibria/vuuut/vuuut
```

`brew upgrade vuuut` moves to a new release; read [Upgrading](#upgrading)
first.

**Docker.** SQLite needs no Docker, but if you run everything in containers:

```bash
docker run -d --name vuuut -p 1971:1971 \
  -v vuuut:/var/lib/vuuut/content \
  -e VUUUT_URL=http://localhost:1971 \
  ghcr.io/anisulkibria/vuuut:7
```

Everything the site writes (database, uploads, themes) is in the volume.
Configuration comes from `VUUUT_*` environment variables, where `__` nests a
key (`VUUUT_DATABASE__CLIENT=mysql`,
`VUUUT_DATABASE__CONNECTION__HOST=db`), or from a `config.production.json`
mounted at `/var/lib/vuuut/config.production.json`. Run commands inside the
container with `docker exec -it vuuut vuuut doctor`. To build the image
yourself: `docker build -t vuuut .` in a checkout.

## Subdomain or subdirectory

### On a subdomain — `blog.example.com`

**Exactly the same as [Production server](#production-server-with-a-domain-and-https).**
A subdomain is just a hostname, so there are no extra steps. Two things change:

1. **Step 1**, the DNS record is for the subdomain:

   | Type | Name | Value |
   |---|---|---|
   | A | `blog.example.com` | `203.0.113.10` |

2. **Step 6**, the url is the subdomain:

   ```bash
   sudo -u vuuut vuuut setup --url https://blog.example.com --ssl --email you@example.com
   ```

Everything else — the service user, `doctor`, `systemd`, the firewall, the
certificate — is identical. The admin ends up at
`https://blog.example.com/vuuut/`.

### Under a subdirectory — `example.com/blog`

Also the same as Guide 2, with **one** change: put the path on the url.

```bash
sudo -u vuuut vuuut setup --url https://example.com/blog --ssl --email you@example.com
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
  [Proxying a subdirectory](#proxying-a-subdirectory). When that other website is
  on **another server**, or you want `/blog`, `/store` and `/events` from one
  Vuuut, follow [Vuuut inside another website](another-website.md).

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
sudo mkdir -p /var/www/first.com && sudo chown -R vuuut:vuuut /var/www/first.com
cd /var/www/first.com
sudo -u vuuut vuuut setup --url https://first.com --no-ssl
sudo vuuut systemd --write --name first
sudo systemctl enable --now first

# second site — same commands, different directory and name
sudo mkdir -p /var/www/second.com && sudo chown -R vuuut:vuuut /var/www/second.com
cd /var/www/second.com
sudo -u vuuut vuuut setup --url https://second.com --no-ssl
sudo vuuut systemd --write --name second
sudo systemctl enable --now second
```

Three things make this work:

- **Ports sort themselves out.** `vuuut setup` without `--port` starts at 1971
  and walks upwards until it finds a port nothing is listening on, then writes
  that port *and* the matching url. The second install lands on 1972, the third
  on 1973, and so on. Pass `--port` to choose instead.

- **`--name` gives each instance its own service.** Without it every install
  writes `vuuut.service`, and the second would take over the first. `vuuut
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
sudo -u vuuut vuuut setup --url https://new-site.com --no-ssl
```

The port search steps over whatever is already listening, including the
loopback-only sockets Node's Ghost binds, and reports the port it settled on.
Then add a server block to the nginx you already have, pointing at that port,
exactly as in [Behind a reverse proxy](#behind-a-reverse-proxy).

`vuuut doctor` is worth running in each site's directory afterwards: it checks
that instance's own ports, database and certificate state.

---

## Running as a service

The server should start with the machine and restart if it stops.

### Linux (systemd)

`vuuut systemd --write` installs a unit for the site in the current
directory (step 9 of [Production server](#production-server-with-a-domain-and-https)
uses it). `--name` gives each instance its own unit when several sites share
a server.

### macOS (launchd)

Save this as `~/Library/LaunchAgents/com.vuuut.site.plist`, with the paths
changed to your site directory and binary:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.vuuut.site</string>
  <key>ProgramArguments</key><array><string>/usr/local/bin/vuuut</string></array>
  <key>WorkingDirectory</key><string>/Users/you/vuuut-site</string>
  <key>EnvironmentVariables</key><dict><key>VUUUT_ENV</key><string>production</string></dict>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>StandardOutPath</key><string>/Users/you/vuuut-site/vuuut.log</string>
  <key>StandardErrorPath</key><string>/Users/you/vuuut-site/vuuut.log</string>
</dict>
</plist>
```

Then load it, and check it is running:

```bash
launchctl load ~/Library/LaunchAgents/com.vuuut.site.plist
launchctl list | grep vuuut
```

`launchctl unload` with the same path stops it. A LaunchAgent runs while you
are logged in; for a server that runs with nobody logged in, put the file in
`/Library/LaunchDaemons/` instead (owned by root) and add a `UserName` key.

### Windows (Task Scheduler)

Build the release binary (`.\run build`), then register a task that starts
it when the machine boots. In an Administrator PowerShell, from the site
directory:

```powershell
$dir = (Get-Location).Path
$action  = New-ScheduledTaskAction -Execute "$dir\target\release\vuuut.exe" -WorkingDirectory $dir
$trigger = New-ScheduledTaskTrigger -AtStartup
$settings = New-ScheduledTaskSettingsSet -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1) -ExecutionTimeLimit 0
Register-ScheduledTask -TaskName "Vuuut" -Action $action -Trigger $trigger -Settings $settings -User "SYSTEM" -RunLevel Highest
Start-ScheduledTask -TaskName "Vuuut"
```

`Stop-ScheduledTask -TaskName Vuuut` stops it and `Unregister-ScheduledTask
-TaskName Vuuut` removes it. Set `VUUUT_ENV` to `production` for the SYSTEM
account (System Properties → Environment Variables) when the site uses
`config.production.json`.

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

Rate limits and the firewall go by the visitor's address, which the proxy
passes on in `X-Forwarded-For`. The server believes that header only from a
proxy on the same machine or private network, and takes the address the proxy
itself added, never one the visitor sent. If your proxy connects from a public
address, or Cloudflare is in front of it, name it:

```json
{ "server": { "trustedProxies": ["cloudflare", "203.0.113.10"] } }
```

Entries are addresses, CIDR ranges, or the word `cloudflare`. Without this,
everybody who comes through that proxy shares one rate limit. Only add
`cloudflare` when your server accepts connections from Cloudflare alone.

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
sqlite3 content/data/vuuut.db ".backup '/backup/vuuut-$(date +%F).db'"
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
sudo systemctl stop vuuut
sudo install -m 755 target/release/vuuut /usr/local/bin/vuuut
sudo systemctl daemon-reload
sudo systemctl start vuuut
journalctl -u vuuut -n 50
```

Database migrations run automatically at startup. Back the database up first.

### Before upgrading

1. Read the [changelog](../CHANGELOG.md) entries between your version
   (`vuuut --version`) and the new one. A new **major** version lists what
   you may need to change; minor and patch releases need nothing.
2. Back up the database and uploads (see [Backups](#backups)), and keep
   the current binary: `cp /usr/local/bin/vuuut /usr/local/bin/vuuut.previous`.

### Rolling back

Migrations only run forward, so an older binary can't open a database a
newer one has migrated. To go back:

```bash
sudo systemctl stop vuuut
sudo install -m 755 /usr/local/bin/vuuut.previous /usr/local/bin/vuuut
cp /backup/vuuut-2027-01-01.db content/data/vuuut.db   # the backup from before the upgrade
sudo systemctl start vuuut
```

Anything written after the upgrade (new posts, members, orders) is in the
newer database only; export it first if you need it.

---

## Troubleshooting

| Symptom | Cause and fix |
|---|---|
| `cannot listen on 0.0.0.0:443: Permission denied` | Ports under 1024 need a capability. Use the systemd unit from `vuuut systemd`, or `sudo setcap 'cap_net_bind_service=+ep' $(which vuuut)`. |
| `cannot listen on …: Address in use` | Something else holds the port — often an existing nginx or Apache. Find it with `sudo lsof -i :443`. To move this install instead, re-run `vuuut setup --force --port <n>`, or drop `--port` and let it find a free one. The server itself never changes port on its own: the port is part of the url every link is built from, so moving silently would break them all. |
| Browser shows a certificate warning | Either `"staging": true` is still set, or the certificate has not been issued yet. Check `journalctl -u vuuut` for the ACME exchange. |
| Certificate never issues | Almost always DNS or a blocked port 443. Run `vuuut doctor`; it checks both. Cloudflare's orange-cloud proxy also intercepts the challenge — set that record to "DNS only". |
| `ssl is on but url is 'http://…'` | Change `url` to `https://`. The message names the exact value. |
| `'/ghost' is reserved … as a base path` | Those path segments belong to the app. Pick another, e.g. `/blog`. |
| Admin loads but sign-in bounces back to the form | The session cookie is scoped to the base path; make sure you are visiting the `url` from the config, not an IP or a different hostname. |
| Images 404 after moving the site | Re-check `url`. Image paths are stored without the base path and prefixed at render time, so a wrong `url` breaks them all at once. |
| Theme fails to load | The server falls back to another installed theme and logs the reason, so the admin stays reachable. Fix it in Settings → Themes. |
| Members never get magic-link emails | The default `Direct` transport is usually spam-filtered. Configure SMTP in Settings → Email. |

Raise the log level for more detail:

```bash
sudo systemctl edit vuuut     # add: Environment=RUST_LOG=debug
```

# Configuration

## Config file

`config.<env>.json` in the working directory, where `<env>` is `VUUUT_ENV`
(default `development`; `vuuut setup` writes `production`). Every key can also
be set as an environment variable with `VUUUT_` and `__` for nesting —
`VUUUT_SERVER__PORT=8080`, `VUUUT_DATABASE__CONNECTION__FILENAME=/data/g.db`.

| Key | Default | Meaning |
|---|---|---|
| `url` | `http://localhost:1971` | Public url, including any subdirectory. Decides the base path and every URL the site writes. |
| `ssl` | `false` | `true` for automatic certificates, `false` for plain HTTP, or an object (see [Certificate options](install.md#certificate-options)). |
| `server.host` | `127.0.0.1` | Address to bind. `vuuut setup` writes `0.0.0.0` when serving the public directly. |
| `server.port` | 443 with TLS, else the port in `url`, else 1971 | Port to bind. Left unset, a port in `url` is used, so the listener and every link the site writes always agree. |
| `database.connection.filename` | `content/data/vuuut.db` | SQLite file, relative to the config's directory. |
| `paths.contentPath` | `content` | Themes, images, data, the ACME cache. |
| `mail.transport` | `Direct` | Starting value only; email is configured in the admin. |
### MySQL

SQLite needs no setup and suits most sites. For MySQL 8 (or MariaDB), set
the client and a login instead of a file:

```json
"database": {
  "client": "mysql",
  "connection": { "host": "127.0.0.1", "port": 3306, "user": "vuuut", "password": "…", "database": "vuuut" }
}
```

The database must exist and use `utf8mb4`; Vuuut creates the tables.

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

Which config file is read depends on `VUUUT_ENV`: `config.production.json`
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

## On a hosting platform

vuuut-pro runs each site as a process of its own and gives it a secret in
`hostSettings.platform.secret` (as `VUUUT_HOST_SETTINGS__PLATFORM__SECRET`).
With it, and only with it, the site answers the platform at
`/.vuuut/platform/status`, `/schedule` and `/login`: what it is doing, when it
next has work, how much storage it uses, and a sign-in link that works once
within a minute. Without the setting those addresses do not exist.

A new background timer has to be added to `vuuut_api::upcoming`, or it will run
late on a hosted site that was asleep.

`hostSettings.limits.storage` (`{"max": bytes, "error": "…"}`) refuses uploads,
themes and backups that would go past it. `{{max}}` in the message is written
as gigabytes.

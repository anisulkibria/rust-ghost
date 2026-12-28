# Vuuut

Vuuut is a complete, open source content management system. One program runs
your website, online store, memberships, newsletter and thirteen built-in
apps, together with the admin you manage them in.

There are no plugins to collect and keep in step. Bookings, courses, events, a
forum, a job board, a podcast, a page builder, a CRM and live chat are part of
Vuuut. Switch on what your site needs and leave the rest off.

- **One program, written in Rust.** The database (SQLite) is built in, and a
  site on a public domain can get and renew its own HTTPS certificates. MySQL
  is supported when you want it.
- **Runs on Linux, macOS and Windows.**
- **Yours to keep.** Host it yourself, export everything, and read or change
  the source under the [AGPL v3](LICENSE).

![The Vuuut dashboard, with visitors, members, revenue and what needs doing](docs/images/dashboard.webp)

**Install on:** [Linux](#install-on-linux) | [macOS](#install-on-macos) |
[Windows](#install-on-windows) | [a server with your domain](#putting-a-site-online)

## Contents

- [What you can build](#what-you-can-build)
- [Blogging and publishing](#blogging-and-publishing)
- [Apps](#apps)
- [Features](#features)
- [Quick start](#quick-start)
- [Putting a site online](#putting-a-site-online)
- [Updating](#updating)
- [Configuration](#configuration)
- [Themes](#themes)
- [APIs and headless sites](#apis-and-headless-sites)
- [Documentation](#documentation)
- [Getting help](#getting-help)
- [Contributing](#contributing)
- [Licence](#licence)

## What you can build

| Site | What Vuuut gives it |
|---|---|
| **Online store** | Products, stock, checkout, shipping, discounts, invoices and reviews |
| **Blog, magazine or newsletter** | A rich editor, several newsletters, paid memberships, comments and an editorial board |
| **Company or agency site** | Page builder, services, case studies, a team page, forms and a CRM |
| **Clinic, salon, restaurant or law firm** | Online booking, staff hours, reminders, opening hours, maps and reviews |
| **Online school** | Courses, quizzes, assignments, certificates and paid enrolment |
| **School, college or university** | Admissions, timetable, attendance, exams, report cards, fees and a family portal |
| **Community** | Forums, a members' network with groups and messages, and moderation |
| **Estate agency** | Property search with a map, viewing requests, saved homes and MLS feeds |
| **Directory or job board** | Listings from visitors, review before publishing, expiry dates and applications |
| **Podcast** | Hosting, a feed for Apple Podcasts and Spotify, transcripts and members-only episodes |
| **Product documentation** | Docs, a helpdesk and a changelog, with search and reader feedback |

One site can be several of these at once. They share the same members,
payments, calendars, reviews and design.

## Blogging and publishing

Every Vuuut site starts as a full blog, with nothing to switch on.

![The Posts list, with drafts, scheduled and published posts, tags and views](docs/images/posts.webp)

- **Posts and pages** with a feature image, excerpt, tags and one or more
  authors. Each tag and author has a page of its own.
- **Drafts and scheduling**, private preview links, version history and
  featured posts.
- **A Posts list** you can search, filter and sort, with views for each post,
  saved filters and changes to many posts at once.
- **Public, members-only or paid posts**, and publishing by email to your
  newsletter.
- **Comments** with moderation, RSS feeds, and search and social details for
  every post.
- **Custom fields**, a media library and image optimisation.
- **An editorial board** with stages, reviewers, due dates and approval before
  publishing.
- **About 65 languages** to publish in, each with its own addresses and menus.

The block editor takes images, galleries, video, audio, files, buttons,
products, embeds, Markdown and HTML. Type `/` to add a block, and save the ones
you use often as snippets.

![A post open in the editor, with its image and settings beside it](docs/images/editor.webp)

## Apps

An app adds a whole section to your site, drawn in your theme, with its own
admin. Each has an on/off switch. Turning one off hides its pages and keeps
its data. Every address can be changed.

![The Apps page in the admin, with a switch on each app](docs/images/apps.webp)

| App | What it does | Default address |
|---|---|---|
| **E-commerce & Online Stores** | Physical goods, downloads and services: variants, collections, stock, orders, refunds, shipping rates, tax, discount codes, abandoned checkouts, PDF invoices and packing slips | `/shop/` |
| **Booking & Appointment** | Services, classes, staff hours and time off, approval, online payment, reminders, and links to reschedule or cancel | `/book/` |
| **LMS & Online Courses** | Lessons, video, quizzes, graded assignments, lessons released over time, progress and certificates | `/courses/` |
| **Event Management** | One-off and repeating events, RSVPs, tickets, waitlists, check-in and calendar feeds | `/events/` |
| **Institute Management System** | Admissions, students, timetable, attendance, exams, report cards, fees, ID cards and a portal | `/institute/` |
| **Real Estate & Property** | Homes for sale and rent, maps, agents, viewings, saved searches, alerts, and MLS and IDX feeds | `/properties/` |
| **Job Boards & Recruitment** | Listings, companies, applications with private CVs, a hiring pipeline and email alerts | `/jobs/` |
| **Directory & Classified Listings** | Places, businesses and items for sale, with categories, maps, opening hours and visitor submissions | `/directory/` |
| **Forums & Discussion Boards** | Categories, topics, Q&A with accepted answers, ranks, moderation and email replies | `/forums/` |
| **Social Networking** | Profiles, an activity feed, groups, following and private messages | `/network/` |
| **Podcast** | Shows, episodes, chapters, transcripts, private feeds, sponsors and download numbers | `/podcast/` |
| **Portfolio** | Projects, services, clients, testimonials, a résumé or a team, and a project brief form | `/portfolio/` |
| **Docs & Updates** | Documentation, a helpdesk and product updates, with Markdown import and export | `/docs/`, `/helpdesk/`, `/updates/` |

![The product list of the E-commerce app](docs/images/products.webp)

To see an app with content in it, load its sample under **Tools → Demo
content**, and remove it again with one click.

## Features

### Design

- **Page builder** with 71 widgets, separate settings for desktop, tablet and
  phone, saved templates, motion, and content shown only to chosen visitors.
- **Theme Builder** for your own header, footer, post layout and popups.
- Dropdown and mega menus, sliders and carousels, tables, polls, maps,
  calendars, notice boards, popups and announcement bars.
- A coming-soon or maintenance page with a countdown and a preview link.

![A portfolio homepage open in the page builder](docs/images/page-builder.webp)

### Members and customers

- Free and paid memberships, tiers, offers and members-only content. Members
  sign in with a link sent by email, so they have no password to forget.
- Newsletters with their own design, sent through SMTP, Amazon SES or Mailgun.
- A CRM that gathers everyone who joins, buys, books or writes, with deals,
  tasks, segments, lead scoring and automated journeys.
- Live chat with a shared inbox, plus forms, comments, reviews and enquiries.
- Payments through Stripe, Polar and Gumroad, and bank transfer or cash on
  delivery for the store.

### Search engines, sharing and reports

- Sitemaps, canonical addresses, social cards and schema.org data on every
  page, and an audit that lists what to fix first.
- `llms.txt` and a Markdown version of public posts for AI tools. Both can be
  turned off.
- Built-in analytics without cookies or stored IP addresses.
- Automatic sharing to eight networks, and an account of the site's own that
  people can follow from Mastodon and other ActivityPub apps.
- Site search with synonyms, an affiliate programme, and an ad manager.

### Safety and speed

- Five staff roles, plus custom roles that set access for every tool, app and
  settings page.
- Two-factor sign-in by email, session control, lockouts, a firewall and a
  security report.
- A cookie banner that holds trackers back until a visitor agrees, with a
  consent log.
- Scheduled backups of the whole site, and restore from the admin.
- A page cache that clears itself when content changes, and Cloudflare
  purging.

### Moving in and out

- Import from WordPress, Ghost, Substack, Medium, Blogger or any RSS feed,
  from the live site or from an export file.
- Export everything for another Vuuut site, or your content for Ghost or
  WordPress.

## Quick start

These steps run Vuuut on your own computer, to try it out or to build a theme.
They download the source and build it. Follow the part for your system, then
[create your account](#create-your-account).

The build needs about 2 GB of memory and 5 GB of free disk space. The first
one takes several minutes; later starts take a second or two.

> Ready-made programs for every system, a Docker image and a Homebrew formula
> come with the 7.0.0 release, and need no build. See
> [Other ways to install](docs/install.md#other-ways-to-install).

### Install on Linux

**1. Install the build tools.** On Debian or Ubuntu:

```bash
sudo apt update
sudo apt install build-essential curl git nasm lsof
```

On Fedora, use `sudo dnf install gcc curl git nasm lsof`. On Arch, use
`sudo pacman -S --needed base-devel curl git nasm lsof`.

**2. Install Rust.**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
```

**3. Download Vuuut and start it.**

```bash
git clone https://github.com/vuuut/vuuut-cms.git vuuut
cd vuuut
cargo run --release
```

### Install on macOS

This works on Apple silicon and Intel Macs.

**1. Install Apple's command line tools.** They include Git and a compiler.

```bash
xcode-select --install
```

On an Intel Mac, also install NASM with [Homebrew](https://brew.sh):
`brew install nasm`. Apple silicon does not need it.

**2. Install Rust.**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
```

**3. Download Vuuut and start it.**

```bash
git clone https://github.com/vuuut/vuuut-cms.git vuuut
cd vuuut
cargo run --release
```

### Install on Windows

Use Windows 10 or 11 on a 64-bit Intel or AMD computer. Run the commands in
PowerShell.

**1. Install the build tools and Rust.**

```powershell
winget install --id Git.Git -e
winget install --id NASM.NASM -e
winget install --id Rustlang.Rustup -e
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

The last one is Microsoft's C++ compiler. It is a large download and shows no
progress while it installs.

**2. Open a new PowerShell window and check NASM.**

```powershell
nasm -v
```

If the command is not found, add NASM's folder to your `Path`, then open
another new window:

```powershell
[Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path', 'User') + ';C:\Program Files\NASM', 'User')
```

**3. Download Vuuut and start it.**

```powershell
git clone https://github.com/vuuut/vuuut-cms.git vuuut
cd vuuut
cargo run --release
```

### Create your account

When Vuuut is ready, the terminal shows:

```
Vuuut ready in 0.69s — http://localhost:1971 (admin at http://localhost:1971/vuuut/)
```

1. Open **http://localhost:1971/vuuut/** and fill in the form. This creates the
   owner account and names your site.
2. Open **http://localhost:1971** to see the site.
3. Go to **Apps** and switch on what you need.

[Your first hour](https://vuuut.com/docs/first-steps/) goes through the rest:
theme, menus, email, payments and backups.

To fill the site with example posts, stop Vuuut with Ctrl+C, run
`cargo run --release -- seed-demo`, and start it again.

### Keep it running in the background

`cargo run` stops when you close the terminal. The run script keeps the same
program going in the background:

| | Linux and macOS | Windows |
|---|---|---|
| Start | `./run.sh start` | `.\run start` |
| Stop | `./run.sh stop` | `.\run stop` |
| Check | `./run.sh status` | `.\run status` |
| Show the log | `./run.sh log` | `.\run log` |

To start Vuuut with the computer, see
[Running as a service](docs/install.md#running-as-a-service).

### Where your site is kept

Everything you add is in the `content` folder, inside the `vuuut` folder:

| Path | What it holds |
|---|---|
| `content/data/vuuut-dev.db` | The database: posts, members, orders and settings |
| `content/images/`, `content/media/`, `content/files/` | Uploads |
| `content/themes/` | Installed themes |

To start over with an empty site, stop Vuuut and delete the three files in
`content/data/` whose names begin with `vuuut-dev.db`.

### If something goes wrong

| Problem | What to do |
|---|---|
| Port 1971 is already in use | Choose another. Linux and macOS: `VUUUT_SERVER__PORT=1980 VUUUT_URL=http://localhost:1980 cargo run --release`. PowerShell: `$env:VUUUT_SERVER__PORT=1980; $env:VUUUT_URL='http://localhost:1980'; cargo run --release` |
| The build stops with `signal: 9` | The computer ran out of memory. Close other programs or add swap, then run the command again. |
| `linker 'cc' not found` or `link.exe not found` | The compiler from step 1 is missing. Install it and open a new terminal. |
| The build cannot find `nasm` | Install NASM and open a new terminal. On Windows, check the `Path` step. |

## Putting a site online

You need a Linux server with a public IP address, a domain that points to it,
and ports 80 and 443 open. A small site runs well on 1 CPU and 512 MB of
memory. Vuuut gets its own certificates, so nginx and certbot are optional.

With the `vuuut` program installed in `/usr/local/bin` and a `vuuut` user to
run it, the main steps are:

```bash
cd /var/www/example.com
sudo -u vuuut vuuut setup --url https://example.com --ssl --email you@example.com
sudo VUUUT_ENV=production vuuut systemd --user vuuut --write
sudo systemctl enable --now vuuut
```

Then open `https://example.com/vuuut/` and create your account.

[Installing on a server](docs/install.md) has every step in full, including the
firewall, a subdomain or subdirectory, several sites on one server, a reverse
proxy, your own certificate, Docker, macOS and Windows services, and
troubleshooting.

Before you invite readers, set up a mail provider under **Settings → Emails**.
The default needs no account, but its mail often lands in spam.

## Updating

1. Take a backup under **Tools → Backup & Migration** and download it.
2. In the `vuuut` folder, run `git pull`.
3. Run `./run.sh upgrade`, or `.\run upgrade` on Windows. It builds the new
   version and restarts the site.

The database is brought up to date at the next start. To return to an older
version, restore the backup you took. For a server, see
[Upgrading](docs/install.md#upgrading). What changed is in the
[changelog](CHANGELOG.md).

## Configuration

A local site needs no configuration. `vuuut setup` writes a
`config.production.json` for a real one. Every key can also be set as an
environment variable that starts with `VUUUT_`, with `__` between levels:

```bash
VUUUT_URL=https://example.com
VUUUT_SERVER__PORT=8080
VUUUT_DATABASE__CLIENT=mysql
```

SQLite suits most sites. MySQL 8 and MariaDB are supported too. Email, payments
and everything else about the site itself are set in the admin.

| Command | What it does |
|---|---|
| `vuuut` | Runs the server |
| `vuuut setup` | Writes the config file: address, HTTPS and port |
| `vuuut doctor` | Checks the config, database, themes, ports, DNS and certificates |
| `vuuut systemd` | Prints a systemd service, or installs it with `--write` |
| `vuuut seed-demo` | Adds example posts |
| `vuuut help` | Lists every command and option |

In a source folder, write `cargo run --release --` in place of `vuuut`. See
[Configuration](docs/configuration.md) for every key and the email providers.

## Themes

Vuuut comes with two free themes: **Wayletter** for newsletters, and
**Wellspring** for magazines. More than 50 others, for stores, clinics,
restaurants, agencies, schools, portfolios and more, are at
[vuuut.com/themes](https://vuuut.com/themes/). Themes made for Ghost work too.

![The homepage of Wayletter, the free newsletter theme](docs/images/wayletter.webp)

[![Vuuut themes by category at vuuut.com/themes](docs/images/themes.webp)](https://vuuut.com/themes/)

A theme is a folder of Handlebars templates, CSS and JavaScript, with no
required build step. Templates can read data from every app:

```handlebars
{{#get "products" limit="4" order="featured" as |items|}}
  {{#foreach items}}
    <a href="{{url}}">{{title}}, {{price}}</a>
  {{/foreach}}
{{/get}}
```

Themes can also bring their own settings, page builder blocks, translations and
demo content. Start with [Theme development](docs/themes/README.md).

## APIs and headless sites

Use Vuuut as the back end for a site made with Next.js, Astro, Nuxt, SvelteKit
or anything else that speaks HTTP. Create a key under **Settings →
Integrations**, then:

```bash
curl "http://localhost:1971/vuuut/api/content/posts/?key=YOUR_KEY&limit=3&include=tags"
```

- The **Content API** reads posts, pages, tags, authors, tiers, newsletters and
  settings.
- The **Admin API** creates and manages content, members and more.
- **Webhooks** tell your other systems when posts, pages, tags or members
  change.

Ghost's client libraries work with both APIs. The apps are made for themes, and
most of their data is not in the Content API yet. See
[Integrations and headless](docs/integrations-and-headless.md).

## Documentation

The full guides are at **[vuuut.com/docs](https://vuuut.com/docs/)**. These are
in this repository:

| Guide | What it covers |
|---|---|
| [Installing on a server](docs/install.md) | Domain, HTTPS, services, several sites, backups, upgrades and troubleshooting |
| [Vuuut inside another website](docs/another-website.md) | Your website stays on its own server; `/blog`, `/store` and `/events` come from Vuuut, with a Cloudflare Worker, nginx, Apache or Caddy |
| [Configuration](docs/configuration.md) | The config file, MySQL, commands and email |
| [Theme development](docs/themes/README.md) | Helpers, app data and app pages |
| [Integrations and headless](docs/integrations-and-headless.md) | The APIs, keys and webhooks |
| [Privacy](docs/privacy.md) | What a site sends to other services |
| [Development](docs/development.md) | How the source is organised, and how to test it |
| [Adding an admin tool](docs/module-pattern.md) | The pattern every tool follows |
| [Roadmap](ROADMAP.md) | What is planned next |

## Getting help

- **How do I…?** Look in the [helpdesk](https://vuuut.com/helpdesk/) and the
  [docs](https://vuuut.com/docs/).
- **Bugs and ideas:** open a
  [GitHub issue](https://github.com/vuuut/vuuut-cms/issues).
- **Security problems:** report them privately, as described in
  [SECURITY.md](SECURITY.md). Please do not open a public issue.

## Contributing

Bug reports, fixes and better documentation are welcome.
[CONTRIBUTING.md](CONTRIBUTING.md) explains how to build Vuuut, run the tests on
SQLite and MySQL, and send a change. Please open an issue before starting on a
new feature. Everyone taking part follows the
[code of conduct](CODE_OF_CONDUCT.md).

## Licence

Copyright (c) 2027 Vuuut. Vuuut is free software under the
[GNU Affero General Public License, version 3](LICENSE) (AGPL-3.0-only). You may
use, change and share it, also for commercial sites. If you run a **changed**
version for other people over a network, you must offer them its source code
under the same licence. Running an unchanged copy asks nothing extra of you.

- Parts made by others, and their licences, are listed in the
  [third-party notices](THIRD-PARTY-NOTICES.md).
- Themes are separate works. Wayletter and Wellspring are under the MIT
  licence; the others are sold under their own terms.
- The name "Vuuut" and the logo are covered by the
  [trademark policy](TRADEMARK.md).
- Vuuut is an independent project. The other product names here belong to their
  owners, who do not endorse it.

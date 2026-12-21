# Vuuut

A publishing platform written in Rust: one program that runs a website, a
newsletter, a membership and a shop, with the admin built in. It runs its own
themes and ordinary Ghost themes, and offers Ghost-compatible Content and
Admin APIs, so Ghost themes, SDKs and integrations work unchanged.

Beyond publishing, the admin includes tools for e-commerce, bookings, events,
courses, forums, jobs, directories, podcasts, portfolios, forms, popups, a
page builder, live chat, a CRM and more. Each one is switched on only when a
site needs it.

- **One binary.** No Node, no separate database server, no reverse proxy
  required: SQLite is built in, and HTTPS certificates are requested and
  renewed automatically. MySQL is optional.
- **Runs on Linux, macOS and Windows.**
- **Open source under the AGPL v3.** See [LICENSE](LICENSE) and
  [third-party notices](THIRD-PARTY-NOTICES.md).

## Quick start

This gets Vuuut running on your own computer, for trying it out or building
a theme. For a real site on a server, see [Installing on a
server](docs/install.md).

> **No Rust needed:** from 7.0.0 a ready-made binary installs with one
> command (`curl -fsSL https://raw.githubusercontent.com/anisulkibria/vuuut/main/install.sh | sh`),
> with Homebrew (`brew install anisulkibria/vuuut/vuuut`) or as a Docker
> image. See [Other ways to install](docs/install.md#other-ways-to-install).
> The steps below build from source.

### 1. Install the tools

Vuuut is built from source with Rust. You need Rust, Git, a C compiler (Rust
uses it to link) and NASM (an assembler used by the AVIF image decoder on
x86 machines).

**Linux** (Debian or Ubuntu; on Fedora use `sudo dnf install gcc git nasm`):

```bash
sudo apt install build-essential git nasm
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**macOS:**

```bash
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Apple Silicon Macs do not need NASM. On an Intel Mac, install it with
`brew install nasm`.

**Windows** (PowerShell):

```powershell
winget install Rustlang.Rustup Git.Git NASM.NASM
winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Open a new terminal afterwards, so the new programs are on the `PATH`.

### 2. Get the code and run it

**Linux and macOS:**

```bash
git clone https://github.com/anisulkibria/rust-ghost.git vuuut
cd vuuut
cargo run
```

**Windows:**

```powershell
git clone https://github.com/anisulkibria/rust-ghost.git vuuut
cd vuuut
cargo run
```

The first build takes several minutes. When it is ready you will see:

```
INFO vuuut: Vuuut ready in 0.6s — http://localhost:1971 (admin at http://localhost:1971/vuuut/)
```

### 3. Create your account

Open **http://localhost:1971/vuuut/** and fill in the setup form. That creates
the owner account and names the site. The site itself is at
**http://localhost:1971**.

To fill the site with demo posts, stop the server (Ctrl+C) and run
`cargo run -- seed-demo`, then `cargo run` again.

### Where your data lives

Everything is in the `content` folder inside the `vuuut` folder, on every
system:

| | |
|---|---|
| `content/data/vuuut-dev.db` | The database: posts, members, settings, everything you typed |
| `content/images/`, `content/media/`, `content/files/` | Uploads |
| `content/themes/` | Installed themes |

Delete `content/data/vuuut-dev.db` to start again with an empty site.

### Running it in the background

`cargo run` stops when you close the terminal. The `run` scripts build an
optimised binary and keep the server running in the background:

| | Linux and macOS | Windows |
|---|---|---|
| Start | `./run.sh start` | `.\run start` |
| Stop | `./run.sh stop` | `.\run stop` |
| Restart after `git pull` | `./run.sh upgrade` | `.\run upgrade` |
| Show the log | `./run.sh log` | `.\run log` |

To start the server with the computer, see [Running as a
service](docs/install.md#running-as-a-service).

## Documentation

| | |
|---|---|
| [Installing on a server](docs/install.md) | A real site with a domain and HTTPS, subdirectories, several sites, running as a service, backups, upgrading, troubleshooting |
| [Configuration](docs/configuration.md) | The config file, MySQL, command-line commands, email |
| [Theme development](docs/themes/README.md) | What Vuuut adds to Ghost themes: helpers, `{{#get}}` resources, tool pages |
| [Integrations and headless](docs/integrations-and-headless.md) | The Content and Admin APIs, keys, webhooks, headless frontends |
| [Development](docs/development.md) | How the code is organised, compatibility notes, running the tests |
| [Adding an admin tool](docs/module-pattern.md) | The pattern every admin tool follows |
| [Privacy](docs/privacy.md) | What a site sends to other services, and what is on by default |

## Getting help

- **Questions:** [GitHub Discussions](https://github.com/anisulkibria/rust-ghost/discussions).
- **Bugs and feature requests:** [GitHub Issues](https://github.com/anisulkibria/rust-ghost/issues).
- **Paid themes from [vuuut.com/themes](https://vuuut.com/themes):** [vuuut.com/helpdesk](https://vuuut.com/helpdesk).
- **Security problems:** privately, as described in [SECURITY.md](SECURITY.md), never in a public issue.

## Contributing

Pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains how
to build, test on SQLite and MySQL, and sign off your commits. Everyone
taking part follows the [code of conduct](CODE_OF_CONDUCT.md). Changes are
listed in the [changelog](CHANGELOG.md), and what's planned is in the
[roadmap](ROADMAP.md).

## Licence

Copyright (c) 2027 Vuuut. Vuuut is free software under the
[GNU Affero General Public License, version 3](LICENSE) (AGPL-3.0-only).
In short: you may use, change and share it, and if you run a **changed**
version for other people over a network, you must offer them its source
code under the same licence. Running an unchanged copy needs nothing extra.

Vuuut began as a Rust port of [Ghost](https://github.com/TryGhost/Ghost),
which is MIT-licensed; Ghost's copyright notice and licence text are kept in
[third-party notices](THIRD-PARTY-NOTICES.md). Vuuut is not affiliated with
the Ghost Foundation.

Themes are separate works with their own licences: Wayletter and Wellspring
are free and open source under the MIT licence; the others are sold under
their own terms. The name "Vuuut" and the logo are not
covered by any of these licences; see the [trademark policy](TRADEMARK.md).

More at [vuuut.com](https://vuuut.com).

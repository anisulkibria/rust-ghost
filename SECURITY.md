# Security policy

## Reporting a vulnerability

**Please don't report security problems in a public issue, discussion or
pull request.** Report them privately in either of these ways:

- **GitHub:** the repository's **Security** tab → **Report a
  vulnerability** (a private advisory only the maintainers can see).
- **Email:** **support@vuuut.com**, with "Security" in the subject line.

Please include:

- what an attacker can do, and what they need first (an account, a role,
  a setting turned on);
- the steps or a request that shows it, against a test site;
- the Vuuut version (`vuuut --version`) and the database (SQLite or MySQL).

Please don't test against sites you don't own, and don't read, change or
delete other people's data while testing.

## What happens next

| | |
|---|---|
| Within **3 working days** | We confirm we have the report. |
| Within **10 working days** | We say whether we accept it, and how serious we think it is. |
| When it is fixed | A release with the fix, a GitHub security advisory, and a line in the changelog. |

We work on the fix in private and agree a disclosure date with you; we
aim to release within 90 days of the report, sooner for serious problems.
We credit reporters in the advisory unless you ask us not to.

## Supported versions

Security fixes go into the **latest minor release** of the current major
version. Older releases don't get fixes; upgrade to the latest release
(see [docs/install.md](docs/install.md#upgrading)).

| Version | Security fixes |
|---|---|
| 7.x, latest minor | Yes |
| Anything older | No |

## Scope

In scope: the `vuuut` server, its admin, its APIs, the bundled free theme
(Wayletter), and the `vuuut-*` crates in this repository.

Out of scope:

- Paid themes from vuuut.com/themes: report those to support@vuuut.com
  too, but they are fixed in the theme, not here.
- Problems that need an Owner or Administrator account to do something an
  Owner is already allowed to do (for example, add code to the site
  header).
- Missing hardening that isn't a vulnerability on its own (for example, a
  header a scanner suggests), unless you can show an attack.
- Denial of service by sending very large amounts of traffic.

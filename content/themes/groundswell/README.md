# Groundswell

A theme for charities, NGOs and foundations. A charity site has to answer a donor's questions in the order they ask them: who you are and who you serve; what would my gift do; does it work; where is it needed now; where does the money go. Groundswell's homepage follows that order, and each section is designed for one of those questions.

- **The gift translator.** Pick an amount and a sentence says what it does: "**৳1,500** buys books and a uniform for one child for a year." A custom amount says how far it goes ("Every ৳500 buys a hot school lunch for 20 children"), and Monthly adds "a month". It sits in a saffron strip under the hero, beside each cause, and on the Donate page. Each cause can have its own list of gifts.
- **Causes with progress.** Each cause shows a goal, the amount raised, the number of donors, the days left and its place. An emergency appeal is marked in rose and can carry the bar at the top of every page. On a phone, a cause keeps a Give dock at the bottom of the screen until the giving panel comes into view.
- **Programmes led by their reach.** On the homepage they form an index like an annual report: each row has the programme, a line about it, and its reach set large ("48,200 children in our schools this year"). Each programme page lists the causes that give to it.
- **Where the money goes.** A split bar shows how every ৳100 is spent, beside your annual reports, audited accounts and evaluations, which come from the Notice board with their files ready to download. The registration number is shown under the bar and in the footer.
- **Stories that lead with a person.** Each story opens with that person's photograph and their own words, then the story, then "Help more people like them".
- **Get involved.** Volunteer, Fundraise and Partner, an optional volunteer sign-up form (Forms), and upcoming events (Events).

## Giving, without a payment system of its own

The Donate button and every gift form go to one of three places:

1. **A payment page** (Design → *Donate url*), such as SSLCommerz, a bKash merchant link or a bank's page. The amount, frequency (`once`/`monthly`) and cause go with it as query parameters.
2. **Portal** (Design → *Portal donations*), when card gifts are set up in Ghost.
3. **The Donate page** (`/donate/`), which keeps the chosen amount and points to the other ways to give: bank transfer, bKash and Nagad, cheque, zakat and tax. Write those in the page itself.

## How content is organised

| Content | How | Fields (Tools → Custom fields, added by the demo) |
|---|---|---|
| A cause | A post tagged `causes`, plus its programme's tag (e.g. `education`) | **Cause:** goal, raised, donors, ends, place, urgent, gifts |
| An emergency appeal | A cause with *urgent* on, also tagged `#appeal` for the bar at the top | |
| A programme | A page tagged `#programme`. Its slug matches the tag its causes carry (page `/education/`, causes tagged `education`) | **Programme:** reach, reach_label, icon, since |
| A story | A post tagged `stories`, plus its programme's tag | **Story:** quote, person, location |
| News | A post tagged `news` | |
| Reports, procurement, jobs | Notice board boards at `/reports/`, `/tenders/` and `/recruitment/` | |

Pages with their own template: **Donate** (`page-donate.hbs`), **Our work** (`page-our-work.hbs`) and **News** (`page-news.hbs`). The `causes` tag page shows every cause as a card.

## Settings

| Setting | What it does |
|---|---|
| Palette | Plum and saffron, Indigo and coral, Forest and sun, Ocean and lime |
| Hero title, image, caption | The homepage's opening. Each sentence of the title starts its own line. |
| Currency | The sign before every amount. ৳, ₹ and Rs group in lakhs (12,00,000). |
| Gifts | `amount \| what it does; …`, up to five, for the gift translator. A cause's own *gifts* field takes their place on that cause. |
| Donate url, Portal donations | Where a gift goes (see above). |
| Impact, impact note | `figure \| label; …`, up to four, for "Last year, because of you". The note links to the reports board. |
| Spending | `label \| share; …`, up to four, adding to 100, for the split bar. |
| Registration | Your registration line, under the split and in the footer. |
| Volunteer form | The name of a form (Tools → Forms) to embed under Get involved. |
| Homepage sections | Show or hide programmes, stories, events and reports. |

## Design system

### Colour tokens

| Token | Plum (default) | Used for, and only for |
|---|---|---|
| `--ink` | `#2A1435` | Text, the hero, the ledger and the footer |
| `--give` | `#F6A81C` | Every Give or Donate action, and the gift strip |
| `--leaf` | `#1F7A50` | Progress bars, reach and impact figures: what has been achieved |
| `--alarm` | `#C42A5B` | Emergencies: the appeal bar, *Emergency*, days running out |
| `--mist` | `#F4F0F7` | Quiet section backgrounds |
| `--line`, `--ink-2`, `--ink-3` | | Rules, secondary text, tertiary text |

Each palette sets the same tokens. Text on `--give` is always `--ink`, never white.

### Type

| Role | Face | Where |
|---|---|---|
| Headings | Petrona: 800 for the hero, 700 elsewhere, tracked −0.02em | The hero, page and section headings, and the titles of causes, stories and posts |
| Figures and interface | Epilogue 600–800 | Impact and reach figures, amounts, buttons, labels, navigation, meta |
| Reading | Source Serif 4 at 400, 19px/1.68 | Article text, ledes, quotes, the gift sentence |

Each sentence of the hero title starts its own line. A heading or body font chosen in Settings → Design (`--gh-font-heading`, `--gh-font-body`) replaces Petrona or Source Serif. All three faces are bundled; the ৳ sign falls back to the system font. On screens 1680px and wider the whole page scales up one step (106%), and from 2200px a second step (119%).

### Shape and space

Radius 8px for images and inputs, 14px for panels and cards, and fully rounded for buttons and chips. The column is 77.5rem wide; sections are spaced 4–6.5rem apart.

### Components

| Component | Partial | Variants and states |
|---|---|---|
| Gift translator | `gift.hbs`, `gift-pick.hbs` | `strip` (homepage) and `panel` (cause, Donate). States: once or monthly, preset or other amount, no amount (asks for one). |
| Progress | `progress.hbs` | Full or `compact`. Shows % funded; *is-met* when the goal is reached; days left turns rose in the last week. |
| Cause | `cause-card.hbs`, `cause-row.hbs` | Card, `wide` (the homepage's featured cause), row. *Goal reached* replaces % funded once a cause is funded. |
| Live appeal | in `home.hbs` | The newest `#appeal` post on the hero photo, with its progress (hidden on phones, where the appeal bar shows it) |
| Programme index | in `home.hbs` | Ruled rows: photo, programme and description, the reach figure |
| Story and post | `post-card.hbs` | |
| Page head | `page-head.hbs` | Breadcrumbs, heading, lede |
| Appeal bar | `appeal.hbs` | Can be dismissed (remembered on the device); hidden on the appeal's own page |

### Accessibility

- Every amount is a real radio button in a fieldset with a legend. The sentence is a polite live region, so screen readers hear what a gift does as it changes.
- Gift forms work without JavaScript: they submit to the payment page or to `/donate/`.
- Progress bars use `role="progressbar"` with values. Days left is text, not colour alone.
- A focus ring on every control, in ink on light grounds and saffron on dark. There is a skip link, the menu closes on Escape, and sub-menus open by keyboard.
- Contrast: ink on white, ink on saffron and white on plum all pass WCAG AA for body text.
- Reduced motion is respected. Print styles drop the header, strip, panels and footer.

## Templates

| Screen | Template |
|---|---|
| Homepage | `home.hbs` |
| Cause, story, news | `post.hbs` (by tag) |
| Programme, other pages | `page.hbs` |
| Donate, Our work, News | `page-donate.hbs`, `page-our-work.hbs`, `page-news.hbs` |
| Reports, procurement, jobs | `notices/index.hbs`, `notices/notice.hbs` |
| Tag, author, index, error | `tag.hbs`, `author.hbs`, `index.hbs`, `error.hbs` |

## Demo

**Tools → Dummy content → Groundswell** loads Kheya Foundation, a fictional charity working on Bangladesh's river islands, wetlands and coast:

- six programmes;
- six causes, one of them an emergency cyclone appeal;
- four stories and five news posts;
- the Donate, About, Volunteer, Fundraise, Partners and Contact pages, and menus;
- the field groups, and the theme settings (hero photo and caption, impact figures, registration).

It also loads two samples:

- `notices-ngo`: reports and publications, procurement and careers, with their files;
- `events-ngo`: a charity run, relief-packing days, a report launch, a donor open day and mangrove planting.

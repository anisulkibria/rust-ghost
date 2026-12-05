# Limewash

A quiet, tactile theme for interior design studios on Vuuut: a portfolio of before-and-after transformations, with a lead-generation system built in.

It is designed like the studio's own stationery and mood board rather than a template:
- a letterhead header, with the wordmark centred and the menu set in small capitals
- a hero that is a mood board: the featured project's before/after in an arch, a pinned detail photo, its materials as paint-shop sample chips, a faint floor plan, and a figure caption
- the founder's signature, and a signed note from the studio
- an editorial project index: hover a title to show the room in an arch
- a material library of paint chips built from every project's materials, ordered by how often the studio uses them
- commissions with fees, the brief on letterhead stationery, and client letters signed by hand

Colours are a warm alabaster ground with clay accents. Type is Italiana, Cormorant italic, Albert Sans, and a signature script (Mrs Saint Delafield) used only for names.


## The lead system

Each tool does one job, and every lead reaches **Tools → CRM** through its automatic sync:

| Visitor is… | What they get | Tool |
|---|---|---|
| Browsing | Projects with **before/after sliders**, rooms as filters, materials as swatches | Portfolio |
| Curious | A 60-second **style quiz** whose result is carried into the brief | theme script |
| Ready | A **multi-step project brief**: project type, rooms, style, budget, timeline, location, contact | Forms (`Project brief`) |
| A talker | A **free 20-minute discovery call**, or an in-home or virtual consultation with a chosen designer | Booking |
| Leaving | An exit-intent **style guide** offer | Popups |
| Asking about one project | The portfolio's own enquiry form, plus "Start your project" on every case study (it prefills the project name) | Portfolio |

### How the brief works

The brief is an ordinary Tools → Forms form, so responses, notifications and the CRM all work as usual. The theme only changes how it looks:
- Each multiple-choice question becomes its own step, and single-answer questions advance by themselves.
- Contact details are the last step, and a progress bar shows how far along the visitor is.
- A question whose label contains "style" is prefilled from the quiz result.

The homepage looks the form up by the name **Project brief**.

## Portfolio conventions

- **Before & after:** put a project in a category whose slug is `before-after`. Its cover is the "after" and its **last gallery photo** the "before". Other projects simply show their cover.
- **Materials:** list them in the project's **Tools** field, e.g. `Limewash, White oak, Unlacquered brass`. The theme shows them as coloured swatches; common materials have their own colour.
- **Homepage hero:** the first **featured** project.

## Settings

Palette (Clay / Olive / Charcoal), hero heading and text, founder note (signed by the first team member), brief form name, booking address, discovery-call slug, phone, address, studio hours, and toggles for the quiz and journal.

## Demo

`demo/limewash-demo.json` installs **Atelier Vale**, an Austin studio, through the `interior-studio` tool sample:
- six projects (four of them transformations), room categories, four services with fees, a team of four, press and testimonials
- the "Project brief" form and the exit-intent popup
- a free discovery call, in-home and virtual consultations, and a material library visit
- journal posts and the menus

Install it from Tools → Demo content, or run `vuuut seed-theme-demo --theme limewash`.

Fonts: Italiana, Cormorant Garamond, Albert Sans and Mrs Saint Delafield (SIL OFL), self-hosted.

## Homepage as a page-builder layout

`builder/limewash-homepage.json` is the homepage as a page-builder layout, matching the theme's design. To use it, go to Tools → Page builder → Import a layout; it becomes a draft page. **Limewash must be the active theme**, because the live sections are its Theme blocks.

- **Editable as native widgets:** headings (write `Before, |and after.` to put the words after `|` in italic clay; the editor shows the `|`, the page shows the italics), paragraphs, buttons, the founder's note, the five process steps, the brief's copy, client letters and the journal.
- **Live sections are Theme blocks:** the builder's *Theme block* widget draws a template from this theme's `builder/` folder on the server, with the site's live content. They look the same in the editor as on the page, and new projects appear without editing the layout:

| Block | What it draws | Photos you can replace in the builder |
|---|---|---|
| `lw-mood-board` | the hero: featured project's before/after in an arch, detail photo, paint chips, figure caption | Photo = after, Second photo = before, Third photo = small detail |
| `lw-signature` | the founder's signature under the hero copy | Photo = the small portrait |
| `lw-founder`, `lw-founder-sign` | the founder's portrait, and the signature under the note | Photo = the arched portrait (`lw-founder`) |
| `lw-rooms`, `lw-works` | Selected work: the room filter and the work index from Portfolio → Projects, filtered by project category (put both in one section) | — one per project: change the project's cover in Portfolio → Projects |
| `lw-transformations` | before & after cards | — the project's cover (after) and last gallery photo (before) |
| `lw-library` | the material library | — |
| `lw-commissions` | services with fees | — |
| `lw-brief-person` | the designer who reads the brief | Photo = the designer's portrait |

**Changing a photo:** select the Theme block, open its Content tab and set *Photo* (and *Second*/*Third photo* where the table lists them). An empty field keeps the live photo from your content — the featured project or the first team member (Portfolio → Team) — so editing those also changes the page.

- **Interactions** (sliders, room filter, hover preview, quiz, brief wizard) come from Limewash's own script on the published page. The editor shows each section as it first appears.
- **One step after importing:** select the form widget in the brief section and choose your "Project brief" form. Until then, visitors see a note and a "Book a free call" button.

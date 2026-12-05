# Whereas

A considered, editorial theme for law firms on Vuuut. Clients book a consultation with the lawyer of their choice. Urgent matters such as arrests have their own line, conflict checks are built into booking, fees are set out in writing, and the site carries the disclaimers a firm needs.

The design treats the page as a legal document. The hero is a sheet of pleading paper: numbered lines, a double rule, and a case caption ("In the matter of *You* — and — *The problem*") with a live docket number. Section marks (§) number the homepage. A partner's portrait is labelled "Exhibit A", and the booking confirmation is a formal *Notice of Consultation*.

## What it does for a firm

- **Book in a minute.** The hero has a "What's it about? / With" bar that opens the chosen consultation's live calendar with the lawyer preselected. Lawyers who don't handle that matter are hidden from the list.
- **Arrests and urgent matters.** A dark "Say nothing. Call us." band covers three rights and shows the **live next free defense consultation**, read from the booking picker. The 24-hour number appears in the top bar, footer and mobile action bar.
- **Conflict checks and confidentiality.** The demo consultations ask who else is involved, and every booking screen says to keep confidential details for the meeting and that booking does not create an attorney–client relationship.
- **Fees in writing.** Flat fee, contingency (no win, no fee) and hourly models, followed by a ledger of every consultation and its fee taken from the booking tool.
- **Results** with the "prior results do not guarantee" notice, **testimony**, **four promises**, office hours with Open now, languages and accessibility, and a FAQ.
- **The disclaimer** (attorney advertising, no attorney–client relationship) is a theme setting, shown in the footer.
- Accessible: a skip link, visible focus, reduced-motion support and print styles for the notice.

## Content it reads

| Where | What |
|---|---|
| Tools → Booking | practice areas, consultations, lawyers and hours (`{{#get "service_categories"}}`, `"services"`, `"booking_staff"`) |
| Page `results` | each H3 is an outcome, and the paragraph after it the description; shown as a ledger |
| Page `reviews` | each `<blockquote>` is a testimonial; put the attribution in **bold** at the end |
| Page `questions` | each H3 becomes an expandable question |
| Posts | the "Notes" row |

Category tints set the icons: `red` = criminal (marked "Same day"), `pink` = family, `green` = estates, `blue` = business, `amber` = employment, `teal` = injury, `purple` = immigration, `slate` = general.

## Settings

Palette (Oxblood / Navy / Forest), booking address, urgent consultation slug, office and 24-hour phones, opening hours (`Mon 08:30-18:00; …`), address, map link, year founded (for the seal), languages, hero heading/text/image, hero figures (empty by default; use real, verifiable numbers), disclaimer, and a journal toggle.

## Demo

`demo/whereas-demo.json` installs **Halloran & Vey** through the `booking-legal` tool sample: five lawyers, eleven consultations with conflict-check questions, and two weeks of bookings. It also adds four notes, the results/reviews/questions/privacy pages and the menus. Install it from Tools → Dummy content, or run `vuuut seed-theme-demo --theme whereas`. The demo's results and reviews are fictional.

Fonts: Libre Caslon Display and Text, Schibsted Grotesk and IBM Plex Mono (SIL OFL), self-hosted.

## Homepage as a page-builder layout

`builder/whereas-homepage.json` is the same homepage as a page-builder layout. To use it, go to Tools → Page builder → Import a layout; it becomes a draft page.

- Headings, text, buttons, stats, the fee models, results, promises, testimony, the FAQ and the notes are native widgets, so they can be edited without code.
- The hero exhibit, booking bar, practice areas, fee ledger and lawyers are **Theme block** widgets (`builder/wr-*.hbs`). The server draws them from your booking data.
- Click one to see its settings. "Content comes from" links to the source (Booking → Services or Booking → Staff). "Show these" picks exactly which items appear, in order; for example, the hero's lead lawyer. "How many" changes the count. The hero also has a Photo field.
- The next defense consultation is read from the booking picker.
- Write a heading as `What it costs, |in writing.` to set everything after the `|` in oxblood italics.
- The seal's text (firm name, year) and the office address are in HTML widgets; edit them there.

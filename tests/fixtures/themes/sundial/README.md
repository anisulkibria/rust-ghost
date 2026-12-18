# Sundial

An events theme for Vuuut's **Tools → Events**. Time is the interface:

- **Featured hero.** Up to three featured events (or the next event) as full-bleed photographic slides: glass chips, date, time, place and price, live countdown tiles and one-tap tickets. Slide cards with progress bars switch between them, and hovering or focusing pauses it. Beside them, *Today* shows what's on now or what's next. A faint sundial arc with the sun placed at the venue's time of day is the brand's mark.
- **Date rail.** Frosted along the hero's base: the next fourteen days as big condensed numerals, with a tick in each calendar's colour for every event. Hover or focus a day for its events, or pick it to jump there in the agenda.
- **No layout shift.** Everything the script fills in has its space reserved, so the hero doesn't jump while loading (measured CLS ≤ 0.023 from 500 to 1920px).
- **Agenda by day.** One row per session: date, time, calendar, place, price and how many places are left. Calendar filters work without a reload.
- **Event pages built to convert.** The ticket panel stays beside the details on desktop. On phones, a bar with the price and the main action stays at the bottom until the form is on screen. Sessions of a series are a swipeable strip, and add-to-calendar covers Google, Apple and Outlook.
- **A real ticket.** The attendee's confirmation page is a ticket with a perforated stub and their reference, ready to show at the door.
- **Footer.** The hero's night panel again: a band for adding the programme to your calendar (and email, when members are on), the programme by calendar, your pages, the next three events and the site's name set large.
- **Subscribe once.** Every "Add to my calendar" button opens one sheet with Google, Apple and Outlook links and a copyable feed address, for the whole programme or for one calendar.

Marigold only ever means *today* or *now*, and violet means something you can do. Calendar tints are the only other colours. There are light and dark schemes, and a single variable font, Bricolage Grotesque (weight, width and optical size), is bundled.

## Templates

| Screen | Template |
|---|---|
| What's on, a calendar, the archive | `events/index.hbs` |
| One event and its sign-up | `events/event.hbs` |
| A venue | `events/venue.hbs` |
| An attendee's registration | `events/registration.hbs` |
| Homepage | `home.hbs` (uses `{{#get "events"}}` and `{{#get "event_calendars"}}`) |

Vuuut's search, filters, month grid and sign-up form are its own markup (`toolbar`, `month_grid`, `forms.register`), restyled here so that filters keep their state and the server keeps checking every sign-up.

Gotcha: inside an event, write `{{./date}}`, not `{{date}}`. `date` is also a Ghost helper and wins over the field.

## Settings

| Setting | What it does |
|---|---|
| `events_address` | Where Tools → Events lives (default `/events/`) |
| `hero_heading` / `hero_text` | The homepage headline and line under it |
| `venue_line` | Your address, shown in the footer |
| `color_scheme` | Light, Dark or the reader's device |
| `use_site_accent` | Use the site's accent colour for buttons |
| `show_journal` | Show the latest posts on the homepage |

## Demo content

`demo/sundial-demo.json` loads the Events sample programme (ten events in four calendars and three venues), plus five journal posts, About, Visit and refunds pages, and the menu. Install it from **Tools → Dummy content → Theme demo content**, or with `vuuut seed-theme-demo --theme sundial`. All of it can be removed again from the same screen.

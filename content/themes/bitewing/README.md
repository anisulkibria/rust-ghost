# Bitewing

A calm, warm theme for dental practices on Vuuut. Patients can book with the dentist of their choice, get same-day urgent care, see honest prices and plan their visit, and nervous patients get extra reassurance.

## What it does for a practice

- **Booking in a minute.** All five booking screens (`booking/*.hbs`) restyle Vuuut's booking tool: services by category, one service with its picker, a dentist's profile, the patient's appointment card, and rescheduling. On phones the booking form comes straight after the key facts.
- **Urgent care that's easy to find.** A coral band and a hero card show the live *next free urgent appointment*, read from the booking picker (`/book/<slug>/picker/`). There is advice on when to go to the ER instead, plus the phone number and what to do out of hours. Urgent services (red category tint) get a coral booking panel.
- **Open now.** The top bar says "Open now · until 7 pm" or "Closed · opens tomorrow 8 am" in the practice's time zone. The footer and the Visit block list the week's hours with today highlighted.
- **Honest prices.** A price list built from the booking services, with insurance plans and payment options beside it.
- **Nervous patients.** The Comfort Menu (stop signal, headphones, numbing gel, sedation…) and a link to the video-chat service.
- **Dentists.** Portraits in a crown-shaped frame, each linking to that dentist's hours and services. Their service links preselect them in the picker.
- **The appointment card.** The confirmation page looks like a paper appointment card. It has calendar links, a "Before your visit" checklist and directions.
- **Mobile action bar.** Call · In pain · Book a visit, always in reach.
- Accessible: a skip link, visible focus, reduced-motion support and print styles for the appointment card.

## Content it reads

| Where | What |
|---|---|
| Tools → Booking | services, categories, dentists, hours (`{{#get "services"}}`, `"service_categories"`, `"booking_staff"`) |
| Page `reviews` | each `<blockquote>` is a review card; put the name in **bold** at the end |
| Page `questions` | each H3 becomes an expandable question |
| Posts | the "Advice worth reading" row |

Category tints set the icons and colours: `red` = urgent, `amber` = children, `pink` = cosmetic, `purple` = video, anything else = tooth.

## Settings

Palette (Spruce / Harbour / Plum), booking address, urgent service slug, phone, after-hours note, opening hours (`Mon 08:00-17:00; Tue 08:00-19:00; …`), address, map link, access notes, insurance plans, hero heading/text/image, and toggles for the Comfort Menu and journal.

## Demo

`demo/bitewing-demo.json` installs the **Alder Street dental practice** through the `booking-dental` tool sample, plus advice posts, the reviews/questions/new-patients/privacy pages and menus. Install it from Tools → Dummy content, or run `vuuut seed-theme-demo --theme bitewing`.

Fonts: Young Serif and Hanken Grotesk (SIL OFL), self-hosted.

## Homepage as a page-builder layout

`builder/bitewing-homepage.json` is the same homepage as a page-builder layout. To use it, go to Tools → Page builder → Import a layout; it becomes a draft page.

- Text, buttons, stats, reviews, the FAQ and the journal are native widgets, so they can be edited without touching code.
- The hero picture, the appointment bar, "What brings you in?", the price list and the dentists are **Theme block** widgets (`builder/bw-*.hbs`). The server draws them from your booking data, so prices and people never go out of date.
- Click one of these blocks to see its settings. "Content comes from" names the source and links straight to it, for example Booking → Services. "Show these" picks exactly which items appear, in your order (for example, which dentists). "How many" changes the count. The hero block also has a Photo field.
- The next urgent appointment is read from the booking picker, as in the theme.
- Write a heading as `Honest prices, |up front` to put everything after the `|` in the accent colour.

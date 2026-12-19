# Events for themes

Tools → Event Management publishes events at `/events/` (the
address can be changed in its Settings). Every page renders inside your
theme's `default.hbs` using the tool's own markup and stylesheet. To take a
screen over, add the template, and to show events anywhere else, use
`{{#get "events"}}`.

## Templates

| Template | Page | Data |
|---|---|---|
| `events/index.hbs` | `/events/`, `/events/past/`, `/events/calendar/{slug}/` | `events`, `sessions`, `months`, `featured`, `view`, `past`, `calendar`, `heading`, `toolbar`, `month_grid` |
| `events/event.hbs` | `/events/{slug}/` (`?at=` for one session of a series) | `events`, `event`, `forms.register`, `forms.json_ld`, `error` |
| `events/venue.hbs` | `/events/venue/{slug}/` | `events`, `venue`, `sessions` |
| `events/registration.hbs` | `/events/r/{token}/` — an attendee's own page | `events`, `registration`, `forms.cancel`, `forms.pay`, `flash` |

`toolbar`, `month_grid` and everything under `forms` are ready-made HTML:
output them with triple braces (`{{{forms.register}}}`). They carry the
checks the server relies on (the session, the decoy field, the fill-time
stamp), so a theme should not rebuild them. Load the tool's stylesheet with
`<link rel="stylesheet" href="{{events.style_url}}">` if you use them.

### `events`

`title`, `intro`, `url`, `month_url`, `past_url` (null when the archive is
off), `feed_url` (the `.ics` subscribe feed), `timezone`, `style_url`,
`script_url`, and `calendars` — each `name`, `slug`, `tint`, `url`,
`feed_url`.

### A session (`sessions[]`, `featured[]`, `months[].sessions[]`, `event`)

A repeating event appears once per session.

- `title`, `slug`, `url` (this session), `event_url`, `summary`,
  `feature_image`
- `start`, `end` (RFC 3339), `timestamp`, `date` (`YYYY-MM-DD`), `day`,
  `month`, `month_long`, `year`, `weekday`, `weekday_short`, `time`,
  `end_time`, `when` ("Sat 5 Dec 2026 · 7 pm – 9:30 pm"), `all_day`,
  `timezone`
- `recurring`, `repeats` ("Every week on Tue, Thu")
- `status`, `cancelled`, `postponed`, `featured`
- `mode` (`in_person` | `online` | `hybrid`), `online`, `in_person`,
  `location`, `venue` (`name`, `address`, `city`, `country`, `map_url`,
  `website`, `latitude`, `longitude`, `directions_url`, and `map` — a map of
  the venue from Tools → Maps when it has coordinates: `{{{venue.map}}}`), `calendar` (`name`, `slug`, `tint`, `url`), `tint`
- `registration` (`rsvp` | `tickets` | `external` | `none`), `register_url`,
  `external`, `price_label`, `free`, `tickets[]` (`name`, `description`,
  `price`, `price_cents`, `on_sale`)
- `capacity`, `going`, `places_left` (null when unlimited), `sold_out`,
  `waitlist`, `open`, `closed_reason`
- `organizer.name`, `ics_url`

`event` on the event page adds `description_html` (output with triple
braces), `sessions[]` for a series (`when`, `url`, `current`,
`places_left`), `google_url`, `outlook_url`, `show_going`, `cancel_reason`.

### `registration`

`ref`, `status`, `status_label`, `heading`, `lede`, `new`, `event`,
`event_url`, `image`, `when`, `timezone`, `day`, `month`, `weekday`,
`where`, `online_url` (only once confirmed), `what` ("2 × Standard"),
`quantity`, `name`, `email`, `total`, `paid`, `can_pay`, `checked_in`,
`ics_url`, `google_url`, `can_cancel`, `cancel_hours`, `events_url`.

## `{{#get}}`

```handlebars
{{#get "events" limit="3" filter="featured:true"}}
  {{#foreach events}}<a href="{{url}}">{{day}} {{month}} — {{title}}</a>{{/foreach}}
{{/get}}

{{#get "events" filter="calendar.slug:workshops" limit="6"}}…{{/get}}
{{#get "event_calendars"}}{{#foreach event_calendars}}<a href="{{url}}">{{name}} ({{count}})</a>{{/foreach}}{{/get}}
```

`events` returns upcoming sessions, soonest first, in the shape above.
Nothing is returned while the events page is switched off. Events in a
staff-only calendar, unlisted events and drafts never appear.

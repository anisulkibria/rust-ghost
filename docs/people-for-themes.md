# Team & People in themes

Tools → Team & People (`/vuuut/people/`, migration 0080) keeps one profile per
person. The profile is shared by every app the person is in:

- Booking staff
- Real Estate agents
- Podcast hosts and guests
- the Portfolio team
- Institute staff

## The `people` resource

```handlebars
{{#get "people" limit="12"}}
  {{#foreach people}}
    <figure class="person">
      {{#if photo}}<img src="{{photo}}" alt="">{{else}}<span class="initials">{{initials}}</span>{{/if}}
      <figcaption><b>{{name}}</b> {{title}}</figcaption>
      {{{bio_html}}}
      {{#foreach links}}<a href="{{url}}">{{label}}</a>{{/foreach}}
    </figure>
  {{/foreach}}
{{/get}}
```

Each person has these fields:

| Field | What |
| --- | --- |
| `name`, `title`, `slug` | As set in Team & People. |
| `photo` | Null when there is no photo; use `initials` instead. |
| `bio`, `bio_html` | `bio_html` is escaped text in `<p>` paragraphs, safe to print with `{{{ }}}`. |
| `website` | Null when empty. |
| `links` | A list of `url` and `label` pairs. The label is the site's name, e.g. "LinkedIn". |
| `apps`, `app_labels` | The apps the person is in, e.g. `booking`, `ims`. |

To list one app's people, filter on `apps`, e.g. `filter="apps:booking"`.

Only people with status *Shown* are listed. Email and phone are never
included, because Booking promises staff that theirs stay off the site.

## The apps' own resources are unchanged

These resources keep working as before, with the same fields:

- `booking_staff`
- `agents`
- `podcast_people`
- `team_members`
- `ims_staff`

The app tables keep a copy of the profile, and every profile save refreshes
it. Use the app resources when you want the app's own fields, such as an
agent's phone and licence or a teacher's department. Use `people` for a
"meet the team" block that spans apps.

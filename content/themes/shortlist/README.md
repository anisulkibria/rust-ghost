# Shortlist

A job board theme for Vuuut's **Tools → Jobs**. Looking for work is shortlisting:

- **A shortlist that remembers.** Every job card and job page has a save button. Saved jobs stay in the visitor's browser (shared between tabs, never sent anywhere) and open in a side drawer from the header, with the count always visible.
- **Salary first.** Every card leads with the pay, and a job page opens its facts card on the salary.
- **A homepage that is the board.** A live count of open roles and companies, one search box with popular searches, and a forest panel of real featured jobs fanned out like cards on a desk. Then categories, featured and new jobs, a remote band, companies hiring now, how posting works for employers, and career notes.
- **Job pages built for applying.** A sticky facts card (salary, type, place, level, deadline, apply, share), a company card, skills and benefits, Vuuut's application form with CV upload, similar jobs, and on phones an apply bar that stays at the bottom until the form is on screen.
- **Company pages** coloured by each company's own mark, with its open roles.

Forest green is for doing things, lilac marks what's featured or saved, and mint marks remote. There are light and dark schemes, and a single variable font, Schibsted Grotesk, is bundled.

## Templates

| Screen | Template |
|---|---|
| The board, a category, a search | `jobs/index.hbs` |
| A job and its application | `jobs/job.hbs` |
| All companies | `jobs/companies.hbs` |
| A company | `jobs/company.hbs` |
| Post a job (numbered sections, toggles, live preview of the job card) | `jobs/post.hbs` |
| Job alerts (with an example alert email) | `jobs/alerts.hbs` |
| An alert's confirm, unsubscribe or expired-link page | `jobs/alert.hbs` |
| Homepage | `home.hbs` (uses `{{#get "jobs"}}`, `{{#get "job_categories"}}` and `{{#get "companies"}}`) |

Vuuut hands the templates its own forms as HTML (`forms.search`, `forms.alert`, `forms.apply`, `forms.post`, `forms.token`), so filters keep their state and every submission is checked on the server. Shortlist lays them out and restyles them.

Templates keep the `vj` class on `<main>`: Vuuut's `jobs.js` (CV drop zone, share, filters that search as they change) looks for it. Its `jobs.css` loads after the theme, so overrides are written `.vj.sl-vj …`.

### `{{#get}}` resources

- `jobs`: jobs visitors can see today, newest first; `order="featured"` puts featured first. Filter with NQL, e.g. `filter="workplace:remote"`, `filter="featured:true"`, `filter="category.slug:design"`, `filter="company.slug:lumen-health"`. Fields: `title`, `url`, `company.name`/`logo`/`initials`/`hue`, `category`, `tint`, `location`, `workplace`, `types`, `salary`, `salary_short`, `level`, `featured`, `new`, `filled`, `posted`, `skills`, `benefits`.
- `job_categories`: with `count` and `url`; `order="count"` puts the busiest first.
- `companies`: active companies with `open_jobs`, `logo` or `initials` and `hue`; `order="open"` puts the ones hiring most first.

Use `as |list pagination|` to get the total, as the homepage's live count does.

## Settings

| Setting | What it does |
|---|---|
| `jobs_address` | Where Tools → Jobs lives (default `/jobs/`) |
| `hero_heading` / `hero_text` | The homepage headline and the line under it |
| `popular_searches` | Searches offered under the search box, separated by commas |
| `color_scheme` | Light, Dark or the reader's device |
| `use_site_accent` | Use the site's accent colour for buttons |
| `show_journal` | Show career notes (posts tagged `journal`) on the homepage |

## Demo content

`demo/shortlist-demo.json` loads the Jobs sample board (fourteen jobs from six companies in six categories, with applications), five career notes, About and For employers pages, and the menu. Install it from **Tools → Dummy content → Theme demo content**, or with `vuuut seed-theme-demo --theme shortlist`. All of it can be removed again from the same screen.

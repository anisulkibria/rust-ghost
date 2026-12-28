# Theme homepages as page-builder layouts

Each theme that ships a page-builder version of its homepage has it at
`content/themes/<theme>/builder/<theme>-homepage.json`. People import it with
Tools → Page builder → Import a layout; it becomes a draft page. A theme's demo
can bring it too: `"builder_home": "<theme>-homepage.json"` in the manifest
makes a page "Home" with it, the homepage while that theme is active, and
removing the demo gives the theme's own homepage back (see
`crates/vuuut-admin-ui/src/demos/theme_files.rs`). Nudge, Autograph and
Pegboard do this.

This folder holds the scripts that write those files. Write a script here for a
new theme too; don't edit the JSON by hand.

```sh
python3 tools/builder-layouts/whereas.py                 # writes content/themes/whereas/builder/whereas-homepage.json
sh tools/builder-layouts/themesite.sh whereas 2001       # scratch site: demo content, theme active, layout imported; prints its URL
```

`lib.py` holds the widget helpers (`heading`, `text`, `button`, `posts`,
`block`, `raw`, `section`, `col`, `inner`, …) and the CSS tools (`prefix_css`,
`soften`). `roofing.py` holds the words `stormline.py` uses.
`snapshots/` holds rendered theme homepages that some scripts lift markup from.
`shot.sh` and `cmp.py` take screenshots and put them side by side.

## The rules

Every layout must meet all of these. They come from what editors asked for.

### 1. It looks like the theme's homepage

Compare the theme's own homepage with the imported layout side by side, all the
way down (`shot.sh` both, then `cmp.py a.png b.png out`). Accent words, tags and
dates on cards, card images, bullets and section order should all match. Fix
every difference you find before handing it over.

### 2. Static content is native widgets

Headings, paragraphs, buttons, stats, reviews, FAQs, pricing tables and forms
are native widgets, so they can be edited on the canvas and in the sidebar.
The theme's look goes on through the widget's CSS-class field (for example
`bwb-h2 bwt`). Write accent words as `Honest prices, |up front`. The Heading
widget draws everything after the `|` as `<em>` on the server, so the editor
shows it too; give `.vb-h em` the theme's accent style in the adapter CSS.

### 3. Dynamic content is a Theme block, and every one can be chosen

Content that comes from a tool (Booking services and staff, Portfolio projects
and services, team members, testimonials, …) is a **Theme block**:
`block('bw-prices')` draws `content/themes/<theme>/builder/bw-prices.hbs` on
the server. It then shows in the editor (which runs no scripts) and on the
site alike. Don't fill sections from a script that fetches JSON.

Each `builder/*.hbs` block must:

- open with a comment the editor reads:
  ```hbs
  {{!-- Page-builder block: the dentists, each linking to their booking page.
       Pick: booking_staff
       Edit: Booking → Staff: photo, name and title. --}}
  ```
  The first line becomes the block's description. `Edit:` lines show in the
  sidebar's "Content comes from" box next to a link to the admin screen.
  `Pick:` names the resource the "Show these" picker chooses from. Leave it
  out when the first `{{#get}}` in the block is the right one.
- use `{{#get "resource" …}}` for its items, so "Show these" (exact items, in
  order) and "How many" work. The get helper applies them when the root
  `block.of` matches the resource. The resource must be one that
  `builder.rs::theme_items` lists; add it there and in `block_source` if not.
- honour the photo fields where it shows a photo: `block.image`
  (`image_2`, `image_3`, `alt`), falling back to the content's own photo.
  Wrap the template in `{{#with this as |rt|}}…{{/with}}` and read
  `rt.block.image` — never `@root.block.image`: gscan reports `@root` as an
  unknown global (GS120). `rt.` also reaches other root data (`rt.portfolio`)
  from inside `{{#get}}`/`{{#foreach}}`, where `../` counts the wrong levels.
- use nested `{{#if}}`, not `{{else if}}`.
- make the words the block draws itself (a button, a form's questions, a label)
  editable. Add a line for each to the opening comment:
  ```hbs
       Word: send | Button | Send message
  ```
  (key, name of the field, the theme's own word) and read it as
  `{{#if rt.block.words.send}}{{rt.block.words.send}}{{else}}{{t "Send message"}}{{/if}}`.
  The sidebar shows one field per line under "Text". A word is only offered
  when the template reads it. When the theme's homepage and the block share a
  partial, pass the words in (`{{> "form" w_send=rt.block.words.send}}`) and
  keep the theme's word as the `{{else}}`; inside `{{#foreach}}` in the partial
  it is `../w_send`.

### 4. HTML widgets only for what widgets can't draw

Never use an HTML widget for something a native widget can be. Editors
reported every one of these as "HTML instead of an edit option":

| Piece | Use |
| --- | --- |
| section label / eyebrow (`Selected work`, `§ 1 Practice areas`) | `heading(label, 'p', 'eyebrow …t')`; for a two-part label put the second part after `|` and style `.vb-h em` (Whereas uses `order:-1` to draw `§ 1` first) |
| step numbers, roman numerals, big decorative words | `heading(n, 'p', 'step-n …t')` |
| a button pair or a text link (`Begin your project` + `Find your style →`) | `button(label, href, cls, label2=…, href2=…)`; adapter CSS styles the second `.vb-btn + .vb-btn` as the link |
| a short tick list, a note with a link, an ER warning | `text('<ul><li>…</li></ul>', cls)`; icons come from `li::before` in the adapter CSS (the text widget drops attributes and SVG) |
| a form | `form_block(..., form_name='Project brief')` when the theme demo creates a named form, so it shows on import |

What stays HTML: drawn or interactive pieces, and designed cards whose layout
widgets can't express, such as calculators, sliders, the thermostat, the
diagnosis console, roof layers, comparison tables, the comfort menu and maps.

Interactive or drawn pieces (calculators, sliders, dials, before/after, maps,
diagrams) can be HTML widgets (`raw(...)`). Their words, links and photos are
still edited from the sidebar and by double-clicking on the canvas, because
the editor reads them out of the code. To keep that working:

- put the real words in the markup. Never leave a container empty for a script
  to fill (`<ul data-hours-list></ul>`); the editor shows it blank and nobody
  can edit it. Write the rows out (see `hours_li` in `whereas.py`).
- a value that really is live (the next free appointment) gets readable
  stand-in text, not "Looking…".
- a photo a script swaps (hover previews, quiz rounds) starts with its first
  photo in `src`, in the HTML widget and in `builder/*.hbs` blocks alike. See
  `lw-works.hbs`, which draws the first project into the preview.
- anything that relies on a script for words, such as numbering, counting or
  merging duplicates, shows unfinished in the editor. Draw it on the server
  where you can.
- no `<script>` inside content HTML widgets. Behaviour lives in the design
  section's JS.

### 5. It works whichever theme is active

A layout needs its theme **installed**, never **active**.

- The design section carries the theme's stylesheet (`prefix_css(theme_css(...))`) and script (skipped when the theme's own script is on the page). Every layout uses `design(...)`; don't rely on the active theme's CSS.
- For an exact copy use `scoped_design(...)` with `scope_css(theme_css(T), used_classes(...), prefix)` instead (Pegboard, Autograph, Nudge). It keeps only the rules the page needs, holds them inside `.vb-page`, and leaves the active theme's header and footer alone. It also keeps the theme's `prefers-reduced-motion` rule.
- Theme blocks are drawn with the theme that owns them (`themes::theme_with_block` + `themes::compiled`), and `write()` stamps each one with `theme`. If that theme isn't installed, the editor says "The “x” theme should be installed".
- Don't link `/assets/…` and don't use `{{asset}}` in blocks: `/assets/` always serves the *active* theme's files. Use full image URLs or `@custom` settings, which are read per theme, so they work while inactive.
- Check it: activate another theme (Source) and open the layout and the editor.

### 6. The sidebar's settings must work

Don't pin in the design CSS what the widget's own settings control: columns,
gap, image ratio, "read more", show/hide of tags and dates, fonts and colours.
Set those in the widget's settings instead (`posts(..., show_tags=True,
ratio='4/3')`); `write()` turns card ratios into the widget's `ratio`. The
builder's widget rules are anchored on the page root id, so panel settings beat
class-based theme CSS. Don't weaken them.

### 7. Builder limits

- one level of `inner` rows; anything deeper is dropped without a warning.
- column `w` is 1–12.
- the text widget keeps no attributes, and the heading widget escapes HTML.
- icon names come from `crates/vuuut-core/src/builder/icons.rs`.
- the active theme's page wrapper leaks its colours and heading styles into
  `.vb-page`; reset them in the adapter CSS.

### 8. Exact, and still editable

- Leave `pt` and `pb` of a section unset and put the theme's own spacing in the
  adapter CSS as the fallback: `padding:var(--vb-pt,120px) … var(--vb-pb,120px)`.
  The panel then still wins.
- Set `stack` to `never` and write the theme's own breakpoints in the adapters.
- Uneven columns: choose the nearest `w` pair, then set the exact widths on
  `.vb-row[style*="minmax(0,7fr) minmax(0,8fr)"]`. They apply until someone
  changes the columns.
- The editor's canvas has the class `.vb-editing` and runs no scripts. Show
  there what a script reveals (`[data-in]`, a hidden Copy button), and give
  parts with `pointer-events:none` their clicks back.
- Compare by position, not by eye: the same word must have the same place, size
  and color on the theme's homepage and on the imported page, at 1440, 1100,
  900, 768 and 390 pixels.

## Checklist for a new layout

1. Write `<theme>.py` here (copy the closest existing one) and its
   `builder/*.hbs` blocks in the theme, each with the header comment.
2. `python3 <theme>.py`, then `sh themesite.sh <theme> <port>`.
3. Compare it with the theme homepage, and again with scripts off
   (`--blink-settings=scriptEnabled=false`). Scripts-off is what the editor
   shows. Nothing may be blank.
4. Open the layout in the editor (`node editor-shot.mjs PORT POST_ID /tmp/x "text to click" …`
   clicks sections and prints the sidebar). Click each Theme block and check that "Show
   these" lists real items and that the source link opens the right screen.
   Click each HTML widget and check that its words are in the sidebar.
5. Update the theme's README (blocks, what each one reads, photo fields).
6. A running dev server only loads new `builder/*.hbs` files when it restarts
   or the theme is activated again. Say so when you hand it over.

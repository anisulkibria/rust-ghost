# Sorrel

A seasonal recipe theme for Vuuut, built on **Tools → Custom fields**.

A recipe is an ordinary post tagged **Recipes**. Its times, servings,
difficulty, ingredients and method are custom fields, so the theme can:

- draw each card's **time dial**, diet stamps and difficulty pips;
- **filter** a page of recipes by time, diet, difficulty and course;
- pick what is **in season** for the homepage band;
- scale ingredient quantities with the **servings scaler**, tick them off
  (remembered on the device), and step through the method in **cook mode**,
  which keeps the screen awake;
- **print** just the recipe, and publish Recipe structured data for search.

## Setting it up

1. Activate Sorrel, then open **Tools → Custom fields**. Sorrel asks for two
   field groups (from `demo/custom-fields.json`): **Recipe**, shown on posts tagged
   `recipes`, and **Page header**, on pages. Click **Add them**.
2. Write a post, tag it **Recipes**, and the Recipe panel appears in the
   editor's settings column.

Or install the demo from **Tools → Dummy content → Theme demo content**: it
adds the field groups, sixteen recipes with their fields filled in, a journal
post, an About page and the menus, all removable in one click.

## Fields the theme reads

| Key | Type | Used for |
|---|---|---|
| `prep_time`, `cook_time` | Number (min) | Facts strip, time dial, "Under 30 min" |
| `servings` | Number | Facts, the scaler's starting point |
| `difficulty` | Choice: Easy, Medium, Hard | Pips, "Easy" filter |
| `course` | Choice | Card kicker, course filters |
| `season` | Choice | The In season band |
| `cuisine` | Text | Kicker |
| `ingredients` | List | One per line, quantity first; a line ending in `:` is a sub-heading |
| `method` | List | One step per line; cook mode |
| `vegetarian`, `vegan`, `gluten_free` | Switch | Stamps, diet filters, structured data |
| `accent` | Colour | Tints the card and the page |
| `cooks_note` | Paragraph | The pinned note |
| `pairing` | Text | "Pour with" |

On pages, `kicker` and `standfirst` fill the big page header.

In any template: `{{fields.cook_time}}`, `{{#if fields.vegan}}…{{/if}}`,
`{{#foreach fields.method}}{{this}}{{/foreach}}`.

Fonts: Gloock, Newsreader and Martian Mono (Google Fonts, SIL OFL).

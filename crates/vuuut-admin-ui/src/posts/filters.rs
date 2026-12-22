//! The filter on the posts and pages lists, worked by picking rather than
//! typing — Ghost's own control, field for field.
//!
//! A filter still *is* an NQL string in the address, so a filtered list can be
//! linked, saved as a view and read by the same query as before. What changed
//! is that nobody has to know that: the string is read into the five fields
//! Ghost offers (type, featured, access, author, tag), each shown as a chip,
//! and every choice on screen is an ordinary link to the list with that choice
//! made. No script is needed to filter; `publishing-workflows.js` only adds
//! the option search, the keyboard and saving a view.
//!
//! Anything in a filter the five fields cannot express — an old saved view, a
//! hand-written link — is kept and shown as a "Custom" chip that can be
//! removed. Dropping it would show a different list from the one asked for.

use super::ListState;
use crate::{esc, svg};
use vuuut_nql::{Cmp, Cond, Expr, NqlValue};

const POST_TYPES: &[(&str, &str)] = &[
    ("draft", "Draft posts"),
    ("published", "Published posts"),
    ("sent", "Email only posts"),
    ("scheduled", "Scheduled posts"),
];
const PAGE_TYPES: &[(&str, &str)] =
    &[("draft", "Draft pages"), ("published", "Published pages"), ("scheduled", "Scheduled pages")];
/// "Paid" covers posts for every paid member and posts for chosen tiers.
const ACCESS: &[(&str, &str)] = &[("public", "Public"), ("members", "Members-only"), ("paid", "Paid members-only")];

/// A filter, read into the fields the chips show.
#[derive(Debug, Clone, Default)]
pub struct PostFilters {
    pub types: Vec<String>,
    pub featured: Option<bool>,
    pub access: Option<String>,
    pub author: Option<String>,
    pub tag: Option<String>,
    /// Conditions none of the fields can express, kept as they came.
    pub rest: Vec<Expr>,
}

/// A saved view: its id, its name and the filter it holds.
pub type SavedView = (String, String, String);

fn cond(key: &str, value: NqlValue) -> Expr {
    Expr::Cond(Cond { key: key.into(), cmp: Cmp::Eq, value })
}

fn text(value: &NqlValue) -> Option<String> {
    match value {
        NqlValue::Str(s) => Some(s.clone()),
        // a slug like `2024`, typed without quotes
        NqlValue::Num(n) => Some(n.to_string()),
        _ => None,
    }
}

impl PostFilters {
    pub fn from_expr(expr: Option<Expr>, is_page: bool) -> Self {
        let mut out = Self::default();
        if let Some(expr) = expr {
            out.read(expr, is_page);
        }
        out
    }

    /// The same reading of a stored filter. `None` when it does not parse.
    pub fn from_text(nql: &str, is_page: bool) -> Option<Self> {
        vuuut_nql::parse(nql).ok().map(|expr| Self::from_expr(Some(expr), is_page))
    }

    fn read(&mut self, expr: Expr, is_page: bool) {
        match expr {
            Expr::And(parts) => parts.into_iter().for_each(|part| self.read(part, is_page)),
            Expr::Cond(c) if self.take(&c, is_page) => {}
            other => self.rest.push(other),
        }
    }

    /// Put one condition into its field, if it has one and it is still free.
    fn take(&mut self, c: &Cond, is_page: bool) -> bool {
        if c.cmp != Cmp::Eq {
            return false;
        }
        let list: Vec<String> = match &c.value {
            NqlValue::List(items) => items.iter().filter_map(text).collect(),
            one => text(one).into_iter().collect(),
        };
        match c.key.as_str() {
            "status" if self.types.is_empty() && !list.is_empty() => {
                let known = types(is_page);
                if !list.iter().all(|s| known.iter().any(|(key, _)| key == s)) {
                    return false;
                }
                self.types = known.iter().map(|(key, _)| key.to_string()).filter(|key| list.contains(key)).collect();
                true
            }
            "featured" if self.featured.is_none() => match c.value {
                NqlValue::Bool(on) => {
                    self.featured = Some(on);
                    true
                }
                _ => false,
            },
            "visibility" if self.access.is_none() => {
                let access = match list.iter().map(String::as_str).collect::<Vec<_>>()[..] {
                    ["public"] => "public",
                    ["members"] => "members",
                    ["paid", "tiers"] | ["tiers", "paid"] => "paid",
                    _ => return false,
                };
                self.access = Some(access.into());
                true
            }
            "author" | "authors" | "authors.slug" if self.author.is_none() && list.len() == 1 => {
                self.author = list.into_iter().next();
                true
            }
            "tag" | "tags" | "tags.slug" if self.tag.is_none() && list.len() == 1 => {
                self.tag = list.into_iter().next();
                true
            }
            _ => false,
        }
    }

    pub fn to_expr(&self) -> Option<Expr> {
        let word = |s: &str| NqlValue::Str(s.into());
        let mut parts = Vec::new();
        match &self.types[..] {
            [] => {}
            [one] => parts.push(cond("status", word(one))),
            many => parts.push(cond("status", NqlValue::List(many.iter().map(|s| word(s)).collect()))),
        }
        if let Some(on) = self.featured {
            parts.push(cond("featured", NqlValue::Bool(on)));
        }
        if let Some(access) = &self.access {
            parts.push(cond(
                "visibility",
                match access.as_str() {
                    "paid" => NqlValue::List(vec![word("paid"), word("tiers")]),
                    other => word(other),
                },
            ));
        }
        if let Some(author) = &self.author {
            parts.push(cond("authors", word(author)));
        }
        if let Some(tag) = &self.tag {
            parts.push(cond("tag", word(tag)));
        }
        parts.extend(self.rest.iter().cloned());
        match parts.len() {
            0 | 1 => parts.pop(),
            _ => Some(Expr::And(parts)),
        }
    }

    /// The filter as it travels in the address. Empty when nothing is set.
    pub fn to_nql(&self) -> String {
        self.to_expr().map(|e| e.to_string()).unwrap_or_default()
    }

    /// This filter with one thing changed.
    fn with(&self, change: impl FnOnce(&mut Self)) -> Self {
        let mut next = self.clone();
        change(&mut next);
        next
    }
}

fn types(is_page: bool) -> &'static [(&'static str, &'static str)] {
    if is_page {
        PAGE_TYPES
    } else {
        POST_TYPES
    }
}

/// Everything the filter controls draw from.
pub struct FilterUi<'a> {
    pub base: &'a str,
    pub is_page: bool,
    pub filters: &'a PostFilters,
    /// The rest of the view, which every link here carries along.
    pub state: ListState<'a>,
    /// (slug, name). `None` when this viewer only ever sees their own posts,
    /// where filtering by author has nothing to offer.
    pub authors: Option<&'a [(String, String)]>,
    pub tags: &'a [(String, String)],
    pub views: &'a [SavedView],
}

impl FilterUi<'_> {
    fn url(&self, filters: &PostFilters) -> String {
        ListState { nql: &filters.to_nql(), ..self.state }.url(self.base, 1)
    }

    /// One choice in a popover.
    fn option(&self, label: &str, title: &str, on: bool, url: &str) -> String {
        format!(
            r#"<a class="menu-item{cls}" href="{url}" title="{title}" data-filter-option{current}><span class="ck">{check}</span><span class="nqo-label">{label}</span></a>"#,
            cls = if on { " on" } else { "" },
            title = esc(title),
            current = if on { r#" aria-current="true""# } else { "" },
            check = if on { svg("check") } else { String::new() },
            label = esc(label),
        )
    }

    /// A post's type. More than one can be picked, so choosing one that is on
    /// takes it off again. The status tabs would cut across this field — on
    /// "Drafts", filtering for published posts could only ever find nothing —
    /// so picking a type goes back to the "All" tab.
    fn type_options(&self) -> String {
        types(self.is_page)
            .iter()
            .map(|(key, label)| {
                let on = self.filters.types.iter().any(|t| t == key);
                let next = self.filters.with(|f| {
                    let was = std::mem::take(&mut f.types);
                    f.types = types(self.is_page)
                        .iter()
                        .map(|(k, _)| k.to_string())
                        .filter(|k| was.contains(k) != (k == key))
                        .collect();
                });
                let url = ListState { filter: "all", nql: &next.to_nql(), ..self.state }.url(self.base, 1);
                self.option(label, label, on, &url)
            })
            .collect()
    }

    fn access_options(&self) -> String {
        ACCESS
            .iter()
            .map(|(key, label)| {
                let next = self.filters.with(|f| f.access = Some(key.to_string()));
                self.option(label, label, self.filters.access.as_deref() == Some(key), &self.url(&next))
            })
            .collect()
    }

    /// Authors or tags: as many as the site has, so with a box to search them.
    fn searchable(
        &self,
        what: &str,
        list: &[(String, String)],
        active: Option<&str>,
        set: impl Fn(&mut PostFilters, String),
    ) -> String {
        let options: String = list
            .iter()
            .map(|(slug, name)| {
                let next = self.filters.with(|f| set(f, slug.clone()));
                self.option(name, slug, active == Some(slug), &self.url(&next))
            })
            .collect();
        format!(
            r#"<div class="nqo-search">{search}<input type="search" placeholder="Search {what}" aria-label="Search {what}" autocomplete="off" data-filter-search></div>
<div class="nqo-list">{options}<p class="nqo-none"{hidden}>No {what} found.</p></div>"#,
            search = svg("search"),
            hidden = if list.is_empty() { "" } else { " hidden" },
        )
    }

    fn author_options(&self) -> String {
        self.searchable("authors", self.authors.unwrap_or_default(), self.filters.author.as_deref(), |f, slug| {
            f.author = Some(slug)
        })
    }

    fn tag_options(&self) -> String {
        self.searchable("tags", self.tags, self.filters.tag.as_deref(), |f, slug| f.tag = Some(slug))
    }

    /// The "Filter" button: every field not in use yet.
    /// Picking a field swaps the list for its options, which is CSS over
    /// nested `<details>` rather than script.
    fn add_menu(&self) -> String {
        let f = self.filters;
        let field = |icon: &str, label: &str, options: String| {
            format!(
                r#"<details class="nqo-field"><summary class="menu-item"><span class="nqo-ic">{icon}</span><span class="nqo-back">{chev}</span><span class="nqo-label">{label}</span><span class="nqo-go">{chev}</span></summary><div class="nqo-panel">{options}</div></details>"#,
                icon = svg(icon),
                chev = svg("chevron"),
            )
        };
        let mut fields = String::new();
        if f.types.is_empty() {
            let (icon, label) = if self.is_page { ("pages", "Page type") } else { ("posts", "Post type") };
            fields.push_str(&field(icon, label, format!(r#"<div class="nqo-list">{}</div>"#, self.type_options())));
        }
        if f.featured.is_none() {
            fields.push_str(&format!(
                r#"<a class="menu-item" href="{url}"><span class="nqo-ic">{star}</span><span class="nqo-label">Featured</span></a>"#,
                url = self.url(&f.with(|f| f.featured = Some(true))),
                star = svg("star"),
            ));
        }
        if f.access.is_none() {
            fields.push_str(&field(
                "lock",
                "Access",
                format!(r#"<div class="nqo-list">{}</div>"#, self.access_options()),
            ));
        }
        if f.author.is_none() && self.authors.is_some() {
            fields.push_str(&field("person", "Author", self.author_options()));
        }
        if f.tag.is_none() {
            fields.push_str(&field("tags", "Tag", self.tag_options()));
        }
        if fields.is_empty() {
            return String::new();
        }
        let started = !f.to_nql().is_empty();
        format!(
            r#"<details class="sort-menu add-filter{small}" data-menu data-add-filter>
<summary title="{hint} (F)"{aria}>{icon}{text}</summary>
<div class="pop">{fields}</div>
</details>"#,
            small = if started { " small" } else { "" },
            hint = if started { "Add filter" } else { "Filter" },
            aria = if started { r#" aria-label="Add filter""# } else { "" },
            icon = svg(if started { "add" } else { "filter" }),
            text = if started { "" } else { "Filter" },
        )
    }

    /// What the list is showing, as one filter. A status tab is part of it: a
    /// view saved from "Drafts" has to come back as drafts.
    fn showing(&self) -> PostFilters {
        let tab = self.state.filter;
        self.filters.with(|f| {
            if tab != "all" && (f.types.is_empty() || f.types.iter().any(|t| t == tab)) {
                f.types = vec![tab.to_string()];
            }
        })
    }

    /// The view whose filter is the one showing now, however it was spelled
    /// when it was saved.
    pub fn active_view(&self) -> Option<&SavedView> {
        let now = self.showing().to_nql();
        // A bare status tab is that tab, not the view someone saved of it.
        if self.filters.to_nql().is_empty() {
            return None;
        }
        self.views
            .iter()
            .find(|(_, _, nql)| PostFilters::from_text(nql, self.is_page).is_some_and(|f| f.to_nql() == now))
    }

    /// The saved views as tabs, to follow the status ones. `counts` runs
    /// alongside `views`.
    pub fn view_tabs(&self, counts: &[i64]) -> String {
        if self.views.is_empty() {
            return String::new();
        }
        let active = self.active_view().map(|(id, _, _)| id);
        let tabs: String = self
            .views
            .iter()
            .zip(counts)
            .map(|((id, name, nql), count)| {
                let on = active == Some(id);
                format!(
                    r#"<a class="seg seg-view{cls}" href="{url}" title="{name}"{current}><span class="seg-name">{name}</span><span class="seg-count">{count}</span></a>"#,
                    cls = if on { " on" } else { "" },
                    url = ListState { filter: "all", nql, ..self.state }.url(self.base, 1),
                    name = esc(name),
                    current = if on { r#" aria-current="page""# } else { "" },
                )
            })
            .collect();
        format!(r#"<span class="seg-split" aria-hidden="true"></span>{tabs}"#)
    }

    /// `icon name | operator | value | ×`
    fn chip(&self, key: &str, icon: &str, name: &str, operator: &str, value: &str, without: &PostFilters) -> String {
        format!(
            r#"<div class="nq-chip" data-chip="{key}"><span class="nq-name">{icon}{name}</span>{operator}{value}<a class="nq-x" href="{url}" aria-label="Remove the {what} filter" title="Remove">{close}</a></div>"#,
            icon = svg(icon),
            url = self.url(without),
            what = esc(key),
            close = svg("close"),
        )
    }

    fn popover(&self, class: &str, label: &str, value: &str, options: &str) -> String {
        format!(
            r#"<details class="sort-menu {class}" data-menu><summary><span class="sr-only">{label}: </span><span class="nq-text">{value}</span></summary><div class="pop">{options}</div></details>"#,
            value = esc(value),
        )
    }

    /// The button beside the search box, while there is no filter.
    pub fn toolbar_button(&self) -> String {
        if self.filters.to_nql().is_empty() {
            self.add_menu()
        } else {
            String::new()
        }
    }

    /// The row of chips, once there is one.
    pub fn row(&self) -> String {
        let f = self.filters;
        let nql = f.to_nql();
        if nql.is_empty() {
            return String::new();
        }
        let is = r#"<span class="nq-op">is</span>"#;
        let mut chips = String::new();
        if !f.types.is_empty() {
            let value = match &f.types[..] {
                [one] => types(self.is_page).iter().find(|(key, _)| key == one).map_or("", |(_, l)| *l).to_string(),
                many => format!("{} selected", many.len()),
            };
            let (icon, name) = if self.is_page { ("pages", "Page type") } else { ("posts", "Post type") };
            let options = format!(r#"<div class="nqo-list">{}</div>"#, self.type_options());
            chips.push_str(&self.chip(
                "type",
                icon,
                name,
                r#"<span class="nq-op">is any of</span>"#,
                // `data-keep-open`: picking several means the list stays up
                &self.popover("nq-value", name, &value, &options).replacen("data-menu", "data-menu data-keep-open", 1),
                &f.with(|f| f.types.clear()),
            ));
        }
        if let Some(on) = f.featured {
            let options: String = [(true, "is"), (false, "is not")]
                .iter()
                .map(|(want, label)| {
                    self.option(label, label, on == *want, &self.url(&f.with(|f| f.featured = Some(*want))))
                })
                .collect();
            chips.push_str(&self.chip(
                "featured",
                "star",
                if self.is_page { "Page" } else { "Post" },
                &self.popover(
                    "nq-value nq-oper",
                    "Operator",
                    if on { "is" } else { "is not" },
                    &format!(r#"<div class="nqo-list">{options}</div>"#),
                ),
                r#"<span class="nq-static">Featured</span>"#,
                &f.with(|f| f.featured = None),
            ));
        }
        if let Some(access) = &f.access {
            let value = ACCESS.iter().find(|(key, _)| key == access).map_or("", |(_, label)| *label);
            let options = format!(r#"<div class="nqo-list">{}</div>"#, self.access_options());
            chips.push_str(&self.chip(
                "access",
                "lock",
                "Access",
                is,
                &self.popover("nq-value", "Access", value, &options),
                &f.with(|f| f.access = None),
            ));
        }
        // A slug nobody has any more — a deleted tag in a saved view — still
        // gets its chip: it is the reason the list is empty.
        let name_of = |list: &[(String, String)], slug: &str| {
            list.iter().find(|(s, _)| s == slug).map_or_else(|| format!("Unknown ({slug})"), |(_, name)| name.clone())
        };
        if let Some(author) = &f.author {
            let value = match self.authors {
                Some(list) => self.popover("nq-value", "Author", &name_of(list, author), &self.author_options()),
                None => format!(r#"<span class="nq-static">{}</span>"#, esc(author)),
            };
            chips.push_str(&self.chip("author", "person", "Author", is, &value, &f.with(|f| f.author = None)));
        }
        if let Some(tag) = &f.tag {
            let value = self.popover("nq-value", "Tag", &name_of(self.tags, tag), &self.tag_options());
            chips.push_str(&self.chip("tag", "tags", "Tag", is, &value, &f.with(|f| f.tag = None)));
        }
        for (i, expr) in f.rest.iter().enumerate() {
            let raw = esc(&expr.to_string());
            chips.push_str(&self.chip(
                "custom",
                "tune",
                "Custom",
                "",
                &format!(r#"<span class="nq-static code" title="{raw}">{raw}</span>"#),
                &f.with(|f| {
                    f.rest.remove(i);
                }),
            ));
        }
        format!(
            r#"<div class="filter-row" role="group" aria-label="Active filters">{chips}{add}<div class="nq-end"><a class="btn text small" href="{clear}">Clear</a>{save}</div></div>"#,
            add = self.add_menu(),
            clear = self.url(&PostFilters::default()),
            save = self.save_view(&self.showing().to_nql()),
        )
    }

    /// Name this filter, or rename or delete the view it already is.
    fn save_view(&self, nql: &str) -> String {
        let active = self.active_view();
        let (id, name) = active.map_or(("", ""), |(id, name, _)| (id.as_str(), name.as_str()));
        let taken: Vec<&str> =
            self.views.iter().filter(|(other, _, _)| other != id).map(|(_, name, _)| name.as_str()).collect();
        format!(
            r#"<details class="sort-menu save-view" data-menu data-save-view data-resource="{resource}" data-view-filter="{nql}" data-id="{id}" data-name="{name}" data-taken="{taken}">
<summary>{label}</summary>
<div class="pop"><form data-no-boost>
<label class="field"><input name="name" value="{name}" placeholder=" " maxlength="100" autocomplete="off"><span>Name this view</span></label>
<p class="sv-error" role="alert" hidden></p>
<div class="fm-actions">{delete}<button class="btn small" type="submit">{submit}</button></div>
</form></div></details>"#,
            resource = if self.is_page { "pages" } else { "posts" },
            nql = esc(nql),
            id = esc(id),
            name = esc(name),
            taken = esc(&serde_json::json!(taken).to_string()),
            label = if active.is_some() { "Edit view" } else { "Save view" },
            submit = if active.is_some() { "Save" } else { "Save view" },
            delete = if active.is_some() {
                r#"<button class="btn text small danger" type="button" data-delete-view>Delete</button>"#
            } else {
                ""
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    /// Draw the controls for a filter: (toolbar button, chip row).
    fn draw(nql: &str, tab: &str, views: &[SavedView], own_only: bool) -> (String, String) {
        let filters = if nql.is_empty() { PostFilters::default() } else { PostFilters::from_text(nql, false).unwrap() };
        let authors = pairs(&[("jane", "Jane <b>")]);
        let tags = pairs(&[("news", "News"), ("2024", "2024")]);
        let ui = FilterUi {
            base: "/vuuut/posts/",
            is_page: false,
            filters: &filters,
            state: ListState { filter: tab, sort: "oldest", nql: "", search: "needle" },
            authors: (!own_only).then_some(&authors[..]),
            tags: &tags,
            views,
        };
        (ui.toolbar_button(), ui.row())
    }

    #[test]
    fn ghosts_own_filters_are_read_into_fields_and_written_back() {
        for nql in [
            "status:draft",
            "status:[draft,published]+featured:true+visibility:[paid,tiers]+authors:jane+tag:news",
            "featured:false",
            "visibility:members",
            "tag:'2024'",
        ] {
            let f = PostFilters::from_text(nql, false).unwrap();
            assert!(f.rest.is_empty(), "{nql}: {f:?}");
            assert_eq!(f.to_nql(), nql);
        }
        // the spellings people type settle on one, a bare number slug included
        assert_eq!(PostFilters::from_text("tags:news", false).unwrap().to_nql(), "tag:news");
        assert_eq!(PostFilters::from_text("tag:2024", false).unwrap().to_nql(), "tag:'2024'");
        assert_eq!(
            PostFilters::from_text("status:[published,draft]", false).unwrap().to_nql(),
            "status:[draft,published]"
        );
    }

    /// What the fields cannot say is kept word for word, or a saved view
    /// would quietly start listing different posts.
    #[test]
    fn anything_else_is_kept_as_custom() {
        for nql in [
            "tag:-news",
            "tag:[news,ideas]",
            "visibility:paid",
            "title:~'hello there'",
            "status:draft,featured:true",
            "primary_tag:null",
        ] {
            let f = PostFilters::from_text(nql, false).unwrap();
            assert_eq!(f.rest.len(), 1, "{nql}: {f:?}");
            assert_eq!(f.to_nql(), nql);
        }
        let mixed = PostFilters::from_text("(tag:a,tag:b)+featured:true+tag:a+tag:b", false).unwrap();
        assert_eq!(mixed.to_nql(), "featured:true+tag:a+(tag:a,tag:b)+tag:b");
        // pages are never "email only"
        assert_eq!(PostFilters::from_text("status:sent", true).unwrap().rest.len(), 1);

        let (_, row) = draw("tag:-news+featured:true", "all", &[], false);
        assert!(row.contains(r#"data-chip="custom""#) && row.contains("tag:-news"), "{row}");
    }

    #[test]
    fn with_no_filter_there_is_a_button_and_no_row() {
        let (button, row) = draw("", "all", &[], false);
        assert!(row.is_empty(), "{row}");
        for field in ["Post type", "Featured", "Access", "Author", "Tag"] {
            assert!(button.contains(&format!(r#"<span class="nqo-label">{field}</span>"#)), "{field}: {button}");
        }
        assert!(!button.contains(r#"name="nql""#), "nothing to type into: {button}");
        assert!(button.contains("Jane &lt;b&gt;"), "{button}");
        // each choice keeps the rest of the view
        assert!(button.contains("sort=oldest&amp;nql=tag%3Anews&amp;search=needle"), "{button}");

        // someone who only sees their own posts has no use for "Author"
        let (button, _) = draw("", "all", &[], true);
        assert!(!button.contains(">Author<") && !button.contains("Jane"), "{button}");
    }

    #[test]
    fn a_filter_in_use_is_a_chip_and_leaves_the_add_menu() {
        let (button, row) = draw("status:[draft,published]+tag:news", "draft", &[], false);
        assert!(button.is_empty(), "the button moves into the row: {button}");
        assert!(row.contains("2 selected") && row.contains("is any of"), "{row}");
        assert!(row.contains(r#"<span class="nq-text">News</span>"#), "{row}");
        assert_eq!(row.matches(r#"data-chip=""#).count(), 2, "{row}");
        // adding offers only what is left
        let add = &row[row.find("data-add-filter").unwrap()..];
        assert!(add.contains(">Access<") && !add.contains(">Tag<") && !add.contains(">Post type<"), "{add}");
        // taking one type off keeps the other, and leaves the Drafts tab
        assert!(row.contains("filter=all&amp;sort=oldest&amp;nql=status%3Apublished%2Btag%3Anews"), "{row}");
        // the tag's × leaves the types alone
        assert!(row.contains("filter=draft&amp;sort=oldest&amp;nql=status%3A%5Bdraft%2Cpublished%5D&amp;"), "{row}");
        // clearing keeps the tab, order and search
        assert!(row.contains(r#"href="/vuuut/posts/?filter=draft&amp;sort=oldest&amp;search=needle&amp;page=1">Clear"#));
    }

    #[test]
    fn a_tag_that_is_gone_still_shows_its_chip() {
        let (_, row) = draw("tag:gone", "all", &[], false);
        assert!(row.contains("Unknown (gone)"), "{row}");
    }

    #[test]
    fn a_saved_view_is_recognised_however_it_was_spelled() {
        let views = vec![
            ("id1".into(), "Front page".into(), "featured:true+status:published".into()),
            ("id2".into(), "Broken".into(), "((".into()),
        ];
        let (button, _) = draw("", "all", &views, false);
        assert!(!button.contains("Front page"), "views are tabs, not menu entries: {button}");

        let (_, row) = draw("status:published+featured:true", "all", &views, false);
        assert!(row.contains("Edit view") && row.contains(r#"data-id="id1""#), "{row}");
        assert!(row.contains("data-delete-view"), "{row}");

        let (_, row) = draw("featured:true", "all", &views, false);
        assert!(row.contains("Save view") && row.contains(r#"data-id="""#), "{row}");
        assert!(!row.contains("data-delete-view"), "{row}");
    }
    #[test]
    fn saved_views_are_tabs_and_a_status_tab_is_part_of_what_is_saved() {
        let tags = pairs(&[("news", "News")]);
        let views = vec![("id1".to_string(), "News <drafts>".to_string(), "status:draft+tag:news".to_string())];
        let ui = |filters, tab| FilterUi {
            base: "/vuuut/posts/",
            is_page: false,
            filters,
            state: ListState { filter: tab, sort: "newest", nql: "", search: "" },
            authors: None,
            tags: &tags,
            views: &views,
        };
        let none = PostFilters::default();
        let tabs = ui(&none, "all").view_tabs(&[7]);
        assert!(tabs.contains("News &lt;drafts&gt;") && tabs.contains(r#"<span class="seg-count">7</span>"#), "{tabs}");
        assert!(tabs.contains("filter=all&amp;sort=newest&amp;nql=status%3Adraft%2Btag%3Anews"), "{tabs}");
        assert!(!tabs.contains("seg-view on"), "{tabs}");

        // the Drafts tab narrowed to News is that same view
        let news = PostFilters::from_text("tag:news", false).unwrap();
        assert!(ui(&news, "draft").view_tabs(&[7]).contains("seg-view on"));
        assert!(ui(&news, "all").active_view().is_none());
        assert!(ui(&news, "published").row().contains(r#"data-view-filter="status:published+tag:news""#));
        // and a plain status tab is never mistaken for a view
        assert!(ui(&none, "draft").active_view().is_none());
    }
}

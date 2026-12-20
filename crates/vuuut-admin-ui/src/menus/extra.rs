//! Tools → Navigations & Menus → Extra menus: menus beyond the primary and
//! secondary ones — a footer's "Company" and "Legal" columns, say.
//!
//! All of them are stored in one setting, `navigation_extra`, as
//! `[{name, slug, items}]` (see [`vuuut_core::menus::nav`]); `items` has the
//! primary menu's shape, so sub-items and CSS classes work the same. They
//! are the same in every language for now.
//!
//! A theme draws one with `{{navigation type="<slug>"}}` (through its own
//! `navigation` partial, which also gets `menu` = the slug) or walks
//! `@site.menus.[<slug>]`; the page builder's Nav menu widget takes the
//! slug in its "Extra menu" field.
//!
//! The page is one form, like the Menus tab: rows edit in place with the
//! same buttons and script, every menu posts on save. Rows post as
//! `x{n}_label` … for menu `n`; names and slugs as repeated `m_name` /
//! `m_slug`, one per menu, in order.

use crate::menus::navigation::{apply_row_action, fix_depths, items_from_array, nav_clean, nav_list_html, NavItem};
use crate::*;
use vuuut_core::menus::nav::{self as navmenus, ExtraMenu, MAX_EXTRA};

const PATH: &str = "/vuuut/navigations/extra/";

/// One menu on the form.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct ExtraDraft {
    pub(crate) name: String,
    pub(crate) slug: String,
    pub(crate) items: Vec<NavItem>,
}

/// The posted form.
#[derive(Debug, Default)]
pub(crate) struct ExtraForm {
    pub(crate) menus: Vec<ExtraDraft>,
    pub(crate) action: String,
}

impl ExtraForm {
    pub(crate) fn parse(body: &str) -> Self {
        let mut names = Vec::new();
        let mut slugs = Vec::new();
        // menu → (labels, urls, classes, depths)
        let mut rows: Vec<[Vec<String>; 4]> = vec![Default::default(); MAX_EXTRA];
        let mut action = String::new();
        for (key, value) in form_urlencoded::parse(body.as_bytes()) {
            let v = value.into_owned();
            match key.as_ref() {
                "action" => action = v,
                "m_name" => names.push(v),
                "m_slug" => slugs.push(v),
                key => {
                    let Some(rest) = key.strip_prefix('x') else { continue };
                    let Some((n, col)) = rest.split_once('_') else { continue };
                    let Some(n) = n.parse::<usize>().ok().filter(|n| *n < MAX_EXTRA) else { continue };
                    let col = match col {
                        "label" => 0,
                        "url" => 1,
                        "class" => 2,
                        "depth" => 3,
                        _ => continue,
                    };
                    rows[n][col].push(v);
                }
            }
        }
        let count = names.len().min(MAX_EXTRA);
        let menus = (0..count)
            .map(|n| {
                let [labels, urls, classes, depths] = &rows[n];
                let mut items: Vec<NavItem> = (0..labels.len().max(urls.len()))
                    .map(|i| NavItem {
                        label: labels.get(i).cloned().unwrap_or_default(),
                        url: urls.get(i).cloned().unwrap_or_default(),
                        class: classes.get(i).cloned().unwrap_or_default(),
                        depth: depths.get(i).and_then(|d| d.trim().parse().ok()).unwrap_or(0),
                    })
                    .collect();
                fix_depths(&mut items);
                ExtraDraft { name: names[n].clone(), slug: slugs.get(n).cloned().unwrap_or_default(), items }
            })
            .collect();
        ExtraForm { menus, action }
    }

    /// Apply a button press. `false` for save (and no action at all, which
    /// is Enter in a field or the toolbar button).
    pub(crate) fn apply(&mut self, action: &str) -> bool {
        if action == "save" || action.is_empty() {
            return false;
        }
        if action == "newmenu" {
            if self.menus.len() < MAX_EXTRA {
                let n = self.menus.len() + 1;
                self.menus.push(ExtraDraft {
                    name: if n == 1 { "Footer links".into() } else { format!("Menu {n}") },
                    items: vec![NavItem::default()],
                    ..Default::default()
                });
            }
            return true;
        }
        if let Some(n) = action.strip_prefix("delmenu-").and_then(|n| n.parse::<usize>().ok()) {
            if n < self.menus.len() {
                self.menus.remove(n);
            }
            return true;
        }
        // `{verb}-x{n}` or `{verb}-x{n}-{i}`.
        let Some((verb, rest)) = action.split_once('-') else { return true };
        let mut parts = rest.splitn(2, '-');
        let Some(n) = parts.next().and_then(|k| k.strip_prefix('x')).and_then(|n| n.parse::<usize>().ok()) else {
            return true;
        };
        let idx = parts.next().and_then(|i| i.parse::<usize>().ok());
        if let Some(menu) = self.menus.get_mut(n) {
            apply_row_action(&mut menu.items, verb, idx);
        }
        true
    }

    /// What is stored: names bounded, every slug valid and unique (a blank
    /// one is made from the name), rows cleaned as the primary menu's are.
    pub(crate) fn to_menus(&self) -> Vec<ExtraMenu> {
        let mut out: Vec<ExtraMenu> = Vec::new();
        for (n, d) in self.menus.iter().enumerate().take(MAX_EXTRA) {
            let name: String = d.name.chars().filter(|c| !c.is_control()).take(80).collect();
            let name = match name.trim() {
                "" => format!("Menu {}", n + 1),
                s => s.to_string(),
            };
            let wanted = d.slug.trim().to_ascii_lowercase();
            let base = if navmenus::is_slug(&wanted) {
                wanted
            } else if wanted.is_empty() {
                navmenus::slugify(&name)
            } else {
                navmenus::slugify(&wanted)
            };
            let mut slug = base.clone();
            let mut k = 2;
            while out.iter().any(|m| m.slug == slug) {
                slug = format!("{}-{k}", base.chars().take(36).collect::<String>());
                k += 1;
            }
            out.push(ExtraMenu { name, slug, items: nav_clean(&d.items) });
        }
        out
    }
}

impl<S: Send + Sync> axum::extract::FromRequest<S> for ExtraForm {
    type Rejection = Response;

    async fn from_request(req: axum::extract::Request, state: &S) -> Result<Self, Self::Rejection> {
        let bytes =
            axum::body::Bytes::from_request(req, state).await.map_err(axum::response::IntoResponse::into_response)?;
        Ok(ExtraForm::parse(&String::from_utf8_lossy(&bytes)))
    }
}

fn stored(state: &AppState) -> ExtraForm {
    let menus = navmenus::extra_menus(state.settings.get("navigation_extra").as_ref())
        .into_iter()
        .map(|m| ExtraDraft { name: m.name, slug: m.slug, items: items_from_array(&m.items) })
        .collect();
    ExtraForm { menus, action: String::new() }
}

const TINTS: &[&str] = &["teal", "purple", "orange", "green", "blue", "red"];

pub(crate) fn page_html(form: &ExtraForm, banner: &str) -> String {
    let cards: String = form
        .menus
        .iter()
        .enumerate()
        .map(|(n, m)| {
            // A blank handle is made from the name on save; until then the
            // usage line shows what it will be.
            let shown = if m.slug.is_empty() { navmenus::slugify(&m.name) } else { m.slug.clone() };
            format!(
                r#"<section class="nav-extra rise" style="--i:{i}">
<div class="nav-extra-head">
<label class="field" style="margin:0"><input name="m_name" value="{name}" placeholder=" " maxlength="80" required><span>Menu name</span></label>
<label class="field" style="margin:0"><input name="m_slug" value="{slug}" placeholder=" " maxlength="40" pattern="[a-z0-9]+(-[a-z0-9]+)*" title="Lower-case letters, digits and hyphens" spellcheck="false" autocomplete="off"><span>{slug_label}</span></label>
<button class="icon-btn danger" type="submit" name="action" value="delmenu-{n}" title="Delete this menu" aria-label="Delete this menu" data-confirm="Delete {name}|The menu is removed when you press Save. A theme still asking for it draws nothing.">{delete}</button>
</div>
<p class="muted nav-extra-use">In a theme: <code>{{{{navigation type="{shown}"}}}}</code> or <code>{{{{#foreach @site.menus.[{shown}]}}}}</code> · in the page builder: Nav menu → Extra menu <code>{shown}</code></p>
{rows}
</section>"#,
                i = 2 + n.min(6),
                n = n,
                name = esc(&m.name),
                slug = esc(&m.slug),
                shown = esc(&shown),
                slug_label = if m.slug.is_empty() { "Theme handle · made from the name" } else { "Theme handle" },
                delete = svg("delete"),
                rows = nav_list_html(&m.items, &format!("x{n}"), TINTS[n % TINTS.len()], None),
            )
        })
        .collect();
    let empty = if form.menus.is_empty() {
        r#"<div class="card rise nav-extra-empty" style="--i:2"><p><b>No extra menus yet.</b></p><p class="muted">Most themes have a primary and a secondary menu. Make more here — footer columns, a legal strip, a sidebar list — and place them with their theme handle. They are the same in every language.</p></div>"#
    } else {
        ""
    };
    let new_button = if form.menus.len() < MAX_EXTRA {
        format!(
            r#"<button class="btn tonal" type="submit" name="action" value="newmenu">{} New menu</button>"#,
            svg("add")
        )
    } else {
        format!(r#"<p class="muted">That is the most a site can have ({MAX_EXTRA}).</p>"#)
    };
    format!(
        r#"{head}
{tabs}
{banner}
<p class="muted rise nav-help" style="--i:1">Extra menus work like the primary menu — sub-items, CSS classes, drag to reorder — and are the same in every language.</p>
<form method="post" action="{PATH}" id="nav-form">
<button type="submit" name="action" value="save" hidden></button>
{empty}{cards}
<div class="rise" style="--i:3;margin:14px 0 0">{new_button}</div>
</form>
<script src="{assets}/nav-editor.js?v={hash}" defer></script>"#,
        head = crate::tools::tool_head(
            "navigations",
            None,
            &format!(
                r#"<button class="btn" type="submit" form="nav-form" name="action" value="save">{} Save</button>"#,
                svg("check")
            ),
        ),
        tabs = crate::menus::mega::tabs("extra"),
        assets = ASSETS,
        hash = crate::asset_hash(include_str!("../../assets/nav-editor.js")),
    )
}

fn flash_banner(q: &HashMap<String, String>) -> String {
    match (q.get("ok"), q.get("error")) {
        (Some(m), _) => format!(r#"<div class="banner ok rise" style="--i:1">{}{}</div>"#, svg("check"), esc(m)),
        (_, Some(m)) => format!(r#"<div class="banner error rise" style="--i:1">{}{}</div>"#, svg("flag"), esc(m)),
        _ => String::new(),
    }
}

fn flash(kind: &str, message: &str) -> Response {
    let q: String = form_urlencoded::Serializer::new(String::new()).append_pair(kind, message).finish();
    Redirect::to(&format!("{PATH}?{q}")).into_response()
}

pub(crate) async fn page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let (user, role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    page_for_role(role, "Extra menus", "tools", Some(&user), &page_html(&stored(&state), &flash_banner(&q)), true)
        .into_response()
}

pub(crate) async fn save(State(state): State<AppState>, headers: HeaderMap, form: ExtraForm) -> Response {
    let (user, role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    let mut form = form;
    let action = form.action.clone();
    if form.apply(&action) {
        return page_for_role(role, "Extra menus", "tools", Some(&user), &page_html(&form, ""), true).into_response();
    }
    let value = navmenus::extra_to_value(&form.to_menus());
    if let Err(e) = state.settings.set(&state.db, "navigation_extra", &value).await {
        return flash("error", &e.message());
    }
    flash("ok", "Extra menus saved.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menus_rows_and_actions_round_trip() {
        let body = "m_name=Footer&m_slug=&x0_label=About&x0_url=%2Fabout%2F&x0_class=&x0_depth=0&x0_label=Team&x0_url=%2Fteam%2F&x0_class=hot&x0_depth=1\
&m_name=Legal&m_slug=footer&x1_label=Terms&x1_url=%2Fterms%2F&x1_class=&x1_depth=0&action=save";
        let mut form = ExtraForm::parse(body);
        assert_eq!(form.menus.len(), 2);
        assert_eq!(form.menus[0].items[1].depth, 1);
        assert!(!form.apply("save"));
        let menus = form.to_menus();
        // A blank slug comes from the name; a clash gets a suffix.
        assert_eq!(menus[0].slug, "footer");
        assert_eq!(menus[1].slug, "footer-2");
        assert_eq!(menus[0].items[0]["children"][0]["class"], "hot");

        assert!(form.apply("add-x1"));
        assert_eq!(form.menus[1].items.len(), 2);
        assert!(form.apply("outdent-x0-1"));
        assert_eq!(form.menus[0].items[1].depth, 0);
        assert!(form.apply("delmenu-0"));
        assert_eq!(form.menus.len(), 1);
        assert_eq!(form.menus[0].name, "Legal");
        assert!(form.apply("newmenu"));
        assert_eq!(form.menus.len(), 2);
    }

    #[test]
    fn the_page_shows_each_menus_handle_and_rows() {
        let form = ExtraForm::parse("m_name=Footer&m_slug=footer-links&x0_label=About&x0_url=%2Fabout%2F&x0_depth=0");
        let html = page_html(&form, "");
        assert!(html.contains(r#"{{navigation type="footer-links"}}"#));
        assert!(html.contains(r#"name="x0_label" value="About""#));
        assert!(html.contains(r#"value="delmenu-0""#));
    }
}

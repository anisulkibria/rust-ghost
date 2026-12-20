//! Tools → Team & People: the admin screens.
//!
//! The rules are [`vuuut_core::people`], the queries
//! [`vuuut_db::repos::people`]. One profile per person — name, title, photo,
//! bio, contact, links — that Booking, Real Estate, Podcast, Portfolio and
//! the Institute all show. Before migration 0080 each kept its own copy.
//!
//! * **People** (`/vuuut/people/`) — everyone, filtered by app, searchable.
//! * **The editor** (`/vuuut/people/new/`, `/vuuut/people/{id}/`) — the
//!   profile, and the apps the person is in, with a way into each.
//!
//! The apps' own screens keep what only they need (Booking's hours, an
//! agent's licence, a teacher's department) and show the profile with
//! [`profile_card`]; their saves take the profile from here
//! ([`profile_pairs`]), so it is only ever edited in one place.

use super::*;
use crate::reviews::{flash_to, guard, tile, usage_card};
use vuuut_core::people::{self as rules, PersonInput, APPS};
use vuuut_db::repos::people::{self as repo, Person};

pub(crate) const BASE: &str = "/vuuut/people/";

fn screen(actor: &Actor, title: &str, body: String) -> Response {
    page_for_role(actor.role, title, "people", Some(&actor.user), &body, true).into_response()
}

fn field(name: &str, label: &str, value: &str, kind: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input type="{kind}" name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

fn card(title: &str, icon: &str, tint: &str, body: &str, id: &str) -> String {
    format!(
        r#"<section class="card padded ec-card" id="{id}"><h2 class="ec-card-title"><span class="ic tint-{tint}">{ic}</span>{t}</h2>{body}</section>"#,
        ic = svg(icon),
        t = esc(title)
    )
}

/// The face: the photo, or the initials on a tint picked from the name.
pub(crate) fn face(p: &Person, class: &str) -> String {
    if p.photo.is_empty() {
        let tints = ["blue", "teal", "green", "amber", "purple", "pink", "red", "slate"];
        let n = p.name.bytes().fold(0usize, |a, b| a.wrapping_add(b as usize)) % tints.len();
        format!(r#"<span class="pp-face {class} tint-{}">{}</span>"#, tints[n], esc(&p.initials()))
    } else {
        format!(r#"<img class="pp-face {class}" src="{}" alt="">"#, esc(&p.photo))
    }
}

/// Where the app's own editor for this person is.
fn app_href(app: &str, row: &str) -> String {
    let base = APPS.iter().find(|(k, ..)| *k == app).map(|(.., h)| *h).unwrap_or("/vuuut/");
    format!("{base}{row}/")
}

fn app_chip(app: &str) -> String {
    format!(r#"<span class="chip pp-app pp-app-{app}">{}</span>"#, esc(short_app(app)))
}

fn short_app(app: &str) -> &'static str {
    match app {
        "booking" => "Booking",
        "properties" => "Real Estate",
        "podcast" => "Podcast",
        "portfolio" => "Portfolio",
        "ims" => "Institute",
        _ => "",
    }
}

// ---------------------------------------------------------------------------
// the list
// ---------------------------------------------------------------------------

pub(crate) async fn people_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let all = repo::list(&state.db, true).await;
    let apps = repo::all_memberships(&state.db).await;
    let in_app = |p: &Person, a: &str| apps.get(&p.id).is_some_and(|v| v.iter().any(|x| x == a));
    let filter = q.get("app").map(String::as_str).unwrap_or("");
    let needle = q.get("q").map(|s| s.trim().to_lowercase()).unwrap_or_default();
    let shown: Vec<&Person> = all
        .iter()
        .filter(|p| match filter {
            "" => true,
            "none" => apps.get(&p.id).is_none_or(|v| v.is_empty()),
            "hidden" => !p.is_active(),
            a => in_app(p, a),
        })
        .filter(|p| {
            needle.is_empty()
                || p.name.to_lowercase().contains(&needle)
                || p.title.to_lowercase().contains(&needle)
                || p.email.contains(&needle)
        })
        .collect();
    let seg = |key: &str, label: &str, n: usize| {
        let on = filter == key;
        let mut href = BASE.to_string();
        if !key.is_empty() {
            href.push_str(&format!("?app={key}"));
        }
        format!(
            r#"<a class="seg{}" href="{}">{label} <span class="muted">{n}</span><span style="width:8px"></span></a>"#,
            if on { " on" } else { "" },
            esc(&href)
        )
    };
    let mut segs = seg("", "Everyone", all.len());
    for (key, ..) in APPS {
        let n = all.iter().filter(|p| in_app(p, key)).count();
        if n > 0 || filter == *key {
            segs.push_str(&seg(key, short_app(key), n));
        }
    }
    let loose = all.iter().filter(|p| apps.get(&p.id).is_none_or(|v| v.is_empty())).count();
    if loose > 0 {
        segs.push_str(&seg("none", "In no app", loose));
    }
    let hidden = all.iter().filter(|p| !p.is_active()).count();
    if hidden > 0 {
        segs.push_str(&seg("hidden", "Hidden", hidden));
    }
    let cards: String = shown
        .iter()
        .map(|p| {
            let chips: String = apps.get(&p.id).map(|v| v.iter().map(|a| app_chip(a)).collect()).unwrap_or_default();
            format!(
                r#"<a class="card pp-card{dim}" href="{BASE}{id}/">{face}<span class="pp-name">{name}</span><span class="pp-title">{title}</span><span class="pp-apps">{chips}{hid}</span></a>"#,
                dim = if p.is_active() { "" } else { " pp-hidden" },
                id = esc(&p.id),
                face = face(p, "pp-face-lg"),
                name = esc(&p.name),
                title = if p.title.is_empty() { "&nbsp;".to_string() } else { esc(&p.title) },
                chips = if chips.is_empty() { r#"<span class="chip draft">In no app</span>"#.to_string() } else { chips },
                hid = if p.is_active() { "" } else { r#"<span class="chip draft">Hidden</span>"# },
            )
        })
        .collect();
    let in_two = all.iter().filter(|p| apps.get(&p.id).is_some_and(|v| v.len() > 1)).count();
    let body = format!(
        r#"{head}{banner}<div class="dr-tiles rise" style="--i:2">{a}{b}{c}</div>
<nav class="seg-bar rise" style="--i:3" aria-label="Show">{segs}</nav>
<form class="pp-search rise" style="--i:3" method="get" action="{BASE}">{keep}<label class="field"><input type="search" name="q" value="{qv}" placeholder=" "><span>Search name, title, email</span></label><button class="btn tonal" type="submit">Search</button></form>
<div class="pp-grid rise" style="--i:4">{cards}</div>{usage}"#,
        head = crate::tools::tool_head("people", None, &format!(r#"<a class="btn tonal" href="/vuuut/members/" title="Your site's members — readers and subscribers">{} Members</a><a class="btn" href="{BASE}new/">{} Add a person</a>"#, svg("group"), svg("add"))),
        banner = flash_banner(&q),
        a = tile("People", &all.len().to_string(), &format!("{} shown on the site", all.len() - hidden), "group", "blue"),
        b = tile("In two or more apps", &in_two.to_string(), "one profile, kept in step everywhere", "layout", "purple"),
        c = tile("In no app", &loose.to_string(), "on the team page only", "person", "slate"),
        keep = if filter.is_empty() { String::new() } else { format!(r#"<input type="hidden" name="app" value="{}">"#, esc(filter)) },
        qv = esc(q.get("q").map(String::as_str).unwrap_or("")),
        cards = if cards.is_empty() {
            if all.is_empty() {
                format!(r#"<div class="card padded pp-empty"><p class="muted">Nobody yet. Add the people your site shows — staff, agents, hosts, teachers — once here, and every app uses the same profile.</p><a class="btn" href="{BASE}new/">{} Add a person</a></div>"#, svg("add"))
            } else {
                r#"<div class="card padded pp-empty"><p class="muted">Nobody matches.</p></div>"#.to_string()
            }
        } else {
            cards
        },
        usage = usage_card(&[
            ("In a theme", "Loop over everyone, or only one app's people.", r#"{{#get "people" limit="12"}}…{{/get}}  ·  {{#get "people" filter="apps:booking"}}"#.into()),
            ("In the apps", "Booking, Real Estate, Podcast, Portfolio and the Institute show these profiles on their own pages, as before.", String::new()),
            ("One person, many hats", "The dentist who writes for the blog, the agent who hosts the podcast: one profile, edited once.", String::new()),
        ]),
    );
    screen(&actor, "Team & People", body)
}

// ---------------------------------------------------------------------------
// the editor
// ---------------------------------------------------------------------------

pub(crate) async fn person_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    editor(&state, &actor, None, &q).await
}

pub(crate) async fn person_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(p) = repo::find(&state.db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That person could not be found.");
    };
    editor(&state, &actor, Some(p), &q).await
}

/// A `back` address the editor returns to after a save: only one of the
/// apps' own screens.
fn safe_back(q: &HashMap<String, String>) -> Option<String> {
    q.get("back")
        .filter(|b| b.starts_with("/vuuut/") && !b.starts_with("//") && !b.contains(['"', '<', '>', ' ']))
        .cloned()
}

async fn editor(state: &AppState, actor: &Actor, p: Option<Person>, q: &HashMap<String, String>) -> Response {
    let get = |f: fn(&Person) -> &str| p.as_ref().map(f).unwrap_or("").to_string();
    let back = safe_back(q);
    let action = {
        let base = match &p {
            Some(p) => format!("{BASE}{}/", p.id),
            None => format!("{BASE}new/"),
        };
        match &back {
            Some(b) => format!("{base}?back={}", form_urlencoded::byte_serialize(b.as_bytes()).collect::<String>()),
            None => base,
        }
    };
    let photo = get(|p| &p.photo);
    let main = format!(
        r#"<section class="card padded ec-card ec-titlecard"><div class="ec-grid2">{name}{title}</div>{bio}</section>{photo_card}"#,
        name = field("name", "Name", &get(|p| &p.name), "text", r#" required maxlength="120" id="ec-title""#),
        title = field(
            "title",
            "Title — e.g. Dentist, Senior agent, Head of Science",
            &get(|p| &p.title),
            "text",
            r#" maxlength="120""#
        ),
        bio = format_args!(
            r#"<label class="field"><textarea name="bio" rows="7" placeholder=" " maxlength="5000">{}</textarea><span>About — a short bio; a blank line starts a new paragraph</span></label>"#,
            esc(&get(|p| &p.bio))
        ),
        photo_card = card(
            "Photo",
            "image",
            "pink",
            &format!(
                r#"<div class="ec-media lm-cover" id="ec-media">{items}<label class="ec-media-add" title="Upload a photo"><input type="file" accept="image/*" id="ec-upload">{plus}<span>Photo</span></label></div>
<details class="ec-more"><summary>Add from URL</summary><div class="ec-row"><input class="ec-in" id="ec-media-url" placeholder="https://… or /content/images/…" maxlength="500"><button class="btn tonal small" type="button" id="ec-media-url-add">Add</button></div></details>
<div id="koenig-mount" hidden data-config="{{}}"></div>"#,
                items = if photo.is_empty() { String::new() } else { crate::ecom::media_item(&photo) },
                plus = svg("add"),
            ),
            "pp-photo"
        ),
    );
    // The apps: the ones they are in, each with a way to its own settings;
    // the rest, with a way to add them.
    // Added and removed right here: each button submits a small form (kept
    // outside the profile form) to the app's own handler, which comes back
    // to this page (`?return_to=`, see flash::return_to).
    let mut in_apps = String::new();
    let mut app_forms = String::new();
    if let Some(p) = &p {
        let rows = repo::memberships(&state.db, &p.id).await;
        let here: String = form_urlencoded::byte_serialize(format!("{BASE}{}/#pp-apps", p.id).as_bytes()).collect();
        for (key, label, role, base) in APPS {
            match rows.iter().find(|(a, _)| a == key) {
                Some((_, row)) => {
                    app_forms.push_str(&format!(
                        r#"<form method="post" action="{base}{row}/delete/?return_to={here}" id="pp-out-{key}" data-confirm="Take {name} out of {label}?|Their profile stays in Team & People; {label} forgets its own settings for them."></form>"#,
                        row = esc(row),
                        name = esc(&p.name),
                        label = esc(label),
                    ));
                    in_apps.push_str(&format!(
                        r#"<div class="pp-in on"><a href="{href}"><b>{label}</b><small>{role} · their settings there</small></a><button class="icon-btn" type="submit" form="pp-out-{key}" title="Take out of {label}">{x}</button></div>"#,
                        href = esc(&app_href(key, row)),
                        label = esc(label),
                        role = esc(role),
                        x = svg("close"),
                    ));
                }
                None => {
                    app_forms.push_str(&format!(
                        r#"<form method="post" action="{base}new/?return_to={here}" id="pp-add-{key}"><input type="hidden" name="person_id" value="{pid}"><input type="hidden" name="status" value="active"><input type="hidden" name="sort_order" value="0">{extra}</form>"#,
                        pid = esc(&p.id),
                        // What an app needs beyond the profile, at its usual default.
                        extra = if *key == "ims" { r#"<input type="hidden" name="kind" value="teaching">"# } else { "" },
                    ));
                    in_apps.push_str(&format!(
                        r#"<button class="pp-in" type="submit" form="pp-add-{key}"><b>{label}</b><small>Add as {role}</small>{add}</button>"#,
                        label = esc(label),
                        role = esc(&role.to_lowercase()),
                        add = svg("add"),
                    ));
                }
            }
        }
    }
    let side = format!(
        "{contact}{links}{apps}{display}{del}",
        contact = card(
            "Contact",
            "mail",
            "blue",
            &format!(
                r#"{e}{ph}{w}<p class="muted ec-hint">Each app decides what it shows: Booking emails new bookings here; an agent's page shows the phone.</p>"#,
                e = field("email", "Email", &get(|p| &p.email), "email", r#" maxlength="190""#),
                ph = field("phone", "Phone", &get(|p| &p.phone), "tel", r#" maxlength="40""#),
                w = field("website", "Website", &get(|p| &p.website), "url", r#" maxlength="500""#),
            ),
            "pp-contact"
        ),
        links = card(
            "Links",
            "link",
            "teal",
            &format!(
                r#"<label class="field"><textarea name="links" rows="4" placeholder=" " maxlength="2000">{}</textarea><span>One https:// address a line</span></label><p class="muted ec-hint">LinkedIn, Instagram, GitHub… Themes show each with its site's name.</p>"#,
                esc(&get(|p| &p.links)),
            ),
            "pp-links"
        ),
        apps = if p.is_some() {
            card("In the apps", "layout", "purple", &format!(r#"<div class="pp-ins">{in_apps}</div>"#), "pp-apps")
        } else {
            String::new()
        },
        display = card(
            "Display",
            "tune",
            "amber",
            &format!(
                "{status}{order}{slug}",
                status = crate::reviews::select(
                    "status",
                    "On the site",
                    &crate::reviews::pairs(rules::STATUSES),
                    p.as_ref().map(|p| p.status.as_str()).unwrap_or("active")
                ),
                order = field(
                    "sort_order",
                    "Order (lower first)",
                    &p.as_ref().map(|p| p.sort_order).unwrap_or(0).to_string(),
                    "number",
                    r#" min="-9999" max="9999""#
                ),
                slug = field("slug", "Address", &get(|p| &p.slug), "text", r#" maxlength="100""#),
            ),
            "pp-display"
        ),
        del = if p.is_some() {
            format!(
                r#"<section class="card padded ec-card"><div class="ec-side-actions"><button class="btn text danger" type="submit" form="pp-delete">{} Delete person</button></div></section>"#,
                svg("delete")
            )
        } else {
            String::new()
        },
    );
    let heading = p.as_ref().map(|p| p.name.clone()).unwrap_or_else(|| "Add a person".into());
    let back_href = back.clone().unwrap_or_else(|| BASE.to_string());
    let body = format!(
        r#"<style>html {{ font-size: 62.5%; }}</style>
<header class="page-head rise ec-edit-head"><a class="icon-btn" style="transform:rotate(180deg)" href="{back_href}" title="Back">{back_ic}</a>
<div><h1>{h}</h1><p class="sub">{sub}</p></div>
<div class="actions"><span class="save-state" id="ec-save-state" aria-live="polite"></span><button class="btn" type="submit" form="pp-person">{check} {save}</button></div></header>
{banner}{del}
<form id="pp-person" class="ec-edit" method="post" action="{action}"><div class="ec-edit-main">{main}</div><aside class="ec-edit-side">{side}</aside></form>
<script src="{ASSETS}/ecom-editor.js" defer></script>"#,
        back_href = esc(&back_href),
        back_ic = svg("chevron"),
        h = esc(&heading),
        sub = esc(&p.as_ref().map(|p| if p.title.is_empty() { "Team & People".to_string() } else { p.title.clone() }).unwrap_or_else(|| "One profile, shown by every app they're in.".into())),
        check = svg("check"),
        save = if p.is_none() { "Create" } else { "Save" },
        banner = flash_banner(q),
        del = p.as_ref().map(|p| format!(r#"<form method="post" action="{BASE}{}/delete/" id="pp-delete" data-confirm="Delete {}|Their profile is deleted. Someone still in an app can't be — take them out of it first, under “In the apps”."></form>{app_forms}"#, esc(&p.id), esc(&p.name))).unwrap_or_default(),
    );
    page_for_role(actor.role, &heading, "people", Some(&actor.user), &format!(r#"<div class="ec">{body}</div>"#), true)
        .into_response()
}

/// The posted profile: the photo comes from the media box as `image`.
fn read(form: &[(String, String)]) -> Result<PersonInput, String> {
    let mut map: HashMap<String, String> = HashMap::new();
    for (k, v) in form {
        match k.as_str() {
            "image" => {
                map.entry("photo".into()).or_insert_with(|| v.clone());
            }
            _ => {
                map.insert(k.clone(), v.clone());
            }
        }
    }
    PersonInput::from_form(&map)
}

pub(crate) async fn person_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let i = match read(&form) {
        Ok(i) => i,
        Err(e) => return flash_to(&format!("{BASE}new/"), "error", &e),
    };
    match repo::save(&state.db, None, &i).await {
        Ok(id) => flash_to(&format!("{BASE}{id}/"), "ok", "Added. Put them in an app from “In the apps”."),
        Err(e) => flash_to(&format!("{BASE}new/"), "error", &e.message()),
    }
}

pub(crate) async fn person_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if repo::find(&state.db, &id).await.is_none() {
        return flash_to(BASE, "error", "That person could not be found.");
    }
    let here = format!("{BASE}{id}/");
    let i = match read(&form) {
        Ok(i) => i,
        Err(e) => return flash_to(&here, "error", &e),
    };
    match repo::save(&state.db, Some(&id), &i).await {
        Ok(_) => match safe_back(&q) {
            Some(b) => flash_to(&b, "ok", "Profile saved — every app shows it now."),
            None => flash_to(&here, "ok", "Saved — every app they're in shows it now."),
        },
        Err(e) => flash_to(&here, "error", &e.message()),
    }
}

pub(crate) async fn person_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    match repo::delete(&state.db, &id).await {
        Ok(()) => flash_to(BASE, "ok", "Deleted."),
        Err(e) => flash_to(&format!("{BASE}{id}/"), "error", &e.message()),
    }
}

// ---------------------------------------------------------------------------
// what the apps' own screens use
// ---------------------------------------------------------------------------

/// The profile on an app's editor: who it is, with the way to edit it in
/// Team & People; or, for someone new to the app, a choice of person.
///
/// `app` is the app's key, `row` its own row (None when adding), `here` the
/// app editor's address (the profile editor comes back to it), `preset` a
/// person picked before arriving (`?person=`).
pub(crate) async fn profile_card(
    state: &AppState,
    app: &str,
    row: Option<&str>,
    here: &str,
    preset: Option<&str>,
) -> String {
    let current = match row {
        Some(r) => repo::person_of(&state.db, app, r).await,
        None => match preset {
            Some(p) => repo::find(&state.db, p).await,
            None => None,
        },
    };
    let back: String = form_urlencoded::byte_serialize(here.as_bytes()).collect();
    match (&current, row) {
        (Some(p), _) => format!(
            r#"<section class="card padded ec-card pp-profile" id="pp-profile"><input type="hidden" name="person_id" value="{id}">
<div class="pp-who">{face}<div><b>{name}</b><small>{title}</small><small class="muted">{contact}</small></div></div>
<p class="muted ec-hint">Name, title, photo, bio and contact are the profile in Team & People — shared by every app {pron} in.</p>
<a class="btn tonal small" href="{BASE}{id}/?back={back}">{edit} Edit profile</a></section>"#,
            id = esc(&p.id),
            face = face(p, "pp-face-lg"),
            name = esc(&p.name),
            title = if p.title.is_empty() { "No title yet".to_string() } else { esc(&p.title) },
            contact = esc(&[p.email.as_str(), p.phone.as_str()]
                .iter()
                .filter(|v| !v.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" · ")),
            pron = "they're",
            edit = svg("edit"),
        ),
        (None, Some(_)) => String::new(),
        (None, None) => {
            let taken: Vec<String> = repo::all_memberships(&state.db)
                .await
                .into_iter()
                .filter(|(_, apps)| apps.iter().any(|a| a == app))
                .map(|(p, _)| p)
                .collect();
            let opts: String = repo::list(&state.db, true)
                .await
                .iter()
                .filter(|p| !taken.contains(&p.id))
                .map(|p| {
                    format!(
                        r#"<option value="{}">{}{}</option>"#,
                        esc(&p.id),
                        esc(&p.name),
                        if p.title.is_empty() { String::new() } else { format!(" — {}", esc(&p.title)) }
                    )
                })
                .collect();
            // The same "pick one, or make a new one" field the other tools
            // give an app's editor (crate::pick), with no "none": an app's
            // person is always someone.
            format!(
                r#"<section class="card padded ec-card pp-profile" id="pp-profile"><h2 class="ec-card-title"><span class="ic tint-blue">{ic}</span>Who</h2>
<div class="pick"><label class="field fixed"><select name="person_id" required><option value="" disabled selected>Choose someone…</option>{opts}<option value="{new}">New person…</option></select><span>Person</span>{SELECT_CARET}</label>
<label class="field pick-name"><input name="person_id__name" maxlength="120" placeholder=" "><span>Their name</span></label>
<p class="muted ec-hint pick-hint">Pick someone already in <a href="{BASE}">Team & People</a>, or add someone new by name — their photo, bio and contact go in Team & People after.</p></div></section>"#,
                ic = svg("person"),
                new = crate::pick::NEW,
            )
        }
    }
}

/// An app save, ready to run: the form with the person's profile in it.
pub(crate) struct Prepared {
    pub form: Vec<(String, String)>,
    person: Option<String>,
    created: bool,
}

/// Get an app's posted form ready for its own save. The app's screens post
/// `person_id` (and `person_name` for someone new); the profile fields are
/// then taken from Team & People, so the app's checks see the real profile
/// and the save cannot drift from it. A form without `person_id` (an older
/// client, a test) goes through as it is; the save's hook then updates the
/// person from it.
///
/// `names` maps the profile to the app's field names, in the order
/// (name, title, email, phone, bio, photo, website, links, slug); a blank
/// one is a field the app does not have.
pub(crate) async fn prepare(
    state: &AppState,
    app: &str,
    row: Option<&str>,
    form: &[(String, String)],
    names: [&str; 9],
) -> Result<Prepared, String> {
    if !form.iter().any(|(k, _)| k == "person_id") {
        return Ok(Prepared { form: form.to_vec(), person: None, created: false });
    }
    let (p, created) = resolve(state, app, row, form).await?;
    Ok(Prepared { form: with_profile(form, &p, names), person: Some(p.id), created })
}

/// After the app's save: the row goes with its person. A save that failed
/// drops a person made just for it.
pub(crate) async fn finish(state: &AppState, app: &str, prep: &Prepared, saved: Option<&str>) {
    let Some(pid) = &prep.person else { return };
    match saved {
        Some(row) => {
            let _ = repo::attach(&state.db, app, row, pid).await;
        }
        None if prep.created => {
            let _ = repo::delete(&state.db, pid).await;
        }
        None => {}
    }
}

async fn resolve(
    state: &AppState,
    app: &str,
    row: Option<&str>,
    form: &[(String, String)],
) -> Result<(Person, bool), String> {
    if let Some(r) = row {
        if let Some(p) = repo::person_of(&state.db, app, r).await {
            return Ok((p, false));
        }
    }
    let get = |k: &str| form.iter().find(|(n, _)| n == k).map(|(_, v)| v.trim().to_string()).unwrap_or_default();
    let pid = get("person_id");
    let is_new = pid == "new" || pid == crate::pick::NEW;
    if !pid.is_empty() && !is_new {
        let p = repo::find(&state.db, &pid).await.ok_or("That person could not be found.")?;
        if repo::app_row(&state.db, app, &p.id).await.is_some() {
            return Err(format!("{} is already here.", p.name));
        }
        return Ok((p, false));
    }
    let mut f = HashMap::new();
    let name = if get("person_id__name").is_empty() { get("person_name") } else { get("person_id__name") };
    f.insert("name".to_string(), name);
    let input = PersonInput::from_form(&f).map_err(|_| "Give the new person a name.".to_string())?;
    let id = repo::save(&state.db, None, &input).await.map_err(|e| e.message())?;
    let p = repo::find(&state.db, &id).await.ok_or_else(|| "That person could not be saved.".to_string())?;
    Ok((p, true))
}

/// An app's form with the profile fields replaced by the person's.
fn with_profile(form: &[(String, String)], p: &Person, names: [&str; 9]) -> Vec<(String, String)> {
    let vals = [&p.name, &p.title, &p.email, &p.phone, &p.bio, &p.photo, &p.website, &p.links, &p.slug];
    let mut out: Vec<(String, String)> = form
        .iter()
        .filter(|(k, _)| {
            !names.contains(&k.as_str()) && k != "person_id" && k != "person_name" && k != "person_id__name"
        })
        .cloned()
        .collect();
    out.extend(names.iter().zip(vals).filter(|(n, _)| !n.is_empty()).map(|(n, v)| (n.to_string(), v.clone())));
    out
}

// ---------------------------------------------------------------------------
// the hub and the editor
// ---------------------------------------------------------------------------

pub(crate) async fn hub_state(state: &AppState) -> (bool, String) {
    let n = repo::count(&state.db).await;
    (n > 0, if n == 0 { "Nobody yet".into() } else { format!("{n} {}", if n == 1 { "person" } else { "people" }) })
}

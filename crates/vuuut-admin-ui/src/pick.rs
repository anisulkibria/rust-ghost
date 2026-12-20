//! "Pick one, or make a new one" — the field an app's editor uses to file
//! its entry in something a Tool owns (a calendar, a map…), the way a post
//! picks tags: choose one that exists, or name a new one and it is created in
//! the tool when the entry is saved.
//!
//! No script: choosing "New …" reveals the name box through `:has()` in
//! admin.css (`.pick`).

use super::*;

/// What the person chose in a [`field`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Picked {
    /// Nothing ("No calendar").
    None,
    /// One that exists — checked against the choices offered.
    Existing(String),
    /// "New …", with the name typed for it.
    New(String),
}

/// The value the "New …" option posts.
pub(crate) const NEW: &str = "__new";

/// `name` is the select's; the new item's name posts as `{name}__name`.
/// `choices` are `(id, label)`; `current` is the id filed now ('' = none).
pub(crate) struct Field<'a> {
    pub name: &'a str,
    pub label: &'a str,
    pub none: &'a str,
    pub new_label: &'a str,
    pub new_placeholder: &'a str,
    pub manage: (&'a str, &'a str),
}

pub(crate) fn field(f: &Field<'_>, choices: &[(String, String)], current: &str) -> String {
    let opts: String = std::iter::once((String::new(), f.none.to_string()))
        .chain(choices.iter().cloned())
        .map(|(v, l)| {
            format!(
                r#"<option value="{v}"{s}>{l}</option>"#,
                v = esc(&v),
                s = if v == current { " selected" } else { "" },
                l = esc(&l)
            )
        })
        .collect();
    format!(
        r#"<div class="pick"><label class="field fixed"><select name="{name}">{opts}<option value="{NEW}">{new_label}</option></select><span>{label}</span>{SELECT_CARET}</label>
<label class="field pick-name"><input name="{name}__name" maxlength="120" placeholder=" "><span>{ph}</span></label>
<p class="muted ec-hint pick-hint"><a href="{href}">{manage}</a></p></div>"#,
        name = esc(f.name),
        label = esc(f.label),
        new_label = esc(f.new_label),
        ph = esc(f.new_placeholder),
        href = esc(f.manage.0),
        manage = esc(f.manage.1),
    )
}

/// Read a [`field`] back. An id that is not among `valid` reads as nothing;
/// "New …" without a name is an error the editor shows.
pub(crate) fn read(
    get: impl Fn(&str) -> Option<String>,
    name: &str,
    valid: impl Fn(&str) -> bool,
    what: &str,
) -> Result<Picked, String> {
    let v = get(name).unwrap_or_default();
    let v = v.trim();
    if v == NEW {
        let n: String = get(&format!("{name}__name"))
            .unwrap_or_default()
            .chars()
            .filter(|c| !c.is_control())
            .collect::<String>()
            .trim()
            .chars()
            .take(120)
            .collect();
        return if n.is_empty() {
            Err(format!("Name the new {what}, or choose one that exists."))
        } else {
            Ok(Picked::New(n))
        };
    }
    if !v.is_empty() && valid(v) {
        return Ok(Picked::Existing(v.to_string()));
    }
    Ok(Picked::None)
}

/// `read` over a pair list (forms that keep repeated keys).
pub(crate) fn from_pairs(pairs: &[(String, String)]) -> impl Fn(&str) -> Option<String> + '_ {
    move |k: &str| pairs.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone())
}

/// `read` over a map.
pub(crate) fn from_map(map: &HashMap<String, String>) -> impl Fn(&str) -> Option<String> + '_ {
    move |k: &str| map.get(k).cloned()
}

// ---------------------------------------------------------------------------
// Calendars & Schedules
// ---------------------------------------------------------------------------

/// The "Calendar" field, over every calendar in Calendars & Schedules.
pub(crate) async fn calendar_field(state: &AppState, name: &str, label: &str, current: &str) -> String {
    let cals = vuuut_db::repos::calendars::list(&state.db).await.unwrap_or_default();
    let choices: Vec<(String, String)> = cals
        .iter()
        .map(|c| (c.id.clone(), format!("{}{}", c.name, if c.is_public() { "" } else { " (private)" })))
        .collect();
    field(
        &Field {
            name,
            label,
            none: "No calendar",
            new_label: "New calendar…",
            new_placeholder: "New calendar's name",
            manage: ("/vuuut/calendars/", "Manage in Calendars & Schedules"),
        },
        &choices,
        current,
    )
}

/// The calendar id a saved "Calendar" field means ('' = none), creating the
/// calendar first when a new one was named.
pub(crate) async fn calendar_id(
    state: &AppState,
    get: impl Fn(&str) -> Option<String>,
    name: &str,
) -> Result<String, String> {
    let cals = vuuut_db::repos::calendars::list(&state.db).await.unwrap_or_default();
    match read(get, name, |id| cals.iter().any(|c| c.id == id), "calendar")? {
        Picked::None => Ok(String::new()),
        Picked::Existing(id) => Ok(id),
        Picked::New(n) => match cals.iter().find(|c| c.name.eq_ignore_ascii_case(&n)) {
            // Naming one that already exists files it there, rather than
            // making a second calendar with the same name.
            Some(c) => Ok(c.id.clone()),
            None => vuuut_db::repos::calendars::create_named(&state.db, &n).await.map_err(|e| e.message()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_a_pick() {
        let m: HashMap<String, String> = [("c".to_string(), "abc".to_string())].into();
        assert_eq!(read(from_map(&m), "c", |id| id == "abc", "calendar"), Ok(Picked::Existing("abc".into())));
        assert_eq!(read(from_map(&m), "c", |_| false, "calendar"), Ok(Picked::None), "an unknown id is nothing");
        let m: HashMap<String, String> =
            [("c".to_string(), NEW.to_string()), ("c__name".to_string(), "  Clinic\n rota ".to_string())].into();
        assert_eq!(read(from_map(&m), "c", |_| false, "calendar"), Ok(Picked::New("Clinic rota".into())));
        let m: HashMap<String, String> = [("c".to_string(), NEW.to_string())].into();
        assert!(read(from_map(&m), "c", |_| false, "calendar").is_err());
    }
}

// ---------------------------------------------------------------------------
// Maps
// ---------------------------------------------------------------------------

/// The "Map" field: the maps of Tools → Maps that hold places of their own
/// (a map drawn from a whole app already shows everything in it).
pub(crate) async fn map_field(state: &AppState, name: &str, current: &str) -> String {
    let maps = vuuut_db::repos::maps::list(&state.db).await.unwrap_or_default();
    let choices: Vec<(String, String)> = maps
        .iter()
        .filter(|m| m.source == "places")
        .map(|m| (m.id.clone(), format!("{}{}", m.name, if m.is_active() { "" } else { " (draft)" })))
        .collect();
    field(
        &Field {
            name,
            label: "Show on a map",
            none: "No map",
            new_label: "New map…",
            new_placeholder: "New map's name",
            manage: ("/vuuut/maps/", "Manage in Maps & Places"),
        },
        &choices,
        current,
    )
}

/// The map id a saved "Map" field means ('' = none), creating it first when
/// a new one was named.
pub(crate) async fn map_id(
    state: &AppState,
    get: impl Fn(&str) -> Option<String>,
    name: &str,
) -> Result<String, String> {
    let maps: Vec<vuuut_db::repos::maps::Map> = vuuut_db::repos::maps::list(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|m| m.source == "places")
        .collect();
    match read(get, name, |id| maps.iter().any(|m| m.id == id), "map")? {
        Picked::None => Ok(String::new()),
        Picked::Existing(id) => Ok(id),
        Picked::New(n) => match maps.iter().find(|m| m.name.eq_ignore_ascii_case(&n)) {
            Some(m) => Ok(m.id.clone()),
            None => vuuut_db::repos::maps::create_named(&state.db, &n).await.map_err(|e| e.message()),
        },
    }
}

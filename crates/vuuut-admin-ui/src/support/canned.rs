//! Canned replies: saved answers an agent drops into the reply box by
//! typing `/` and the shortcut. `{name}` becomes the visitor's first name
//! and `{agent}` the agent's when it is inserted (in the inbox script).

use super::*;

fn editor(c: Option<&repo::Canned>, action: &str) -> String {
    format!(
        r#"<form method="post" action="{action}" class="card padded sp-canned-form">
<div class="sp-canned-grid"><label class="field" style="margin:0"><input name="shortcut" value="{s}" maxlength="30" placeholder=" " required pattern="[A-Za-z0-9 _-]+"><span>Shortcut — type /shortcut</span></label>
<label class="field" style="margin:0"><input name="title" value="{t}" maxlength="120" placeholder=" "><span>Title</span></label></div>
<label class="field" style="margin:12px 0 0"><textarea name="body" rows="4" maxlength="2000" placeholder=" " required>{b}</textarea><span>Reply — {{name}} is the visitor's first name, {{agent}} yours</span></label>
<div style="display:flex;gap:8px;margin-top:12px"><button class="btn" type="submit">{ic} {label}</button>{cancel}</div></form>"#,
        s = esc(c.map(|c| c.shortcut.as_str()).unwrap_or("")),
        t = esc(c.map(|c| c.title.as_str()).unwrap_or("")),
        b = esc(c.map(|c| c.body.as_str()).unwrap_or("")),
        ic = svg(if c.is_some() { "check" } else { "add" }),
        label = if c.is_some() { "Save reply" } else { "Add reply" },
        cancel = if c.is_some() { format!(r#"<a class="btn text" href="{CANNED}">Cancel</a>"#) } else { String::new() },
    )
}

pub(crate) async fn canned_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let list = repo::canned(&state.db).await;
    let editing = q.get("edit").filter(|id| valid_id(id)).and_then(|id| list.iter().find(|c| &c.id == id));
    let rows: String = list
        .iter()
        .map(|c| {
            format!(
                r#"<div class="row"><span class="ic tint-amber">{bolt}</span><div class="body"><span class="title"><code>/{s}</code> {t}</span><span class="detail sp-canned-body">{b}</span></div>
<div class="trailing" style="gap:6px;display:flex;align-items:center"><span class="muted" style="font-size:13px">{uses}</span><a class="btn text small" href="{CANNED}?edit={id}">{edit} Edit</a>
<form method="post" action="{CANNED}{id}/delete/" onsubmit="return confirm('Delete this canned reply?')"><button class="btn text small" type="submit" title="Delete">{del}</button></form></div></div>"#,
                bolt = svg("bolt"),
                s = esc(&c.shortcut),
                t = esc(&c.title),
                b = esc(&rules::preview(&c.body)),
                uses = if c.uses == 1 { "used once".to_string() } else { format!("used {}×", c.uses) },
                id = esc(&c.id),
                edit = svg("edit"),
                del = svg("delete"),
            )
        })
        .collect();
    let body = if list.is_empty() {
        format!(
            r#"<div class="card padded lm-empty"><span class="ic tint-amber">{}</span><h3>No canned replies yet</h3><p class="muted">Save the answers you give most — greetings, refunds, shipping times — and send them with a slash.</p></div>"#,
            svg("bolt")
        )
    } else {
        format!(r#"<div class="card rows">{rows}</div>"#)
    };
    page_for_role(
        actor.role,
        "Canned replies · Live Chat",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="section">{form_title}</div><div class="rise" style="--i:2">{form}</div>
<div class="section">{n}</div><div class="rise" style="--i:3">{body}</div>"#,
            head = crate::tools::tool_head_back("support", BASE, None, ""),
            tabs = tabs_for(&state, "canned", &actor).await,
            banner = flash_banner(&q),
            form_title = if editing.is_some() { "Edit canned reply" } else { "New canned reply" },
            form = match editing {
                Some(c) => editor(Some(c), &format!("{CANNED}{}/", c.id)),
                None => editor(None, CANNED),
            },
            n = match list.len() {
                1 => "1 canned reply".to_string(),
                n => format!("{n} canned replies"),
            },
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn canned_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    save(state, headers, None, form).await
}

pub(crate) async fn canned_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    save(state, headers, Some(id), form).await
}

async fn save(state: AppState, headers: HeaderMap, id: Option<String>, form: HashMap<String, String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if let Some(id) = &id {
        if !valid_id(id) || repo::find_canned(&state.db, id).await.is_none() {
            return flash_to(CANNED, "error", "That canned reply no longer exists.");
        }
    }
    let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
    let input = match rules::CannedInput::from(get("shortcut"), get("title"), get("body")) {
        Ok(i) => i,
        Err(e) => return flash_to(CANNED, "error", e),
    };
    match repo::save_canned(&state.db, id.as_deref(), &input).await {
        Ok(Some(_)) => flash_to(CANNED, "ok", &format!("Saved. Type /{} in a reply to use it.", input.shortcut)),
        Ok(None) => flash_to(CANNED, "error", &format!("Another reply already uses /{}.", input.shortcut)),
        Err(e) => {
            tracing::error!("support: saving a canned reply failed: {}", e.message());
            flash_to(CANNED, "error", "Saving failed.")
        }
    }
}

pub(crate) async fn canned_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !valid_id(&id) {
        return flash_to(CANNED, "error", "That canned reply no longer exists.");
    }
    match repo::delete_canned(&state.db, &id).await {
        Ok(()) => flash_to(CANNED, "ok", "Canned reply deleted."),
        Err(_) => flash_to(CANNED, "error", "Deleting failed."),
    }
}

//! Creatives: banners and text links the portal offers affiliates, each
//! already carrying the affiliate's code when they copy it. Editor and above.

use super::*;

const CREATIVES: &str = "/vuuut/affiliates/creatives/";

pub(crate) async fn creatives_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let list = repo::creatives(&state.db, false).await;
    let cards: String = list
        .iter()
        .map(|c| {
            format!(
                r#"<details class="card padded af-creative{hidden}"><summary>{preview}<div><b>{name}</b><span class="muted">{kind}{land}</span></div>{chip}</summary>
<form method="post" action="{CREATIVES}{id}/" class="dr-cat-form">{fields}<div class="dr-cat-actions"><button class="btn tonal small danger" type="submit" form="cr-del-{id}">{del} Delete</button><button class="btn small" type="submit">{check} Save</button></div></form>
<form method="post" action="{CREATIVES}{id}/delete/" id="cr-del-{id}" data-confirm="Delete {name}|Affiliates who already copied it keep their copy."></form></details>"#,
                hidden = if c.status == "active" { "" } else { " af-dim" },
                preview = if c.kind == "image" { format!(r#"<img src="{}" alt="" loading="lazy">"#, esc(&c.image)) } else { format!(r#"<span class="af-textcreative">{}</span>"#, esc(&c.text.chars().take(60).collect::<String>())) },
                name = esc(&c.name),
                kind = if c.kind == "image" { "Banner" } else { "Text link" },
                land = if c.url.is_empty() { String::new() } else { format!(" → {}", esc(&c.url)) },
                chip = if c.status == "active" { "" } else { r#"<span class="chip draft">Hidden</span>"# },
                id = esc(&c.id),
                fields = fields(Some(c)),
                del = svg("delete"),
                check = svg("check"),
            )
        })
        .collect();
    page_for_role(
        actor.role,
        "Creatives",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="dr-split"><div class="rise" style="--i:2"><p class="muted dr-lead">Shown in every affiliate's dashboard with copy-ready HTML that already carries their code.</p><div class="af-creatives">{cards}</div></div>
<form class="card padded rise" style="--i:3" method="post" action="{CREATIVES}"><div class="section" style="margin-top:0">Add a creative</div>{new}<button class="btn" type="submit">{add} Add creative</button></form></div>"#,
            head = crate::tools::tool_head_back("affiliates", BASE, None, ""),
            tabs = tabs_for(&state, "creatives", &actor).await,
            banner = flash_banner(&q),
            cards = if list.is_empty() { r#"<div class="card padded"><p class="muted" style="margin:0">No creatives yet. Add a banner or two in the sizes affiliates ask for (300×250, 728×90) and a few text links.</p></div>"#.to_string() } else { cards },
            new = fields(None),
            add = svg("add"),
        ),
        true,
    )
    .into_response()
}

fn fields(c: Option<&repo::Creative>) -> String {
    let kind = c.map(|c| c.kind.as_str()).unwrap_or("image");
    format!(
        r#"<label class="field"><input name="name" value="{n}" required maxlength="120" placeholder=" "><span>Name — e.g. Spring sale 300×250</span></label>
<label class="field fixed"><select name="kind"><option value="image"{a}>Banner image</option><option value="text"{b}>Text link</option></select><span>Kind</span>{caret}</label>
<label class="field"><input name="image" value="{img}" maxlength="500" placeholder=" "><span>Image address (for a banner)</span></label>
<label class="field"><input name="text" value="{t}" maxlength="1000" placeholder=" "><span>Link text (for a text link)</span></label>
<label class="field"><input name="url" value="{u}" maxlength="500" placeholder=" "><span>Landing page — a path like /shop/ (blank: home)</span></label>
<label class="ec-check"><input type="checkbox" name="status" value="hidden"{h}> Hidden from affiliates</label>"#,
        n = esc(c.map(|c| c.name.as_str()).unwrap_or("")),
        a = if kind == "image" { " selected" } else { "" },
        b = if kind == "text" { " selected" } else { "" },
        caret = SELECT_CARET,
        img = esc(c.map(|c| c.image.as_str()).unwrap_or("")),
        t = esc(c.map(|c| c.text.as_str()).unwrap_or("")),
        u = esc(c.map(|c| c.url.as_str()).unwrap_or("")),
        h = if c.is_some_and(|c| c.status != "active") { " checked" } else { "" },
    )
}

pub(crate) async fn creative_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    match rules::CreativeInput::from_form(&form) {
        Ok(i) => match repo::save_creative(&state.db, None, &i).await {
            Ok(_) => flash_to(CREATIVES, "ok", "Creative added."),
            Err(_) => flash_to(CREATIVES, "error", "That could not be saved."),
        },
        Err(m) => flash_to(CREATIVES, "error", &m),
    }
}

pub(crate) async fn creative_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || repo::find_creative(&state.db, &id).await.is_none() {
        return flash_to(CREATIVES, "error", "That creative could not be found.");
    }
    match rules::CreativeInput::from_form(&form) {
        Ok(i) => match repo::save_creative(&state.db, Some(&id), &i).await {
            Ok(_) => flash_to(CREATIVES, "ok", "Saved."),
            Err(_) => flash_to(CREATIVES, "error", "That could not be saved."),
        },
        Err(m) => flash_to(CREATIVES, "error", &m),
    }
}

pub(crate) async fn creative_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if vuuut_core::ids::is_objectid(&id) {
        let _ = repo::delete_creative(&state.db, &id).await;
    }
    flash_to(CREATIVES, "ok", "Creative deleted.")
}

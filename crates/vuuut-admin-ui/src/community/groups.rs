//! Groups, for staff: the list, and one group — its details, privacy,
//! colour, pictures, whether it is featured or archived, and its people.
//! Members also start and run groups from the community itself; this is
//! where the site's team can step in.

use super::*;

const GROUPS: &str = "/vuuut/networks/groups/";

pub(crate) async fn groups_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let search = vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 80);
    let list = repo::groups(&state.db, Some(&search), false, None).await;
    let owners: Vec<String> = list.iter().filter_map(|g| g.created_by.clone()).collect();
    let people = repo::profiles_by_ids(&state.db, &owners).await;
    let rows: String = list.iter().map(|g| format!(
        r#"<div class="row dr-listing">{thumb}<div class="body"><span class="title"><a href="{GROUPS}{id}/">{n}</a> <span class="chip tonal">{privacy}</span>{feat}{arch}</span>
<span class="detail">{m} · {p} · started by {owner}</span></div><div class="trailing"><a class="icon-btn" href="{GROUPS}{id}/" title="Edit">{edit}</a></div></div>"#,
        thumb = if g.avatar.is_empty() { format!(r#"<span class="ic tint-{}">{}</span>"#, esc(&g.tint), svg("group")) } else { format!(r#"<img class="dr-thumb" src="{}" alt="" loading="lazy">"#, esc(&g.avatar)) },
        id = esc(&g.id),
        n = esc(&g.name),
        privacy = esc(&g.privacy),
        feat = if g.featured != 0 { r#" <span class="chip published">Featured</span>"# } else { "" },
        arch = if g.status != "active" { r#" <span class="chip draft">Archived</span>"# } else { "" },
        m = countable(g.member_count, "member"),
        p = countable(g.post_count, "post"),
        owner = esc(&g.created_by.as_ref().and_then(|o| people.get(o)).map(|p| format!("@{}", p.handle)).unwrap_or_else(|| "the site".into())),
        edit = svg("edit"),
    )).collect();
    page_for_role(
        actor.role,
        "Community groups",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}<form class="ev-search rise" style="--i:2;margin:16px 0 12px;max-width:360px" method="get" action="{GROUPS}"><label class="field" style="margin:0"><input name="q" value="{qv}" placeholder=" " maxlength="80"><span>Search groups</span></label></form>
<div class="rise" style="--i:3">{body}</div>"#,
            head = crate::tools::tool_head_back("communities", BASE, None, &format!(r#"<a class="btn" href="{GROUPS}new/">{} New group</a>"#, svg("add"))),
            tabs = tabs_for(&state, "groups", &actor).await,
            banner = flash_banner(&q),
            qv = esc(&search),
            body = if rows.is_empty() { format!(r#"<div class="card padded"><p class="muted" style="margin:0 0 12px">No groups yet.</p><a class="btn" href="{GROUPS}new/">{} New group</a></div>"#, svg("add")) } else { format!(r#"<div class="card rows">{rows}</div>"#) },
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn group_new(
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

pub(crate) async fn group_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(g) = (if vuuut_core::ids::is_objectid(&id) { repo::find_group(&state.db, &id).await } else { None })
    else {
        return not_found_page_for(actor.role, &actor.user, "That group could not be found.");
    };
    editor(&state, &actor, Some(g), &q).await
}

fn field(name: &str, label: &str, value: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

async fn editor(state: &AppState, actor: &Actor, g: Option<repo::Group>, q: &HashMap<String, String>) -> Response {
    let s = community_settings(state);
    let val = |f: fn(&repo::Group) -> &str| g.as_ref().map(f).unwrap_or("").to_string();
    let action = match &g {
        Some(g) => format!("{GROUPS}{}/", esc(&g.id)),
        None => format!("{GROUPS}new/"),
    };
    let privacy: String = rules::Privacy::ALL
        .iter()
        .map(|p| {
            format!(
                r#"<option value="{k}"{s}>{l}</option>"#,
                k = p.key(),
                s = if p.key() == g.as_ref().map(|g| g.privacy.as_str()).unwrap_or("public") {
                    " selected"
                } else {
                    ""
                },
                l = esc(p.label())
            )
        })
        .collect();
    let tints: String = rules::TINTS
        .iter()
        .map(|t| {
            format!(
                r#"<option value="{t}"{s}>{l}</option>"#,
                s = if *t == g.as_ref().map(|g| g.tint.as_str()).unwrap_or("blue") { " selected" } else { "" },
                l = t[..1].to_uppercase() + &t[1..]
            )
        })
        .collect();
    let people = match &g {
        Some(g) => {
            let ms = repo::group_members(&state.db, &g.id, None).await;
            let ids: Vec<String> = ms.iter().map(|m| m.member_id.clone()).collect();
            let ps = repo::profiles_by_ids(&state.db, &ids).await;
            let rows: String = ms.iter().filter_map(|m| ps.get(&m.member_id).map(|p| (m, p))).map(|(m, p)| format!(
                r#"<div class="row dr-listing">{av}<div class="body"><span class="title">{n} <span class="muted">@{h}</span></span><span class="detail">{role} · {st}</span></div></div>"#,
                av = avatar(Some(p)), n = esc(&p.display_name), h = esc(&p.handle), role = esc(m.role().label()), st = esc(&m.status),
            )).collect();
            format!(
                r#"<div class="section">People · {}</div>{}"#,
                ms.len(),
                if rows.is_empty() {
                    r#"<div class="card padded"><p class="muted" style="margin:0">Nobody yet.</p></div>"#.to_string()
                } else {
                    format!(r#"<div class="card rows">{rows}</div>"#)
                }
            )
        }
        None => String::new(),
    };
    let heading = g.as_ref().map(|g| g.name.clone()).unwrap_or_else(|| "New group".into());
    page_for_role(
        actor.role,
        &heading,
        "tools",
        Some(&actor.user),
        &format!(
            r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="{GROUPS}" title="Back to groups">{back}</a><div><h1>{h}</h1><p class="sub">{sub}</p></div>
<div class="actions">{view}<button class="btn" type="submit" form="cm-group">{check} {save}</button></div></header>{banner}
<div class="dr-split rise" style="--i:2"><div><form id="cm-group" class="card padded" method="post" action="{action}">
{name}<label class="field"><textarea name="description" rows="4" placeholder=" " maxlength="2000">{desc}</textarea><span>What it's about</span></label>
<div class="ec-grid2"><label class="field fixed"><select name="privacy">{privacy}</select><span>Privacy</span>{SELECT_CARET}</label><label class="field fixed"><select name="tint">{tints}</select><span>Colour</span>{SELECT_CARET}</label></div>
{avatar}{cover}{slug}
<div class="ec-grid2"><label class="field fixed"><select name="status"><option value="active"{act}>Active</option><option value="archived"{arc}>Archived — read only</option></select><span>Status</span>{SELECT_CARET}</label>
<label class="ec-check" style="align-self:center"><input type="checkbox" name="featured" value="1"{feat}> Feature at the top of Groups</label></div></form>
{del}</div><div>{people}</div></div>"#,
            back = svg("chevron"),
            h = esc(&heading),
            sub = esc(&g.as_ref().map(|g| format!("{} · {}", countable(g.member_count, "member"), countable(g.post_count, "post"))).unwrap_or_else(|| "A space for members around a shared interest.".into())),
            view = g.as_ref().filter(|_| s.enabled).map(|g| format!(r#"<a class="btn text" href="{}" target="_blank" rel="noopener">{} View</a>"#, public_href(&s, &format!("/community/groups/{}/", g.slug)), svg("open"))).unwrap_or_default(),
            check = svg("check"),
            save = if g.is_some() { "Save" } else { "Create group" },
            banner = flash_banner(q),
            name = field("name", "Name", &val(|g| &g.name), r#" required maxlength="120""#),
            desc = esc(&val(|g| &g.description)),
            avatar = field("avatar", "Picture (image address)", &val(|g| &g.avatar), r#" maxlength="500""#),
            cover = field("cover", "Cover (image address)", &val(|g| &g.cover), r#" maxlength="500""#),
            slug = field("slug", "Address", &val(|g| &g.slug), r#" maxlength="120" pattern="[A-Za-z0-9\-]*""#),
            act = if g.as_ref().is_none_or(|g| g.status == "active") { " selected" } else { "" },
            arc = if g.as_ref().is_some_and(|g| g.status != "active") { " selected" } else { "" },
            feat = if g.as_ref().is_some_and(|g| g.featured != 0) { " checked" } else { "" },
            del = g.as_ref().map(|g| format!(r#"<form method="post" action="{GROUPS}{}/delete/" data-confirm="Delete {}?|Its posts, comments and memberships are deleted with it." style="margin-top:12px"><button class="btn text danger" type="submit">{} Delete group</button></form>"#, esc(&g.id), esc(&g.name), svg("delete"))).unwrap_or_default(),
        ),
        true,
    )
    .into_response()
}

async fn save(state: &AppState, id: Option<&str>, form: &HashMap<String, String>) -> Result<String, String> {
    let input = rules::GroupInput::from_form(form)?;
    let id =
        repo::save_group(&state.db, id, &input, None).await.map_err(|_| "The group could not be saved.".to_string())?;
    let status = if form.get("status").map(String::as_str) == Some("archived") { "archived" } else { "active" };
    repo::set_group_flags(&state.db, &id, status, form.get("featured").is_some_and(|v| v == "1"))
        .await
        .map_err(|_| "The group could not be saved.".to_string())?;
    Ok(id)
}

pub(crate) async fn group_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    match save(&state, None, &form).await {
        Ok(id) => flash_to(&format!("{GROUPS}{id}/"), "ok", "Group created."),
        Err(m) => flash_to(&format!("{GROUPS}new/"), "error", &m),
    }
}

pub(crate) async fn group_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || repo::find_group(&state.db, &id).await.is_none() {
        return flash_to(GROUPS, "error", "That group could not be found.");
    }
    match save(&state, Some(&id), &form).await {
        Ok(_) => flash_to(&format!("{GROUPS}{id}/"), "ok", "Saved."),
        Err(m) => flash_to(&format!("{GROUPS}{id}/"), "error", &m),
    }
}

pub(crate) async fn group_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) {
        return flash_to(GROUPS, "error", "That group could not be found.");
    }
    let _ = repo::close_reports(&state.db, "group", &id, "resolved", "Group deleted").await;
    match repo::delete_group(&state.db, &id).await {
        Ok(()) => flash_to(GROUPS, "ok", "Group deleted."),
        Err(_) => flash_to(GROUPS, "error", "That could not be deleted."),
    }
}

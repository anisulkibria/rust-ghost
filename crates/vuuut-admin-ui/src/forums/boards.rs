//! Structure: the board's categories, forums and subforums — their order,
//! who reads and posts in each, the Q&A layout, locking and per-forum
//! moderation.
//!
//! The tree is at most three deep: a category holds forums, and a forum may
//! hold subforums. A category is never inside anything; a subforum never
//! holds another. Every parent a form names is checked against that before
//! it is saved.

use super::*;

const BOARDS: &str = "/vuuut/forums/boards/";

pub(crate) async fn boards_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = forum_settings(&state);
    let tree = repo::all_forums(&state.db).await;
    let row = |f: &repo::Forum, depth: usize| -> String {
        let access = rules::Access::from_key(&f.read_access);
        let posting = rules::PostAccess::from_key(&f.post_access);
        format!(
            r#"<div class="row dr-listing fo-row" style="--depth:{depth}"><input class="fo-pos" type="number" name="pos_{id}" value="{pos}" form="fo-order" aria-label="Position" title="Position — lower comes first"><span class="ic tint-{tint}">{icon}</span>
<div class="body"><span class="title"><a href="{BOARDS}{id}/">{name}</a>{badges}</span><span class="detail">{detail}</span></div>
<div class="trailing dr-actions">{view}<a class="icon-btn" href="{BOARDS}{id}/" title="Edit">{edit}</a></div></div>"#,
            id = esc(&f.id),
            pos = f.position,
            tint = esc(&f.tint),
            icon = if f.icon.is_empty() {
                svg(if f.is_category() { "folder" } else { "forum" }).to_string()
            } else {
                esc(&f.icon)
            },
            name = esc(&f.name),
            badges = format_args!(
                "{}{}{}{}{}",
                if f.is_category() {
                    r#" <span class="chip tonal">Category</span>"#
                } else if depth > 1 {
                    r#" <span class="chip tonal">Subforum</span>"#
                } else {
                    ""
                },
                access.badge().map(|b| format!(r#" <span class="chip draft">🔒 {b}</span>"#)).unwrap_or_default(),
                if posting != rules::PostAccess::Members && !f.is_category() {
                    format!(r#" <span class="chip draft">Posts: {}</span>"#, esc(posting.label()))
                } else {
                    String::new()
                },
                if f.qa() && !f.is_category() { r#" <span class="chip published">Q&amp;A</span>"# } else { "" },
                if f.locked != 0 { r#" <span class="chip error">Locked</span>"# } else { "" },
            ),
            detail = if f.is_category() {
                esc(&f.description)
            } else {
                format!(
                    "{} · {} · /{}",
                    countable(f.topic_count, "topic"),
                    countable(f.post_count, "post"),
                    esc(s.paths.public_path(&format!("/forums/f/{}/", f.slug)).trim_start_matches('/'))
                )
            },
            view = if f.is_category() || !s.enabled {
                String::new()
            } else {
                format!(
                    r#"<a class="btn text small" href="{}" target="_blank" rel="noopener">{}</a>"#,
                    public_href(&s, &format!("/forums/f/{}/", f.slug)),
                    svg("open")
                )
            },
            edit = svg("edit"),
        )
    };
    // Walk the tree in display order: loose forums, then each category.
    let mut rows = String::new();
    let children =
        |id: Option<&str>| -> Vec<&repo::Forum> { tree.iter().filter(|f| f.parent_id.as_deref() == id).collect() };
    for f in children(None).into_iter().filter(|f| !f.is_category()) {
        rows.push_str(&row(f, 0));
        for sub in children(Some(&f.id)) {
            rows.push_str(&row(sub, 1));
        }
    }
    for cat in children(None).into_iter().filter(|f| f.is_category()) {
        rows.push_str(&row(cat, 0));
        for f in children(Some(&cat.id)) {
            rows.push_str(&row(f, 1));
            for sub in children(Some(&f.id)) {
                rows.push_str(&row(sub, 2));
            }
        }
    }
    // Anything orphaned by a hand edit still shows, so it can be fixed.
    let shown: Vec<&str> = rows.match_indices("pos_").map(|(i, _)| &rows[i + 4..i + 28]).collect();
    let orphans: String = tree.iter().filter(|f| !shown.contains(&f.id.as_str())).map(|f| row(f, 0)).collect();
    rows.push_str(&orphans);
    page_for_role(
        actor.role,
        "Forum structure",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<p class="muted dr-lead rise" style="--i:2">Categories group forums on the board's front page; a forum can hold subforums. Change the numbers to reorder, then save the order.</p>
<form id="fo-order" method="post" action="{BOARDS}order/"></form>
<div class="rise" style="--i:3">{body}</div>"#,
            head = crate::tools::tool_head_back("forums", BASE, None, &format!(
                r#"{save}<a class="btn tonal" href="{BOARDS}new/?kind=category">{add} New category</a><a class="btn" href="{BOARDS}new/">{add} New forum</a>"#,
                save = if tree.is_empty() { String::new() } else { format!(r#"<button class="btn text" type="submit" form="fo-order">{} Save order</button>"#, svg("check")) },
                add = svg("add"),
            )),
            tabs = tabs_for(&state, "boards", &actor).await,
            banner = flash_banner(&q),
            body = if rows.is_empty() { format!(r#"<div class="card padded"><p class="muted" style="margin:0 0 12px">No categories or forums yet.</p><a class="btn" href="{BOARDS}new/?kind=category">{} New category</a></div>"#, svg("add")) } else { format!(r#"<div class="card rows fo-tree">{rows}</div>"#) },
        ),
        true,
    )
    .into_response()
}

pub(crate) async fn boards_order(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    for (k, v) in &form {
        if let (Some(id), Ok(pos)) = (k.strip_prefix("pos_"), v.trim().parse::<i64>()) {
            if vuuut_core::ids::is_objectid(id) {
                let _ = repo::set_forum_position(&state.db, id, pos.clamp(-9999, 9999)).await;
            }
        }
    }
    flash_to(BOARDS, "ok", "Order saved.")
}

pub(crate) async fn board_new(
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

pub(crate) async fn board_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(f) = (if vuuut_core::ids::is_objectid(&id) { repo::find_forum(&state.db, &id).await } else { None })
    else {
        return not_found_page_for(actor.role, &actor.user, "That forum could not be found.");
    };
    editor(&state, &actor, Some(f), &q).await
}

fn field(name: &str, label: &str, value: &str, extra: &str) -> String {
    format!(
        r#"<label class="field"><input name="{name}" value="{v}" placeholder=" "{extra}><span>{l}</span></label>"#,
        v = esc(value),
        l = esc(label)
    )
}

fn options<T: Copy + PartialEq>(
    all: &[T],
    key: impl Fn(T) -> &'static str,
    label: impl Fn(T) -> &'static str,
    current: &str,
) -> String {
    all.iter()
        .map(|x| {
            format!(
                r#"<option value="{k}"{s}>{l}</option>"#,
                k = key(*x),
                s = if key(*x) == current { " selected" } else { "" },
                l = esc(label(*x))
            )
        })
        .collect()
}

async fn editor(state: &AppState, actor: &Actor, f: Option<repo::Forum>, q: &HashMap<String, String>) -> Response {
    let s = forum_settings(state);
    let tree = repo::all_forums(&state.db).await;
    let kind = f.as_ref().map(|f| f.kind.clone()).unwrap_or_else(|| {
        if q.get("kind").map(String::as_str) == Some("category") {
            "category".into()
        } else {
            "forum".into()
        }
    });
    let is_cat = kind == "category";
    let val = |g: fn(&repo::Forum) -> &str| f.as_ref().map(g).unwrap_or("").to_string();
    let action = match &f {
        Some(f) => format!("{BOARDS}{}/", esc(&f.id)),
        None => format!("{BOARDS}new/"),
    };
    let current_parent =
        f.as_ref().and_then(|f| f.parent_id.clone()).or_else(|| q.get("parent").cloned()).unwrap_or_default();
    // Parents a forum may have: a category, or a forum that is not itself a subforum.
    let parents: String = tree
        .iter()
        .filter(|p| {
            f.as_ref().is_none_or(|me| p.id != me.id && p.parent_id.as_deref() != Some(me.id.as_str()))
                && (p.is_category()
                    || p.parent_id
                        .as_ref()
                        .and_then(|pp| tree.iter().find(|x| &x.id == pp))
                        .is_none_or(|pp| pp.is_category()))
        })
        .map(|p| {
            format!(
                r#"<option value="{}"{}>{}{}</option>"#,
                esc(&p.id),
                if p.id == current_parent { " selected" } else { "" },
                if p.is_category() { "" } else { "↳ " },
                esc(&p.name)
            )
        })
        .collect();
    let tints: String = rules::TINTS
        .iter()
        .map(|t| {
            format!(
                r#"<option value="{t}"{s}>{l}</option>"#,
                s = if *t == f.as_ref().map(|f| f.tint.as_str()).unwrap_or("blue") { " selected" } else { "" },
                l = t[..1].to_uppercase() + &t[1..]
            )
        })
        .collect();
    let heading = f.as_ref().map(|f| f.name.clone()).unwrap_or_else(|| {
        if is_cat {
            "New category".into()
        } else {
            "New forum".into()
        }
    });
    let forum_fields = if is_cat {
        format!(
            r#"<div class="ec-grid2"><label class="field fixed"><select name="read_access">{read}</select><span>Who can see it</span>{SELECT_CARET}</label><span></span></div>"#,
            read = options(
                rules::Access::ALL,
                |a| a.key(),
                |a| a.label(),
                f.as_ref().map(|f| f.read_access.as_str()).unwrap_or("everyone")
            ),
        )
    } else {
        format!(
            r#"<label class="field fixed"><select name="parent"><option value="">— None (top level) —</option>{parents}</select><span>Inside</span>{SELECT_CARET}</label>
<div class="ec-grid2"><label class="field fixed"><select name="read_access">{read}</select><span>Who can read</span>{SELECT_CARET}</label>
<label class="field fixed"><select name="post_access">{post}</select><span>Who can start topics and reply</span>{SELECT_CARET}</label></div>
<div class="ec-grid2"><label class="field fixed"><select name="layout">{layout}</select><span>Layout</span>{SELECT_CARET}</label>
<label class="field fixed"><select name="moderation">{moderation}</select><span>New posts</span>{SELECT_CARET}</label></div>
<label class="ec-check"><input type="checkbox" name="locked" value="1"{locked}> Locked — read only, except for moderators</label>"#,
            read = options(
                rules::Access::ALL,
                |a| a.key(),
                |a| a.label(),
                f.as_ref().map(|f| f.read_access.as_str()).unwrap_or("everyone")
            ),
            post = options(
                rules::PostAccess::ALL,
                |a| a.key(),
                |a| a.label(),
                f.as_ref().map(|f| f.post_access.as_str()).unwrap_or("members")
            ),
            layout = options(
                rules::Layout::ALL,
                |a| a.key(),
                |a| a.label(),
                f.as_ref().map(|f| f.layout.as_str()).unwrap_or("discussion")
            ),
            moderation = options(
                rules::ForumModeration::ALL,
                |a| a.key(),
                |a| a.label(),
                f.as_ref().map(|f| f.moderation.as_str()).unwrap_or("inherit")
            ),
            locked = if f.as_ref().is_some_and(|f| f.locked != 0) { " checked" } else { "" },
        )
    };
    let del = f.as_ref().map(|f| {
        let note = if f.is_category() { "The category must be empty first." } else if f.topic_count > 0 { "Every topic and post in it is deleted too." } else { "It has no topics." };
        format!(
            r#"<form method="post" action="{BOARDS}{}/delete/" data-confirm="Delete {}?|{note}" style="margin-top:12px"><button class="btn text danger" type="submit">{} Delete {}</button></form>"#,
            esc(&f.id), esc(&f.name), svg("delete"), if f.is_category() { "category" } else { "forum" },
        )
    }).unwrap_or_default();
    page_for_role(
        actor.role,
        &heading,
        "tools",
        Some(&actor.user),
        &format!(
            r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="{BOARDS}" title="Back to the structure">{back}</a><div><h1>{h}</h1><p class="sub">{sub}</p></div>
<div class="actions">{view}<button class="btn" type="submit" form="fo-board">{check} {save}</button></div></header>{banner}
<div class="dr-split rise" style="--i:2"><div><form id="fo-board" class="card padded" method="post" action="{action}"><input type="hidden" name="kind" value="{kind}">
<div class="ec-grid2">{name}{icon}</div>
<label class="field"><textarea name="description" rows="3" placeholder=" " maxlength="1000">{desc}</textarea><span>Description</span></label>
{forum_fields}
<div class="ec-grid2"><label class="field fixed"><select name="tint">{tints}</select><span>Colour</span>{SELECT_CARET}</label>{position}</div>
{slug}</form>{del}</div>
<div><div class="card padded"><b>{tip_h}</b><p class="muted">{tip}</p></div></div></div>"#,
            back = svg("chevron"),
            h = esc(&heading),
            sub = esc(&f.as_ref().map(|f| if f.is_category() { "A heading that groups forums on the board.".to_string() } else { format!("{} · {}", countable(f.topic_count, "topic"), countable(f.post_count, "post")) }).unwrap_or_else(|| if is_cat { "A heading that groups forums on the board.".into() } else { "A place for topics about one subject.".into() })),
            view = f.as_ref().filter(|f| s.enabled && !f.is_category()).map(|f| format!(r#"<a class="btn text" href="{}" target="_blank" rel="noopener">{} View</a>"#, public_href(&s, &format!("/forums/f/{}/", f.slug)), svg("open"))).unwrap_or_default(),
            check = svg("check"),
            save = if f.is_some() { "Save" } else if is_cat { "Create category" } else { "Create forum" },
            banner = flash_banner(q),
            name = field("name", "Name", &val(|f| &f.name), r#" required maxlength="120""#),
            icon = field("icon", "Icon (an emoji, optional)", &val(|f| &f.icon), r#" maxlength="8""#),
            desc = esc(&val(|f| &f.description)),
            position = field("position", "Position (lower comes first)", &f.as_ref().map(|f| f.position.to_string()).unwrap_or_else(|| (tree.len() as i64 * 10).to_string()), r#" type="number""#),
            slug = if is_cat { field("slug", "Anchor on the board page", &val(|f| &f.slug), r#" maxlength="80" pattern="[A-Za-z0-9\-]*""#) } else { field("slug", "Address", &val(|f| &f.slug), r#" maxlength="80" pattern="[A-Za-z0-9\-]*""#) },
            tip_h = if is_cat { "Categories" } else { "Access and layout" },
            tip = if is_cat {
                "Members see categories as headed boxes on the board's front page, each listing its forums with their topic and post counts and newest post. Restricting who can see a category hides every forum in it."
            } else {
                "“Who can read” also hides the forum from lists and search for everyone else. Moderators and staff always see everything. A Q&A forum lets the person who asked mark one reply as the accepted answer, shown at the top of the topic. “Moderators only” for posting makes an announcements forum."
            },
        ),
        true,
    )
    .into_response()
}

/// Is `parent` a valid parent for `kind` (and for the forum `me`, if it exists)?
fn valid_parent(tree: &[repo::Forum], kind: &str, parent: Option<&str>, me: Option<&str>) -> Result<(), &'static str> {
    let Some(pid) = parent else { return Ok(()) };
    if kind == "category" {
        return Err("A category can't be inside anything.");
    }
    let Some(p) = tree.iter().find(|f| f.id == pid) else { return Err("That parent could not be found.") };
    if Some(pid) == me {
        return Err("A forum can't be inside itself.");
    }
    if !p.is_category() {
        if p.parent_id.as_ref().and_then(|pp| tree.iter().find(|x| &x.id == pp)).is_some_and(|pp| !pp.is_category()) {
            return Err("Subforums can't hold other forums.");
        }
        if let Some(m) = me {
            if p.parent_id.as_deref() == Some(m) || tree.iter().any(|x| x.parent_id.as_deref() == Some(m)) {
                return Err("A forum with subforums can't become a subforum.");
            }
        }
    }
    Ok(())
}

async fn save(state: &AppState, id: Option<&str>, form: &HashMap<String, String>) -> Result<String, String> {
    let input = rules::ForumInput::from_form(form)?;
    let tree = repo::all_forums(&state.db).await;
    let kind = match id.and_then(|i| tree.iter().find(|f| f.id == i)) {
        Some(existing) => existing.kind.clone(),
        None => input.kind.clone(),
    };
    let input = rules::ForumInput { kind: kind.clone(), ..input };
    let parent = form.get("parent").map(String::as_str).filter(|p| !p.is_empty() && kind != "category");
    if parent.is_some_and(|p| !vuuut_core::ids::is_objectid(p)) {
        return Err("That parent could not be found.".into());
    }
    valid_parent(&tree, &kind, parent, id).map_err(str::to_string)?;
    repo::save_forum(&state.db, id, &input, parent).await.map_err(|e| {
        tracing::error!("forums: saving a forum failed: {}", e.message());
        "It could not be saved.".to_string()
    })
}

pub(crate) async fn board_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    match save(&state, None, &form).await {
        Ok(_) => flash_to(
            BOARDS,
            "ok",
            if form.get("kind").map(String::as_str) == Some("category") {
                "Category created."
            } else {
                "Forum created."
            },
        ),
        Err(m) => flash_to(
            &format!(
                "{BOARDS}new/?kind={}",
                if form.get("kind").map(String::as_str) == Some("category") { "category" } else { "forum" }
            ),
            "error",
            &m,
        ),
    }
}

pub(crate) async fn board_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || repo::find_forum(&state.db, &id).await.is_none() {
        return flash_to(BOARDS, "error", "That forum could not be found.");
    }
    match save(&state, Some(&id), &form).await {
        Ok(_) => flash_to(&format!("{BOARDS}{id}/"), "ok", "Saved."),
        Err(m) => flash_to(&format!("{BOARDS}{id}/"), "error", &m),
    }
}

pub(crate) async fn board_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(f) = (if vuuut_core::ids::is_objectid(&id) { repo::find_forum(&state.db, &id).await } else { None })
    else {
        return flash_to(BOARDS, "error", "That forum could not be found.");
    };
    if repo::child_count(&state.db, &f.id).await > 0 {
        return flash_to(
            &format!("{BOARDS}{id}/"),
            "error",
            if f.is_category() {
                "Move or delete the forums in this category first."
            } else {
                "Move or delete its subforums first."
            },
        );
    }
    match repo::delete_forum(&state.db, &f.id).await {
        Ok(()) => flash_to(BOARDS, "ok", &format!("{} deleted.", f.name)),
        Err(_) => flash_to(BOARDS, "error", "That could not be deleted."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(id: &str, kind: &str, parent: Option<&str>) -> repo::Forum {
        repo::Forum { id: id.into(), kind: kind.into(), parent_id: parent.map(str::to_string), ..Default::default() }
    }

    #[test]
    fn the_tree_stays_three_deep() {
        let tree = vec![
            f("cat", "category", None),
            f("top", "forum", Some("cat")),
            f("sub", "forum", Some("top")),
            f("loose", "forum", None),
        ];
        assert!(valid_parent(&tree, "forum", Some("cat"), None).is_ok());
        assert!(valid_parent(&tree, "forum", Some("top"), None).is_ok(), "a subforum");
        assert!(valid_parent(&tree, "forum", Some("sub"), None).is_err(), "no sub-subforums");
        assert!(valid_parent(&tree, "category", Some("cat"), None).is_err(), "categories are top level");
        assert!(valid_parent(&tree, "forum", Some("top"), Some("top")).is_err(), "not inside itself");
        assert!(
            valid_parent(&tree, "forum", Some("loose"), Some("top")).is_err(),
            "a forum with subforums stays a forum"
        );
        assert!(valid_parent(&tree, "forum", Some("nope"), None).is_err());
    }
}

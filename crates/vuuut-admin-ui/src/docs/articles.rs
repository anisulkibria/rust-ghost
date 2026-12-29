//! Documentation, Helpdesk and Updates: one list screen and one editor for
//! the three kinds of content.

use super::*;
use vuuut_core::docs::ArticleInput;
use vuuut_db::repos::docs::Body;

/// The largest form the editor posts.
pub(crate) const FORM_BYTES: usize = 4 * 1024 * 1024;

/// The kind's spaces, and the one `?space=` names or the first.
fn chosen<'a>(spaces: &'a [Space], kind: &str, wanted: Option<&String>) -> (Vec<&'a Space>, Option<&'a Space>) {
    let mine: Vec<&Space> = spaces.iter().filter(|s| s.kind == kind).collect();
    let one = wanted.and_then(|id| mine.iter().find(|s| &s.id == id)).or(mine.first()).copied();
    (mine, one)
}

// ---------------------------------------------------------------------------
// the list
// ---------------------------------------------------------------------------

fn article_row(s: &Space, a: &Article, section: Option<&Section>, sortable: bool) -> String {
    let check = format!(
        r#"<label class="row-check"><input type="checkbox" form="dc-bulk" name="id" value="{}" aria-label="Select {}"><span class="box">{}</span></label>"#,
        esc(&a.id),
        esc(&a.title),
        svg("check")
    );
    let state = if a.is_published() { "" } else { r#" <span class="chip draft">Draft</span>"# };
    let about = if s.is_updates() {
        let labels: Vec<&str> = rules::labels(&a.labels).iter().map(|l| l.1).collect();
        [
            day(&a.published_at),
            a.version.clone(),
            labels.join(", "),
            section.map(|x| x.name.clone()).unwrap_or_default(),
        ]
        .into_iter()
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
    } else {
        a.summary.clone()
    };
    let grip = if sortable {
        r#"<span class="dc-grip" data-dc-grip title="Drag to move" aria-hidden="true"></span>"#
    } else {
        ""
    };
    format!(
        r#"<div class="row dc-row" data-dc-item="{id}">{grip}{check}<div class="body"><span class="title"><a href="{href}">{title}</a>{state}</span><span class="detail">{about}</span></div>
<div class="trailing dc-nums"><span title="Views">{eye} {views}</span>{helpful}{moves}</div></div>"#,
        id = esc(&a.id),
        href = article_href(s, &a.id),
        title = esc(&a.title),
        about = esc(&about),
        eye = svg("eye"),
        views = a.views,
        helpful = if a.helpful + a.unhelpful == 0 {
            String::new()
        } else {
            format!(r#"<span title="Readers who found it helpful">{}</span>"#, esc(&helpful(a)))
        },
        moves = if sortable {
            format!(
                r#"<span class="dc-moves"><button type="button" class="icon-btn" data-dc-up title="Move up">{}</button><button type="button" class="icon-btn" data-dc-down title="Move down">{}</button></span>"#,
                svg("up"),
                svg("down")
            )
        } else {
            String::new()
        },
    )
}

pub(crate) async fn articles_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(word): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(kind) = kind_at(&word) else {
        return not_found_page_for(actor.role, &actor.user, "There is no such page.");
    };
    let k = rules::kind(kind);
    let home = kind_home(kind);
    let spaces = all_spaces(&state).await;
    let (mine, space) = chosen(&spaces, kind, q.get("space"));
    let Some(s) = space else {
        let body = format!(
            r#"{}{}<div class="card nb-empty"><p>There is no {} on this site.</p>{}</div>"#,
            crate::tools::tool_head("docs", None, ""),
            flash_banner(&q),
            esc(&k.1.to_lowercase()),
            if actor.role.is_admin() {
                format!(r#"<a class="btn tonal" href="{BASE}spaces/?new={kind}">{} Add it</a>"#, svg("add"))
            } else {
                String::new()
            }
        );
        return screen(&actor, k.1, body);
    };
    let sections = repo::sections(&state.db, Some(&s.id)).await;
    let mut all = repo::articles(&state.db, Some(&s.id)).await;
    if s.is_updates() {
        // Drafts have no day yet; they go first.
        all = repo::by_date(all);
        all.sort_by_key(|a| a.is_published());
    }
    let typed = q.get("q").cloned().unwrap_or_default();
    let status = q.get("status").map(String::as_str).unwrap_or("");
    let filtered = !typed.trim().is_empty() || matches!(status, "draft" | "published");
    let shown: Vec<&Article> = all
        .iter()
        .filter(|a| match status {
            "draft" => !a.is_published(),
            "published" => a.is_published(),
            _ => true,
        })
        .filter(|a| crate::search::finds(&typed, &[&a.title, &a.summary, &a.keywords, &a.version, &a.slug]))
        .collect();
    let arrange = !filtered && !s.is_updates();

    let picker = if mine.len() > 1 {
        format!(
            r#"<nav class="seg-bar" aria-label="Space">{}</nav>"#,
            mine.iter()
                .map(|x| format!(
                    r#"<a class="seg{}" href="{home}?space={}">{}</a>"#,
                    if x.id == s.id { " on" } else { "" },
                    esc(&x.id),
                    esc(&x.name)
                ))
                .collect::<String>()
        )
    } else {
        String::new()
    };
    let filters = format!(
        r#"<form class="nb-filters list-form" method="get" action="{home}"><input type="hidden" name="space" value="{sid}"><label class="field"><input type="search" name="q" value="{qv}" placeholder=" "><span>Search {name}</span></label>{status}<button class="btn tonal" type="submit">Filter</button></form>"#,
        sid = esc(&s.id),
        qv = esc(&typed),
        name = esc(&s.name),
        status = select(
            "status",
            "Show",
            &[
                (String::new(), format!("All ({})", all.len())),
                ("published".into(), "Published".into()),
                ("draft".into(), "Drafts".into())
            ],
            status
        ),
    );
    let bulk = format!(
        r#"<form id="dc-bulk" class="dc-bulk" method="post" action="{home}bulk/" data-dc-bulk hidden><input type="hidden" name="space" value="{sid}"><b data-dc-count></b>{to}<button class="btn small tonal" name="action" value="publish">Publish</button><button class="btn small tonal" name="action" value="draft">Make draft</button><button class="btn small tonal danger" name="action" value="delete" data-dc-ask="Delete the selected pages? Their feedback is deleted too. This cannot be undone.">Delete</button></form>"#,
        sid = esc(&s.id),
        to = if sections.is_empty() {
            String::new()
        } else {
            let opts: String = sections
                .iter()
                .map(|x| format!(r#"<option value="{}">{}</option>"#, esc(&x.id), esc(&x.name)))
                .collect();
            format!(
                r#"<span class="dc-to"><label class="field fixed"><select name="section_id"><option value="">No section</option>{opts}</select><span>Section</span>{SELECT_CARET}</label><button class="btn small tonal" name="action" value="move">Move</button></span>"#
            )
        }
    );
    let section_of = |a: &Article| sections.iter().find(|x| x.id == a.section_id);
    let list = if s.is_updates() || filtered {
        let rows: String = shown.iter().map(|a| article_row(s, a, section_of(a), false)).collect();
        if rows.is_empty() {
            format!(
                r#"<div class="card nb-empty"><p class="muted">{}</p></div>"#,
                if filtered { "Nothing matches." } else { "Nothing has been written yet." }
            )
        } else {
            format!(r#"<div class="card rows">{rows}</div>"#)
        }
    } else {
        let group = |x: Option<&Section>| -> String {
            let id = x.map(|x| x.id.as_str()).unwrap_or("");
            let rows: Vec<String> = shown
                .iter()
                .filter(|a| match x {
                    Some(x) => a.section_id == x.id,
                    // Pages whose section is gone are shown here, not lost.
                    None => section_of(a).is_none(),
                })
                .map(|a| article_row(s, a, x, true))
                .collect();
            if x.is_none() && rows.is_empty() && !sections.is_empty() {
                return format!(
                    r#"<div class="card rows dc-group dc-loose" data-dc-section="{id}" data-dc-empty></div>"#
                );
            }
            let head = match x {
                Some(x) => format!(
                    r#"<header class="dc-head"><div class="dc-head-line"><span class="dc-grip" data-dc-section-grip title="Drag to move" aria-hidden="true"></span><h2>{name}</h2><span class="muted">{n}</span><span class="dc-head-act"><button type="button" class="icon-btn" data-dc-section-up title="Move up">{up}</button><button type="button" class="icon-btn" data-dc-section-down title="Move down">{down}</button><a class="icon-btn" href="{home}new/?space={sid}&amp;section={id}" title="Add a page here">{add}</a></span></div>
<details class="dc-edit"><summary>{about}</summary><form method="post" action="{home}sections/" class="dc-section-form"><input type="hidden" name="space" value="{sid}"><input type="hidden" name="id" value="{id}">{fname}{fdesc}<div class="dc-form-act"><button class="btn small" type="submit">Save</button><button class="btn text small danger" type="submit" formaction="{home}sections/{id}/delete/" data-dc-ask="Delete this section? Its pages are kept, above the sections.">Delete section</button></div></form></details></header>"#,
                    name = esc(&x.name),
                    n = rows.len(),
                    up = svg("up"),
                    down = svg("down"),
                    add = svg("add"),
                    sid = esc(&s.id),
                    about = if x.description.is_empty() {
                        r#"<span class="dc-link">Rename or describe</span>"#.to_string()
                    } else {
                        format!(r#"{} <span class="dc-link">Edit</span>"#, esc(&x.description))
                    },
                    fname = input("name", "Name", &x.name, r#" required maxlength="80""#),
                    fdesc = input("description", "Description", &x.description, r#" maxlength="300""#),
                ),
                None if sections.is_empty() => String::new(),
                None => r#"<header class="dc-head"><div class="dc-head-line"><h2 class="muted">Without a section</h2></div></header>"#.into(),
            };
            format!(
                r#"<div class="card rows dc-group" data-dc-section="{id}"{}>{head}{}</div>"#,
                if rows.is_empty() { " data-dc-empty" } else { "" },
                rows.concat()
            )
        };
        let groups: String = std::iter::once(None).chain(sections.iter().map(Some)).map(group).collect();
        format!(r#"<div data-dc-arrange="{home}order/" data-space="{}">{groups}</div>"#, esc(&s.id))
    };
    let add_section = if filtered {
        String::new()
    } else {
        let existing: String = if s.is_updates() {
            sections
                .iter()
                .map(|x| {
                    format!(
                        r#"<form method="post" action="{home}sections/" class="dc-section-form dc-section-line"><input type="hidden" name="space" value="{sid}"><input type="hidden" name="id" value="{id}">{name}{desc}<button class="btn small tonal" type="submit">Save</button><button class="btn text small danger" type="submit" formaction="{home}sections/{id}/delete/" data-dc-ask="Delete this section? Its updates are kept.">Delete</button></form>"#,
                        sid = esc(&s.id),
                        id = esc(&x.id),
                        name = input("name", "Name", &x.name, r#" required maxlength="80""#),
                        desc = input("description", "Description", &x.description, r#" maxlength="300""#),
                    )
                })
                .collect()
        } else {
            String::new()
        };
        format!(
            r#"<div class="section">{title}</div><div class="card padded">{existing}<form method="post" action="{home}sections/" class="dc-section-form dc-section-line"><input type="hidden" name="space" value="{sid}">{name}{desc}<button class="btn small" type="submit">Add section</button></form>{hint}</div>"#,
            title = if s.is_updates() { "Sections" } else { "New section" },
            sid = esc(&s.id),
            name = input("name", "Name", "", r#" required maxlength="80""#),
            desc = input("description", "Description (optional)", "", r#" maxlength="300""#),
            hint = if s.is_updates() {
                r#"<p class="muted dc-hint">Optional. Use them for products, so readers can see the updates of just one.</p>"#
            } else {
                ""
            }
        )
    };
    let view = if vuuut_api::docs::settings(&state).enabled && s.visible {
        format!(
            r#"<a class="btn text" target="_blank" rel="noopener" href="{}">{} View</a>"#,
            esc(&s.link("")),
            svg("open")
        )
    } else {
        String::new()
    };
    let new = format!(r#"{view}<a class="btn" href="{home}new/?space={}">{} New {}</a>"#, esc(&s.id), svg("add"), k.2);
    let hidden = if s.visible || !vuuut_api::docs::settings(&state).enabled {
        String::new()
    } else {
        format!(
            r#"<div class="banner info">{}<span class="msg">“{}” is hidden, so none of this is on the site.</span></div>"#,
            svg("lock"),
            esc(&s.name)
        )
    };
    let body = format!(
        r#"{}{}{}{hidden}<div class="rise" style="--i:2">{picker}{filters}{bulk}</div>
<div class="dc-list rise{}" style="--i:3">{list}</div><p class="dc-saved" data-dc-saved role="status"></p>{add_section}"#,
        crate::tools::tool_head("docs", None, &new),
        flash_banner(&q),
        off_note(&state, &actor),
        if arrange { " dc-can-arrange" } else { "" },
    );
    screen(&actor, k.1, body)
}

/// POST `{kind}/order/` — the whole arrangement after a drag, as JSON:
/// `{"space": id, "sections": [{"id": id or "", "articles": [ids]}]}`.
pub(crate) async fn articles_order(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(_kind): Path<String>,
    axum::Json(body): axum::Json<serde_json::Value>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let space = body["space"].as_str().unwrap_or("").to_string();
    if !is_id(&space) {
        return StatusCode::UNPROCESSABLE_ENTITY.into_response();
    }
    let ids = |v: &serde_json::Value| -> Vec<String> {
        v.as_array().into_iter().flatten().filter_map(|x| x.as_str()).filter(|x| is_id(x)).map(str::to_string).collect()
    };
    let placed: Vec<(String, Vec<String>)> = body["sections"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| (x["id"].as_str().filter(|i| is_id(i)).unwrap_or("").to_string(), ids(&x["articles"])))
        .collect();
    let order: Vec<String> = placed.iter().map(|p| p.0.clone()).filter(|i| !i.is_empty()).collect();
    match repo::arrange(&state.db, &space, &order, &placed).await {
        Ok(()) => axum::Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => {
            tracing::error!("docs: arranging failed: {}", e.message());
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

pub(crate) async fn articles_bulk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(word): Path<String>,
    Form(f): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let get = |k: &str| f.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str()).unwrap_or("");
    let home = kind_home(kind_at(&word).unwrap_or("guide"));
    let back = if is_id(get("space")) { format!("{home}?space={}", get("space")) } else { home.to_string() };
    let all = repo::articles(&state.db, Some(get("space"))).await;
    let picked: Vec<&Article> = all.iter().filter(|a| f.iter().any(|(k, v)| k == "id" && v == &a.id)).collect();
    if picked.is_empty() {
        return flash_to(&back, "error", "Select some pages first.");
    }
    let action = get("action");
    if action == "move" {
        // At the end of the section, in the order they had.
        let to = get("section_id");
        let there = all.iter().filter(|a| a.section_id == to && !picked.iter().any(|p| p.id == a.id));
        let ids = there.map(|a| a.id.clone()).chain(picked.iter().map(|a| a.id.clone())).collect();
        return match repo::arrange(&state.db, get("space"), &[], &[(to.to_string(), ids)]).await {
            Ok(()) => flash_to(&back, "ok", &format!("Moved {}.", counted(picked.len(), "page"))),
            Err(_) => flash_to(&back, "error", "They could not be moved."),
        };
    }
    let mut n = 0;
    for a in &picked {
        let done = match action {
            "publish" => repo::set_published(&state.db, &a.id, true).await,
            "draft" => repo::set_published(&state.db, &a.id, false).await,
            "delete" => repo::delete(&state.db, &a.id).await,
            _ => return flash_to(&back, "error", "Choose what to do with them."),
        };
        n += done.is_ok() as usize;
    }
    let word = match action {
        "publish" => "Published",
        "draft" => "Made drafts of",
        _ => "Deleted",
    };
    flash_to(&back, "ok", &format!("{word} {}.", counted(n, "page")))
}

pub(crate) async fn section_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(word): Path<String>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let home = kind_home(kind_at(&word).unwrap_or("guide"));
    let Some(s) = all_spaces(&state).await.into_iter().find(|s| s.id == get("space")) else {
        return flash_to(home, "error", "That space could not be found.");
    };
    let back = format!("{home}?space={}", s.id);
    let name = vuuut_core::directory::clean(&get("name"), 80);
    if name.is_empty() {
        return flash_to(&back, "error", "A section needs a name.");
    }
    let id = get("id");
    if !id.is_empty() && repo::section(&state.db, &id).await.is_none_or(|x| x.board_id != s.id) {
        return flash_to(&back, "error", "That section could not be found.");
    }
    let x = Section {
        id: id.clone(),
        board_id: s.id.clone(),
        name,
        description: vuuut_core::directory::clean(&get("description"), 300),
        ..Default::default()
    };
    match repo::save_section(&state.db, &x).await {
        Ok(_) => flash_to(&back, "ok", if id.is_empty() { "Section added." } else { "Section saved." }),
        Err(e) => {
            tracing::error!("docs: saving a section failed: {}", e.message());
            flash_to(&back, "error", "That could not be saved.")
        }
    }
}

pub(crate) async fn section_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((word, id)): Path<(String, String)>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let home = kind_home(kind_at(&word).unwrap_or("guide"));
    let Some(x) = repo::section(&state.db, &id).await else {
        return flash_to(home, "error", "That section could not be found.");
    };
    let back = format!("{home}?space={}", x.board_id);
    match repo::delete_section(&state.db, &id).await {
        Ok(()) => flash_to(&back, "ok", &format!("“{}” is deleted. Its pages are kept.", x.name)),
        Err(_) => flash_to(&back, "error", "That could not be deleted."),
    }
}

// ---------------------------------------------------------------------------
// the editor
// ---------------------------------------------------------------------------

fn card(title: &str, body: &str) -> String {
    format!(r#"<section class="card padded ec-card"><h2 class="ec-card-title">{}</h2>{body}</section>"#, esc(title))
}

async fn editor(state: &AppState, actor: &Actor, s: &Space, a: &Article, q: &HashMap<String, String>) -> Response {
    let k = rules::kind(&s.kind);
    let home = kind_home(&s.kind);
    let new = a.id.is_empty();
    let sections = repo::sections(&state.db, None).await;
    let spaces = all_spaces(state).await;
    let lexical = Some(a.content_lexical.0.clone()).filter(|l| !l.trim().is_empty());
    let config = serde_json::json!({
        "lexical": lexical.map(|x| vuuut_core::url::base_assets(&vuuut_core::url::unbase_assets(&x))),
        "placeholder": match s.kind.as_str() {
            "help" => "Write the answer. Start with what fixes it, then explain why.",
            "updates" => "Say what changed, and what a customer can do now that they could not before.",
            _ => "Write the page. Headings become the “On this page” list.",
        },
        "siteUrl": state.site_url(),
        "siteTitle": state.settings.get_str("title").unwrap_or_default(),
        "siteDescription": state.settings.get_str("description").unwrap_or_default(),
        "membersEnabled": false,
        "stripeEnabled": false,
        "basePath": vuuut_core::url::subdir(),
        "unsplash": serde_json::Value::Null,
        "pinturaConfig": serde_json::Value::Null,
    });
    // Every space of the kind with its sections; one field says where it goes.
    let mut places = String::new();
    let mine: Vec<&Space> = spaces.iter().filter(|x| x.kind == s.kind).collect();
    for x in &mine {
        let opts: String = std::iter::once(("".to_string(), "No section".to_string()))
            .chain(sections.iter().filter(|c| c.board_id == x.id).map(|c| (c.id.clone(), c.name.clone())))
            .map(|(id, name)| {
                format!(
                    r#"<option value="{}:{id}"{}>{}</option>"#,
                    esc(&x.id),
                    if x.id == s.id && id == a.section_id { " selected" } else { "" },
                    esc(&name)
                )
            })
            .collect();
        places.push_str(&if mine.len() > 1 {
            format!(r#"<optgroup label="{}">{opts}</optgroup>"#, esc(&x.name))
        } else {
            opts
        });
    }
    let status = format!(
        r#"{}{}"#,
        select(
            "status",
            "Status",
            &[("published".into(), "Published".into()), ("draft".into(), "Draft, not on the site".into())],
            if a.is_published() { "published" } else { "draft" }
        ),
        format_args!(
            r#"<label class="field fixed"><select name="place">{places}</select><span>Section</span>{SELECT_CARET}</label><label class="ec-check"><input type="checkbox" name="featured" value="1"{}><span>Featured, for themes that show a few pages first</span></label>"#,
            if a.featured != 0 { " checked" } else { "" }
        ),
    );
    let update = if s.is_updates() {
        let on = rules::labels(&a.labels);
        let boxes: String = rules::LABELS
            .iter()
            .map(|(key, name)| {
                format!(
                    r#"<label class="ec-check"><input type="checkbox" name="labels" value="{key}"{}><span>{name}</span></label>"#,
                    if on.iter().any(|l| l.0 == *key) { " checked" } else { "" }
                )
            })
            .collect();
        card(
            "This update",
            &format!(
                r#"<label class="field fixed"><input type="date" name="date" value="{}"><span>Date (blank: the day it is published)</span></label>{}<div class="dc-labels">{boxes}</div>"#,
                esc(a.published_at.get(..10).unwrap_or("")),
                input("version", "Version, if it has one", &a.version, r#" maxlength="40" placeholder="2.4""#),
            ),
        )
    } else {
        String::new()
    };
    let find = card(
        "Finding it",
        &format!(
            r#"{}{}<p class="muted ec-hint">Add words people search with that the page does not use, such as an old name or an error message.</p>{}{}"#,
            input(
                "slug",
                "Address (blank: from the title)",
                &a.slug,
                r#" maxlength="100" pattern="[\p{L}\p{M}\p{N}\-]*""#
            ),
            input("keywords", "Extra search words", &a.keywords, &format!(r#" maxlength="{}""#, rules::MAX_KEYWORDS)),
            input("seo_title", "Title in search engines (optional)", &a.seo_title, r#" maxlength="191""#),
            input(
                "seo_description",
                "Description in search engines (optional)",
                &a.seo_description,
                r#" maxlength="400""#
            ),
        ),
    );
    let readers = if new {
        String::new()
    } else {
        let mut lines = format!("<li><b>{}</b> views</li>", a.views);
        if !s.is_updates() {
            lines.push_str(&format!(
                "<li><b>{}</b> found it helpful</li><li><b>{}</b> did not</li>",
                a.helpful, a.unhelpful
            ));
        }
        lines.push_str(&format!("<li>Last changed {}</li>", esc(&day(&a.updated_at))));
        card(
            "Readers",
            &format!(
                r#"<ul class="dc-facts">{lines}</ul><button class="btn text danger small" type="submit" form="dc-delete">{} Delete this {}</button>"#,
                svg("delete"),
                k.2
            ),
        )
    };
    let public = vuuut_api::docs::settings(state).enabled && s.visible && a.is_published();
    let view = if public && !new {
        format!(
            r#"<a class="btn text" href="{}" target="_blank" rel="noopener">{} View</a>"#,
            esc(&s.link(&format!("{}/", a.slug))),
            svg("open")
        )
    } else {
        String::new()
    };
    let action = if new { format!("{home}new/") } else { format!("{home}{}/", a.id) };
    let title_label = if s.kind == "help" { "Question" } else { "Title" };
    let body = format!(
        r#"<div class="ec"><style>html {{ font-size: 62.5%; }}</style>
{head}{banner}{delete}
<form id="dh-article" class="ec-edit" method="post" action="{action}">
<div class="ec-edit-main"><section class="card padded ec-card ec-titlecard">{title}{summary}
<div class="ec-sublabel">{label}</div>
<div class="ec-koenig"><div id="veditor-mount" data-config="{config}"></div></div>
<input type="hidden" name="content_lexical" id="ec-lexical" value="">
<div id="ec-desc-fallback"><label class="field"><textarea name="content_plain" rows="10" placeholder=" " readonly>{plain}</textarea><span>Content (the editor could not start)</span></label></div>
</section></div>
<aside class="ec-edit-side">{status}{update}{find}{readers}</aside></form></div>
<script src="{ASSETS}/react.js" defer></script>
<script src="{ASSETS}/react-jsx.js" defer></script>
<script src="{ASSETS}/react-dom.js" defer></script>
<script src="{ASSETS}/koenig-lexical.js" defer></script>
<script src="{ASSETS}/veditor-integrations.js" defer></script>
<script src="{ASSETS}/ecom-editor.js" defer></script>"#,
        head = crate::tools::tool_head_back(
            "docs",
            &format!("{home}?space={}", s.id),
            Some("dh-article"),
            &format!(r#"<span class="save-state" id="ec-save-state" aria-live="polite"></span>{view}"#)
        ),
        banner = flash_banner(q),
        delete = if new {
            String::new()
        } else {
            format!(
                r#"<form method="post" action="{home}{}/delete/" id="dc-delete" data-confirm="Delete “{}”|Its feedback is deleted too. This cannot be undone."></form>"#,
                a.id,
                esc(&a.title)
            )
        },
        title = input(
            "title",
            title_label,
            &a.title,
            &format!(r#" required maxlength="{}" id="ec-title""#, rules::MAX_TITLE)
        ),
        summary = input(
            "summary",
            "Summary, one line shown in lists and search",
            &a.summary,
            &format!(r#" maxlength="{}""#, rules::MAX_SUMMARY)
        ),
        label = if s.kind == "help" { "Answer" } else { "Content" },
        config = esc(&config.to_string()),
        plain = esc(&a.content_text.0),
        status = card("Publish", &status),
    );
    screen(actor, if new { "New" } else { &a.title }, body)
}

pub(crate) async fn article_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(word): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let kind = kind_at(&word).unwrap_or("guide");
    let spaces = all_spaces(&state).await;
    let (_, Some(s)) = chosen(&spaces, kind, q.get("space")) else {
        return flash_to(kind_home(kind), "error", "Add the space first.");
    };
    let a = Article {
        status: "draft".into(),
        section_id: q.get("section").filter(|i| is_id(i)).cloned().unwrap_or_default(),
        ..Default::default()
    };
    editor(&state, &actor, s, &a, &q).await
}

pub(crate) async fn article_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((word, id)): Path<(String, String)>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let found = if is_id(&id) { repo::find(&state.db, &id).await } else { None };
    let spaces = all_spaces(&state).await;
    let Some((a, s)) = found.and_then(|a| spaces.iter().find(|s| s.id == a.space_id).map(|s| (a, s))) else {
        return not_found_page_for(actor.role, &actor.user, "That page could not be found.");
    };
    // A space can change its kind; its articles are then edited elsewhere.
    if kind_at(&word) != Some(rules::kind(&s.kind).0) {
        return Redirect::to(&article_href(s, &a.id)).into_response();
    }
    editor(&state, &actor, s, &a, &q).await
}

/// What the form says, and which space it goes to.
async fn from_form(
    state: &AppState,
    f: &[(String, String)],
    kind: &str,
    had: Option<&Article>,
) -> Result<(Space, ArticleInput, Body), String> {
    let get = |k: &str| f.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or_default();
    let place = get("place");
    let (space, section) = place.split_once(':').unwrap_or((&place, ""));
    let s = all_spaces(state)
        .await
        .into_iter()
        .find(|s| s.id == space && s.kind == kind)
        .ok_or("Choose where the page goes.")?;
    let labels = f.iter().filter(|(k, _)| k == "labels").map(|(_, v)| v.as_str()).collect::<Vec<_>>().join(",");
    let input = ArticleInput::from_form(|k| match k {
        "section_id" => section.to_string(),
        "labels" => labels.clone(),
        // Typed as a day; keep the time an update already has on it.
        "date" => match had {
            Some(a) if !a.published_at.is_empty() && a.published_at.get(..10) == Some(get("date").as_str()) => {
                a.published_at.clone()
            }
            _ => get("date"),
        },
        k => get(k),
    })?;
    // A form without the editor keeps the content it had.
    let lexical = get("content_lexical");
    let body = if lexical.trim().starts_with('{') {
        let lexical = vuuut_core::url::unbase_assets(&lexical);
        let body = vuuut_api::docs::body(&lexical);
        if lexical.len() > rules::MAX_BODY || body.html.len() > rules::MAX_BODY {
            return Err("The page is too long. Split it into two.".into());
        }
        body
    } else {
        had.map(|a| Body {
            lexical: a.content_lexical.0.clone(),
            html: a.content_html.0.clone(),
            text: a.content_text.0.clone(),
        })
        .unwrap_or_default()
    };
    Ok((s, input, body))
}

pub(crate) async fn article_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(word): Path<String>,
    Form(f): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let kind = kind_at(&word).unwrap_or("guide");
    let (s, input, body) = match from_form(&state, &f, kind, None).await {
        Ok(x) => x,
        Err(m) => return flash_to(&format!("{}new/", kind_home(kind)), "error", &m),
    };
    match repo::save(&state.db, None, &s.id, &input, &body).await {
        Ok(id) => {
            flash_to(&article_href(&s, &id), "ok", if input.published { "Published." } else { "Saved as a draft." })
        }
        Err(e) => {
            tracing::error!("docs: creating an article failed: {}", e.message());
            flash_to(&format!("{}new/", kind_home(kind)), "error", "That could not be saved.")
        }
    }
}

pub(crate) async fn article_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((word, id)): Path<(String, String)>,
    Form(f): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let kind = kind_at(&word).unwrap_or("guide");
    let back = format!("{}{id}/", kind_home(kind));
    let Some(had) = (if is_id(&id) { repo::find(&state.db, &id).await } else { None }) else {
        return flash_to(kind_home(kind), "error", "That page could not be found.");
    };
    let (s, input, body) = match from_form(&state, &f, kind, Some(&had)).await {
        Ok(x) => x,
        Err(m) => return flash_to(&back, "error", &m),
    };
    match repo::save(&state.db, Some(&id), &s.id, &input, &body).await {
        Ok(_) => flash_to(
            &back,
            "ok",
            match (had.is_published(), input.published) {
                (false, true) => "Published.",
                (true, false) => "It is a draft now, and off the site.",
                _ => "Saved.",
            },
        ),
        Err(e) => {
            tracing::error!("docs: saving {id} failed: {}", e.message());
            flash_to(&back, "error", "That could not be saved.")
        }
    }
}

pub(crate) async fn article_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((word, id)): Path<(String, String)>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let home = kind_home(kind_at(&word).unwrap_or("guide"));
    let Some(a) = (if is_id(&id) { repo::find(&state.db, &id).await } else { None }) else {
        return flash_to(home, "error", "That page could not be found.");
    };
    match repo::delete(&state.db, &id).await {
        Ok(()) => flash_to(&format!("{home}?space={}", a.space_id), "ok", &format!("“{}” is deleted.", a.title)),
        Err(_) => flash_to(home, "error", "That could not be deleted."),
    }
}

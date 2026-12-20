//! Help articles: short answers the widget's search finds before a visitor
//! writes — a help centre inside the chat. Plain text; blank lines make
//! paragraphs and web addresses become links (`render_text`, as messages).

use super::*;

pub(crate) async fn articles_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = sp_settings(&state);
    let list = repo::articles(&state.db, false).await;
    let mut by_cat: Vec<(String, Vec<&repo::Article>)> = Vec::new();
    for a in &list {
        let cat = if a.category.is_empty() { "General".to_string() } else { a.category.clone() };
        match by_cat.iter_mut().find(|(c, _)| *c == cat) {
            Some((_, v)) => v.push(a),
            None => by_cat.push((cat, vec![a])),
        }
    }
    let body = if list.is_empty() {
        format!(
            r#"<div class="card padded lm-empty"><span class="ic tint-blue">{}</span><h3>No help articles yet</h3><p class="muted">Answer the common questions once — opening hours, shipping, refunds — and visitors find them in the widget before they write.</p>
<div class="lm-empty-actions"><a class="btn" href="{ARTICLES}new/">{} New article</a></div></div>"#,
            svg("notes"),
            svg("add")
        )
    } else {
        by_cat
            .iter()
            .map(|(cat, items)| {
                format!(
                    r#"<div class="section">{}</div><div class="card rows">{}</div>"#,
                    esc(cat),
                    items
                        .iter()
                        .map(|a| {
                            let votes = a.helpful + a.unhelpful;
                            format!(
                                r#"<div class="row"><span class="ic tint-blue">{ic}</span><div class="body"><span class="title"><a href="{ARTICLES}{id}/">{t}</a>{draft}</span><span class="detail">{ex}</span></div>
<div class="trailing af-nums"><span>{views}<small>views</small></span><span>{help}<small>helpful</small></span></div></div>"#,
                                ic = svg("notes"),
                                id = esc(&a.id),
                                t = esc(&a.title),
                                draft = if a.is_published() { "" } else { r#" <span class="chip draft">Draft</span>"# },
                                ex = esc(&rules::preview(&a.body)),
                                views = a.views,
                                help = if votes > 0 { format!("{}%", a.helpful * 100 / votes) } else { "—".into() },
                            )
                        })
                        .collect::<String>()
                )
            })
            .collect()
    };
    page_for_role(
        actor.role,
        "Help articles · Live Chat",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}{off}<div class="rise" style="--i:2">{body}</div>"#,
            head = crate::tools::tool_head_back("support", BASE, None, &format!(r#"<a class="btn" href="{ARTICLES}new/">{} New article</a>"#, svg("add"))),
            tabs = tabs_for(&state, "articles", &actor).await,
            banner = flash_banner(&q),
            off = if s.articles { String::new() } else { r#"<div class="card padded rise" style="--i:2;margin-bottom:12px"><p class="muted" style="margin:0">Help articles are hidden from the widget — switch them on in Settings.</p></div>"#.to_string() },
        ),
        true,
    )
    .into_response()
}

fn editor_page(
    actor: &Actor,
    a: Option<&repo::Article>,
    tabs: String,
    q: &HashMap<String, String>,
    cats: &[String],
) -> Response {
    let action = a.map(|a| format!("{ARTICLES}{}/", a.id)).unwrap_or_else(|| format!("{ARTICLES}new/"));
    let published = a.map(|a| a.is_published()).unwrap_or(true);
    page_for_role(
        actor.role,
        if a.is_some() { "Edit help article" } else { "New help article" },
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<form method="post" action="{action}" id="sp-article" class="rise" style="--i:2">
<div class="card padded">
<label class="field" style="margin:0"><input name="title" value="{t}" maxlength="160" placeholder=" " required><span>Question or title</span></label>
<label class="field" style="margin:12px 0 0"><input name="category" value="{c}" maxlength="60" placeholder=" " list="sp-cats"><span>Category</span></label><datalist id="sp-cats">{cats}</datalist>
<label class="field" style="margin:12px 0 0"><textarea name="body" rows="14" maxlength="10000" placeholder=" " required>{b}</textarea><span>Answer — blank lines start paragraphs; links are clickable</span></label>
<label class="sp-check"><input type="checkbox" name="published" value="1"{p}> Published — shown in the widget's search</label>
</div></form>
{delete}"#,
            head = crate::tools::tool_head_back("support", ARTICLES, Some("sp-article"), ""),
            banner = flash_banner(q),
            t = esc(a.map(|a| a.title.as_str()).unwrap_or("")),
            c = esc(a.map(|a| a.category.as_str()).unwrap_or("")),
            b = esc(a.map(|a| a.body.as_str()).unwrap_or("")),
            cats = cats.iter().map(|c| format!(r#"<option value="{}">"#, esc(c))).collect::<String>(),
            p = if published { " checked" } else { "" },
            delete = a
                .map(|a| format!(
                    r#"<form method="post" action="{ARTICLES}{id}/delete/" onsubmit="return confirm('Delete this article?')" style="margin-top:14px"><button class="btn text small danger" type="submit">{} Delete article</button> <span class="muted" style="font-size:13px">{} views · {} found it helpful · {} didn't</span></form>"#,
                    svg("delete"),
                    a.views,
                    a.helpful,
                    a.unhelpful,
                    id = esc(&a.id)
                ))
                .unwrap_or_default(),
        ),
        true,
    )
    .into_response()
}

async fn categories(state: &AppState) -> Vec<String> {
    let mut c: Vec<String> =
        repo::articles(&state.db, false).await.into_iter().map(|a| a.category).filter(|c| !c.is_empty()).collect();
    c.sort();
    c.dedup();
    c
}

pub(crate) async fn article_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let tabs = tabs_for(&state, "articles", &actor).await;
    let cats = categories(&state).await;
    editor_page(&actor, None, tabs, &q, &cats)
}

pub(crate) async fn article_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(a) = (if valid_id(&id) { repo::find_article(&state.db, &id).await } else { None }) else {
        return flash_to(ARTICLES, "error", "That article no longer exists.");
    };
    let tabs = tabs_for(&state, "articles", &actor).await;
    let cats = categories(&state).await;
    editor_page(&actor, Some(&a), tabs, &q, &cats)
}

pub(crate) async fn article_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    save(state, headers, None, form).await
}

pub(crate) async fn article_save(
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
        if !valid_id(id) || repo::find_article(&state.db, id).await.is_none() {
            return flash_to(ARTICLES, "error", "That article no longer exists.");
        }
    }
    let back = id.as_ref().map(|i| format!("{ARTICLES}{i}/")).unwrap_or_else(|| format!("{ARTICLES}new/"));
    let get = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
    let input = match rules::ArticleInput::from(get("title"), get("body"), get("category"), get("published") == "1") {
        Ok(i) => i,
        Err(e) => return flash_to(&back, "error", e),
    };
    match repo::save_article(&state.db, id.as_deref(), &input).await {
        Ok(id) => flash_to(&format!("{ARTICLES}{id}/"), "ok", "Article saved."),
        Err(e) => {
            tracing::error!("support: saving an article failed: {}", e.message());
            flash_to(&back, "error", "Saving failed.")
        }
    }
}

pub(crate) async fn article_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !valid_id(&id) {
        return flash_to(ARTICLES, "error", "That article no longer exists.");
    }
    match repo::delete_article(&state.db, &id).await {
        Ok(()) => flash_to(ARTICLES, "ok", "Article deleted."),
        Err(_) => flash_to(ARTICLES, "error", "Deleting failed."),
    }
}

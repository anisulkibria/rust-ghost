//! Links: cloaked links, as Pretty Links and ThirstyAffiliates make them.
//! `/go/slug` (the prefix is a setting) sends the visitor to the
//! destination with a 307, 302 or 301, counts the click per day, and can
//! pass the visitor's query string on. Change the destination once and
//! every post that links to `/go/slug` follows. Editor and above.

use super::*;

pub(crate) async fn links_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = aff_settings(&state);
    let cats = repo::link_categories(&state.db).await;
    let cat = q.get("category").filter(|c| cats.contains(c)).cloned();
    let list = repo::links(&state.db, cat.as_deref()).await;
    let site = state.site_url().trim_end_matches('/').to_string();
    let since = (chrono::Utc::now() - chrono::Duration::days(30)).format("%Y-%m-%d").to_string();
    let all_clicks = repo::clicks_per_day(&state.db, None, &since).await;
    let rows: String = list
        .iter()
        .map(|l| {
            let short = format!("{site}/{}/{}", s.link_prefix, l.slug);
            format!(
                r#"<div class="row dr-listing"><span class="ic tint-teal">{ic}</span>
<div class="body"><span class="title"><a href="{LINKS}{id}/">{title}</a>{off}{cat}</span>
<span class="detail af-linkline"><code>/{prefix}/{slug}</code> → {target}</span></div>
<div class="trailing af-nums"><span>{clicks}<small>clicks</small></span><button type="button" class="btn text small" data-copy-text="{short}">Copy</button></div></div>"#,
                ic = svg("link"),
                id = esc(&l.id),
                title = esc(if l.title.is_empty() { &l.slug } else { &l.title }),
                off = if l.is_active() { "" } else { r#" <span class="chip draft">Off</span>"# },
                cat = if l.category.is_empty() { String::new() } else { format!(r#" <span class="chip tonal">{}</span>"#, esc(&l.category)) },
                prefix = esc(&s.link_prefix),
                slug = esc(&l.slug),
                target = esc(&l.target_url.chars().take(80).collect::<String>()),
                clicks = l.clicks,
                short = esc(&short),
            )
        })
        .collect();
    let chips: String =
        std::iter::once(format!(r#"<a class="chip{}" href="{LINKS}">All</a>"#, if cat.is_none() { " on" } else { "" }))
            .chain(cats.iter().map(|c| {
                format!(
                    r#"<a class="chip{on}" href="{LINKS}?category={q}">{c}</a>"#,
                    on = if cat.as_deref() == Some(c.as_str()) { " on" } else { "" },
                    q = esc(&vuuut_core::social_media::encode(c)),
                    c = esc(c)
                )
            }))
            .collect();
    page_for_role(
        actor.role,
        "Links",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}{off}
<div class="card padded lm-chart-card rise" style="--i:2"><div class="lm-chart-head"><b>{total}</b><span class="muted">clicks on cloaked links in the last 30 days</span></div>{chart}</div>
<div class="pr-chips rise" style="--i:3;margin-top:14px">{chips}</div>
<p class="muted dr-lead">{count} · links look like {site}/{prefix}/<i>name</i></p>
<div class="rise" style="--i:4">{body}</div>
<script src="{ASSETS}/affiliates-admin.js?v={hash}" defer></script>"#,
            head = crate::tools::tool_head_back("affiliates", BASE, None, &format!(r#"<a class="btn" href="{LINKS}new/">{} New link</a>"#, svg("add"))),
            tabs = tabs_for(&state, "links", &actor).await,
            banner = flash_banner(&q),
            off = if s.links { String::new() } else { r#"<div class="banner warn rise" style="--i:1">Cloaked links are switched off in Settings — they answer “not found” until switched back on.</div>"#.to_string() },
            total = all_clicks.iter().map(|x| x.1).sum::<i64>(),
            chart = bars(&all_clicks, "Clicks"),
            count = esc(&countable(list.len() as i64, "link")),
            site = esc(&site),
            prefix = esc(&s.link_prefix),
            body = if list.is_empty() {
                format!(r#"<div class="card padded"><p class="muted" style="margin:0 0 12px">No links yet. Make one for each product you recommend: /{}/camera → your Amazon or partner link.</p><a class="btn" href="{LINKS}new/">{} New link</a></div>"#, esc(&s.link_prefix), svg("add"))
            } else {
                format!(r#"<div class="card rows">{rows}</div>"#)
            },
            hash = admin_script_hash(),
        ),
        true,
    )
    .into_response()
}

pub(crate) fn admin_script_hash() -> &'static str {
    static HASH: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../../assets/affiliates-admin.js")));
    &HASH
}

pub(crate) async fn link_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    link_editor(&state, &actor, None, &q).await
}

pub(crate) async fn link_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if !vuuut_core::ids::is_objectid(&id) {
        return not_found_page_for(actor.role, &actor.user, "That link could not be found.");
    }
    let Some(l) = repo::find_link(&state.db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That link could not be found.");
    };
    link_editor(&state, &actor, Some(l), &q).await
}

async fn link_editor(state: &AppState, actor: &Actor, l: Option<repo::Link>, q: &HashMap<String, String>) -> Response {
    let s = aff_settings(state);
    let site = state.site_url().trim_end_matches('/').to_string();
    let get = |f: fn(&repo::Link) -> &str| l.as_ref().map(f).unwrap_or("").to_string();
    let flag = |f: fn(&repo::Link) -> i64, d: bool| l.as_ref().map(|x| f(x) != 0).unwrap_or(d);
    let field = |name: &str, label: &str, value: &str, kind: &str, extra: &str| {
        format!(
            r#"<label class="field"><input type="{kind}" name="{name}" value="{v}" placeholder=" "{extra}><span>{lb}</span></label>"#,
            v = esc(value),
            lb = esc(label)
        )
    };
    let check = |name: &str, label: &str, on: bool| {
        format!(
            r#"<label class="ec-check"><input type="checkbox" name="{name}" value="1"{c}> {l}</label>"#,
            c = if on { " checked" } else { "" },
            l = esc(label)
        )
    };
    let redirect = l.as_ref().map(|x| x.redirect).unwrap_or(307);
    let red_opts: String = [
        (307, "307 Temporary (recommended)"),
        (302, "302 Found"),
        (301, "301 Permanent — browsers remember it, clicks stop counting"),
    ]
    .iter()
    .map(|(k, lb)| {
        format!(r#"<option value="{k}"{s}>{lb}</option>"#, s = if *k == redirect { " selected" } else { "" })
    })
    .collect();
    let cats: String =
        repo::link_categories(&state.db).await.iter().map(|c| format!(r#"<option value="{}">"#, esc(c))).collect();
    let stats = match &l {
        Some(link) => {
            let since = (chrono::Utc::now() - chrono::Duration::days(30)).format("%Y-%m-%d").to_string();
            let per = repo::clicks_per_day(&state.db, Some(&link.id), &since).await;
            let short = format!("{site}/{}/{}", s.link_prefix, link.slug);
            format!(
                r#"<div class="card padded af-link"><div class="ec-sublabel">The link</div><code>{short}</code><button type="button" class="btn tonal small" data-copy-text="{short}" style="margin-top:10px">Copy</button>
<p class="muted ec-hint">Put this in posts. In the editor, add <code>rel="{rel}"</code> as search engines ask for paid links.</p></div>
<div class="af-mini"><div><b>{clicks}</b><span class="muted">clicks in all</span></div><div><b>{month}</b><span class="muted">in 30 days</span></div><div><b>{last}</b><span class="muted">last click</span></div></div>
<div class="card padded lm-chart-card"><span class="muted">Clicks, 30 days</span>{chart}</div>"#,
                short = esc(&short),
                rel = esc(&link.rel()),
                clicks = link.clicks,
                month = per.iter().map(|x| x.1).sum::<i64>(),
                last = link.last_click_at.as_deref().map(date).unwrap_or_else(|| "—".into()),
                chart = bars(&per, "Clicks"),
            )
        }
        None => r#"<div class="card padded"><p class="muted" style="margin:0">A cloaked link is a short address on your own site that forwards to somewhere else — usually a partner's affiliate link. It reads better, can be changed in one place, and every click is counted.</p></div>"#.to_string(),
    };
    let action = match &l {
        Some(x) => format!("{LINKS}{}/", esc(&x.id)),
        None => format!("{LINKS}new/"),
    };
    let heading = l
        .as_ref()
        .map(|x| if x.title.is_empty() { x.slug.clone() } else { x.title.clone() })
        .unwrap_or_else(|| "New link".into());
    let body = format!(
        r#"{head}{banner}
<div class="dr-split">
<form class="card padded rise" style="--i:2" method="post" action="{action}">
{title}{target}
<label class="ec-urlfield"><span class="ec-urlfield-label">Short address</span><span class="ec-urlfield-box"><span class="ec-urlfield-site">{site}/{prefix}/</span><input name="slug" value="{slug}" maxlength="100" spellcheck="false" placeholder="from the title"></span></label>
<div class="ec-grid2" style="margin-top:14px"><label class="field fixed"><select name="redirect">{red_opts}</select><span>Redirect</span>{caret}</label>{cat}</div><datalist id="af-cats">{cats}</datalist>
{nofollow}{sponsored}{fwd}{off}
<label class="field"><input name="notes" value="{notes}" maxlength="500" placeholder=" "><span>Notes (only staff see them)</span></label>
<div class="pr-form-actions">{delete}<button class="btn" type="submit">{check_ic} {save}</button></div></form>
<div class="rise" style="--i:3">{stats}</div></div>{del_form}
<script src="{ASSETS}/affiliates-admin.js?v={hash}" defer></script>"#,
        head = crate::tools::tool_head_back("affiliates", LINKS, None, ""),
        banner = flash_banner(q),
        title = field("title", "Title — e.g. Fujifilm X100VI on Amazon", &get(|x| &x.title), "text", r#" maxlength="160""#),
        target = field("target_url", "Destination — the full address it sends people to", &get(|x| &x.target_url), "url", r#" required maxlength="1000" placeholder="https://""#),
        site = esc(&site),
        prefix = esc(&s.link_prefix),
        slug = esc(&get(|x| &x.slug)),
        caret = SELECT_CARET,
        cat = field("category", "Category", &get(|x| &x.category), "text", r#" maxlength="80" list="af-cats""#),
        nofollow = check("nofollow", "nofollow — tell search engines not to follow it", flag(|x| x.nofollow, true)),
        sponsored = check("sponsored", "sponsored — mark it as a paid / affiliate link", flag(|x| x.sponsored, true)),
        fwd = check("forward_params", "Pass the visitor's query string on (e.g. ?utm_source=…)", flag(|x| x.forward_params, false)),
        off = format_args!(r#"<label class="ec-check"><input type="checkbox" name="status" value="disabled"{}> Switched off — answers “not found”</label>"#, if l.as_ref().is_some_and(|x| !x.is_active()) { " checked" } else { "" }),
        notes = esc(&get(|x| &x.notes)),
        delete = if l.is_some() { format!(r#"<button class="btn text danger" type="submit" form="af-link-delete">{} Delete</button>"#, svg("delete")) } else { String::new() },
        check_ic = svg("check"),
        save = if l.is_some() { "Save" } else { "Create link" },
        del_form = l.as_ref().map(|x| format!(r#"<form method="post" action="{LINKS}{id}/delete/" id="af-link-delete" data-confirm="Delete /{p}/{s}|Posts that use it will lead to “not found”."></form>"#, id = esc(&x.id), p = esc(&s.link_prefix), s = esc(&x.slug))).unwrap_or_default(),
        hash = admin_script_hash(),
    );
    page_for_role(actor.role, &heading, "tools", Some(&actor.user), &body, true).into_response()
}

async fn save(state: &AppState, id: Option<&str>, form: &[(String, String)]) -> Response {
    let back = id.map(|i| format!("{LINKS}{i}/")).unwrap_or_else(|| format!("{LINKS}new/"));
    let input = match rules::LinkInput::from_form(form) {
        Ok(i) => i,
        Err(m) => return flash_to(&back, "error", &m),
    };
    if repo::link_slug_taken(&state.db, &input.slug, id).await {
        return flash_to(&back, "error", "Another link already uses that address.");
    }
    match repo::save_link(&state.db, id, &input).await {
        Ok(new_id) => {
            flash_to(&format!("{LINKS}{new_id}/"), "ok", if id.is_some() { "Saved." } else { "Link created." })
        }
        Err(_) => flash_to(&back, "error", "That could not be saved."),
    }
}

pub(crate) async fn link_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    save(&state, None, &form).await
}

pub(crate) async fn link_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if !vuuut_core::ids::is_objectid(&id) || repo::find_link(&state.db, &id).await.is_none() {
        return flash_to(LINKS, "error", "That link could not be found.");
    }
    save(&state, Some(&id), &form).await
}

pub(crate) async fn link_delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if vuuut_core::ids::is_objectid(&id) {
        let _ = repo::delete_link(&state.db, &id).await;
    }
    flash_to(LINKS, "ok", "Link deleted.")
}

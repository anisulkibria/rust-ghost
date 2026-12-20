//! CRM → Companies: accounts that group contacts and deals.

use super::*;

pub(crate) async fn companies_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let db = &state.db;
    let cfg = repo::config(db).await;
    let search: String = q.get("q").map(|s| s.chars().take(100).collect()).unwrap_or_default();
    let list = repo::companies(db, &search).await;
    let staff = repo::staff(db).await;
    let rows = if list.is_empty() {
        empty(if search.is_empty() {
            "No companies yet. Add one, or group contacts by their work email domain."
        } else {
            "No companies match."
        })
    } else {
        format!(r#"<div class="card rows">{}</div>"#, list.iter().map(|c| format!(
            r#"<a class="row crm-row" href="{COMPANIES}{id}/"><span class="crm-avatar sq tint-{t}" aria-hidden="true">{i}</span><div class="body"><span class="title">{name}</span><span class="detail">{meta}</span></div>
<div class="trailing"><span class="muted">{contacts}</span>{deals}<span class="muted">{owner}</span></div></a>"#,
            id = esc(&c.id), t = rules::tint_for(&c.name), i = esc(&rules::initials(&c.name, &c.name)), name = esc(&c.name),
            meta = esc(&[c.domain.as_str(), c.industry.as_str(), c.city.as_str()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · ")),
            contacts = esc(&countable(c.contacts, "contact")),
            deals = if c.open_deals > 0 { format!(r#"<span class="chip scheduled">{} · {}</span>"#, esc(&countable(c.open_deals, "deal")), esc(&rules::money(c.open_value, &cfg.currency))) } else { String::new() },
            owner = esc(staff_name(&staff, c.owner_id.as_deref()).unwrap_or("")),
        )).collect::<String>())
    };
    let body = format!(
        r#"<form class="dr-filter rise" style="--i:2" method="get" action="{COMPANIES}"><label class="field" style="margin:0;flex:2"><input type="search" name="q" value="{qv}" placeholder=" " maxlength="100"><span>Company name or domain</span></label><button class="btn tonal" type="submit">{s} Search</button></form>
<p class="muted dr-lead">{count}</p><div class="rise" style="--i:3">{rows}</div>"#,
        qv = esc(&search),
        s = svg("search"),
        count = esc(&countable(list.len() as i64, "company").replace("companys", "companies")),
    );
    let head = crate::tools::tool_head_back(
        "crm",
        BASE,
        None,
        &format!(
            r#"<form method="post" action="{COMPANIES}from-domains/"><button class="btn text" type="submit" title="Contacts with a work email are grouped into a company named after the domain">{w} Group by email domain</button></form><a class="btn" href="{COMPANIES}new/">{add} New company</a>"#,
            w = svg("work"),
            add = svg("add"),
        ),
    );
    crm_page(&actor, "Companies", head, tabs_for(&state, "companies", &actor).await, flash_banner(&q), body)
}

fn company_form(c: &repo::Company, staff: &[(String, String)], action: &str, submit: &str) -> String {
    format!(
        r#"<form class="card padded" method="post" action="{action}">
<label class="field"><input name="name" value="{name}" placeholder=" " required maxlength="191"><span>Company name</span></label>
<div class="grid2"><label class="field"><input name="domain" value="{domain}" placeholder=" " maxlength="191"><span>Website domain</span></label>
<label class="field"><input name="industry" value="{industry}" placeholder=" " maxlength="100"><span>Industry</span></label></div>
<div class="grid2"><label class="field fixed"><select name="size">{sizes}</select><span>Size</span>{SELECT_CARET}</label>
<label class="field"><input name="phone" value="{phone}" placeholder=" " maxlength="50"><span>Phone</span></label></div>
<div class="grid2"><label class="field"><input name="city" value="{city}" placeholder=" " maxlength="100"><span>City</span></label>
<label class="field"><input name="country" value="{country}" placeholder=" " maxlength="100"><span>Country</span></label></div>
<label class="field fixed"><select name="owner_id">{owners}</select><span>Owner</span>{SELECT_CARET}</label>
<label class="field"><textarea name="notes" rows="3" placeholder=" " maxlength="20000">{notes}</textarea><span>Notes</span></label>
<button class="btn" type="submit">{check} {submit}</button></form>"#,
        name = esc(&c.name),
        domain = esc(&c.domain),
        industry = esc(&c.industry),
        phone = esc(&c.phone),
        city = esc(&c.city),
        country = esc(&c.country),
        notes = esc(&c.notes),
        sizes = ["", "1–10", "11–50", "51–200", "201–1,000", "1,000+"]
            .iter()
            .map(|s| opt(s, if s.is_empty() { "Unknown" } else { s }, &c.size))
            .collect::<String>(),
        owners = staff_options(staff, c.owner_id.as_deref().unwrap_or(""), "Nobody"),
        check = svg("check"),
    )
}

fn read_company(f: &F) -> repo::CompanyInput {
    repo::CompanyInput {
        name: f.get("name"),
        domain: f.get("domain"),
        industry: f.get("industry"),
        size: f.get("size"),
        phone: f.get("phone"),
        city: f.get("city"),
        country: f.get("country"),
        owner_id: f.id("owner_id"),
        notes: f.get("notes"),
    }
}

pub(crate) async fn company_new(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let staff = repo::staff(&state.db).await;
    let blank = repo::Company { owner_id: Some(actor.user.id.clone()), ..Default::default() };
    let body = format!(
        r#"<div class="crm-narrow rise" style="--i:2">{}</div>"#,
        company_form(&blank, &staff, &format!("{COMPANIES}new/"), "Create company")
    );
    crm_page(
        &actor,
        "New company",
        crate::tools::tool_head_back("crm", COMPANIES, None, ""),
        tabs_for(&state, "companies", &actor).await,
        flash_banner(&q),
        body,
    )
}

pub(crate) async fn company_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    match repo::save_company(&state.db, None, &read_company(&F(form))).await {
        Ok(id) => flash_to(&format!("{COMPANIES}{id}/"), "ok", "Company created."),
        Err(e) => flash_to(&format!("{COMPANIES}new/"), "error", &e.message()),
    }
}

pub(crate) async fn company_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(id) = valid_id(&id) else {
        return not_found_page_for(actor.role, &actor.user, "That company could not be found.");
    };
    let db = &state.db;
    let Some(c) = repo::find_company(db, &id).await else {
        return not_found_page_for(actor.role, &actor.user, "That company could not be found.");
    };
    let cfg = repo::config(db).await;
    let staff = repo::staff(db).await;
    let (people, _) = repo::browse_contacts(
        db,
        &repo::ContactQuery { company_id: id.clone(), limit: 200, page: 1, sort: "name".into(), ..Default::default() },
    )
    .await;
    let deals = repo::deals_for_company(db, &id).await;
    let acts = repo::activities_for(db, "company", &id).await;
    let base = format!("{COMPANIES}{id}/");
    let people_html = if people.is_empty() {
        empty("Nobody linked yet.")
    } else {
        format!(r#"<div class="card rows">{}</div>"#, people.iter().map(|p| format!(
            r#"<a class="row crm-row" href="{CONTACTS}{pid}/">{av}<div class="body"><span class="title">{n}</span><span class="detail">{d}</span></div><div class="trailing">{chip}<span class="crm-score">{s}</span></div></a>"#,
            pid = esc(&p.id), av = avatar(&p.name, &p.email, ""), n = esc(p.display_name()), d = esc(if p.job_title.is_empty() { &p.email } else { &p.job_title }), chip = stage_chip(&p.stage), s = p.score,
        )).collect::<String>())
    };
    let deals_html = if deals.is_empty() {
        empty("No deals.")
    } else {
        format!(r#"<div class="card rows">{}</div>"#, deals.iter().map(|d| format!(
            r#"<a class="row crm-row" href="{DEALS}{did}/"><div class="body"><span class="title">{t}</span><span class="detail">{v} · {s}</span></div><div class="trailing">{chip}</div></a>"#,
            did = esc(&d.id), t = esc(&d.title), v = esc(&rules::money(d.value_cents, &d.currency)), s = esc(&cfg.stage(&d.stage).map(|s| s.label.clone()).unwrap_or_default()), chip = deals::status_chip(&d.status),
        )).collect::<String>())
    };
    let acts_html = if acts.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="section">Activity</div><div class="card padded crm-timeline">{}</div>"#, acts.iter().take(30).map(|a| format!(
            r#"<div class="crm-tl-item crm-tl-staff"><span class="crm-tl-ic tint-blue">{ic}</span><div class="crm-tl-body"><div class="crm-tl-head"><b>{l}{s}</b><small class="muted">{w} · {who}</small></div>{b}</div></div>"#,
            ic = svg(rules::activity_icon(&a.kind)), l = esc(rules::activity_label(&a.kind)), s = if a.subject.is_empty() { String::new() } else { format!(" · {}", esc(&a.subject)) },
            w = esc(&ago(&a.created_at)), who = esc(&a.contact_name), b = if a.body.is_empty() { String::new() } else { format!(r#"<div class="crm-tl-text">{}</div>"#, esc(&a.body).replace('\n', "<br>")) },
        )).collect::<String>())
    };
    let body = format!(
        r#"<div class="rise" style="--i:2"><section class="card padded crm-hero"><span class="crm-avatar big sq tint-{t}" aria-hidden="true">{i}</span><div class="crm-hero-main"><h2>{name}</h2>
<p class="crm-hero-sub">{meta}</p><p class="crm-hero-meta">{site}{phone}</p></div>
<div class="crm-hero-side"><div class="crm-score-big"><b>{open}</b><span>open pipeline</span></div></div></section>
<div class="crm-contact-grid"><div><div class="crm-side-head"><span class="section" style="margin:0">People · {np}</span><a class="btn text small" href="{CONTACTS}new/?company={id}">{add} Add</a></div>{people_html}
<div class="crm-side-head"><span class="section" style="margin:0">Deals</span><a class="btn text small" href="{DEALS}new/?company={id}">{add} Add</a></div>{deals_html}{acts_html}</div>
<aside>{form}<form method="post" action="{base}delete/" data-confirm="Delete {name}?|Its contacts and deals stay; they just lose the company." class="crm-danger"><button class="btn text small danger" type="submit">{del} Delete company</button></form></aside></div></div>"#,
        t = rules::tint_for(&c.name),
        i = esc(&rules::initials(&c.name, &c.name)),
        name = esc(&c.name),
        meta = esc(&[c.industry.as_str(), c.size.as_str(), c.city.as_str(), c.country.as_str()]
            .iter()
            .filter(|s| !s.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" · ")),
        site = if c.domain.is_empty() {
            String::new()
        } else {
            format!(
                r#"<a href="https://{d}" target="_blank" rel="noopener noreferrer">{g} {d}</a>"#,
                d = esc(&c.domain),
                g = svg("globe")
            )
        },
        phone =
            if c.phone.is_empty() { String::new() } else { format!(r#"<a href="tel:{p}">{p}</a>"#, p = esc(&c.phone)) },
        open = esc(&rules::money(c.open_value, &cfg.currency)),
        np = people.len(),
        add = svg("add"),
        form = company_form(&c, &staff, &base, "Save"),
        del = svg("delete"),
    );
    crm_page(
        &actor,
        &c.name,
        crate::tools::tool_head_back("crm", COMPANIES, None, ""),
        tabs_for(&state, "companies", &actor).await,
        flash_banner(&q),
        body,
    )
}

pub(crate) async fn company_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(COMPANIES, "error", "That company could not be found.") };
    match repo::save_company(&state.db, Some(&id), &read_company(&F(form))).await {
        Ok(_) => flash_to(&format!("{COMPANIES}{id}/"), "ok", "Saved."),
        Err(e) => flash_to(&format!("{COMPANIES}{id}/"), "error", &e.message()),
    }
}

pub(crate) async fn company_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    let Some(id) = valid_id(&id) else { return flash_to(COMPANIES, "error", "That company could not be found.") };
    match repo::delete_company(&state.db, &id).await {
        Ok(()) => flash_to(COMPANIES, "ok", "Company deleted."),
        Err(e) => flash_to(&format!("{COMPANIES}{id}/"), "error", &e.message()),
    }
}

pub(crate) async fn companies_from_domains(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    match repo::companies_from_domains(&state.db).await {
        Ok(0) => flash_to(COMPANIES, "ok", "No contacts with a work email are left without a company."),
        Ok(n) => flash_to(
            COMPANIES,
            "ok",
            &format!("Linked {n} contact{} to companies by email domain.", if n == 1 { "" } else { "s" }),
        ),
        Err(e) => flash_to(COMPANIES, "error", &e.message()),
    }
}

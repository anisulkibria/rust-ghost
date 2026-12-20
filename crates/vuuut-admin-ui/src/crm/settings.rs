//! CRM → Settings: the deal pipeline, lead scoring, email sender. Admin only.

use super::*;

pub(crate) async fn crm_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let cfg = repo::config(&state.db).await;
    let mut stages: Vec<rules::PipelineStage> = cfg.pipeline.clone();
    // Two blank rows to add stages into.
    stages.push(rules::PipelineStage { key: String::new(), label: String::new(), probability: 0 });
    stages.push(rules::PipelineStage { key: String::new(), label: String::new(), probability: 0 });
    let pipeline: String = stages.iter().map(|s| format!(
        r#"<div class="crm-pipe-edit"><input type="hidden" name="stage_key" value="{k}"><input class="ec-in" name="stage_label" value="{l}" placeholder="{ph}" maxlength="40" aria-label="Stage name">
<input class="ec-in" type="number" name="stage_prob" value="{p}" min="0" max="100" aria-label="Win probability"><span class="muted">%</span></div>"#,
        k = esc(&s.key), l = esc(&s.label), p = s.probability, ph = if s.key.is_empty() { "New stage" } else { "" },
    )).collect();
    let scoring: String = rules::scorable_kinds().map(|e| format!(
        r#"<label class="crm-score-row"><span>{ic} {label}</span><input class="ec-in" type="number" name="score_{k}" value="{v}" min="-100" max="1000"> <span class="muted">pts</span></label>"#,
        ic = svg(e.2), label = esc(e.1), k = e.0, v = cfg.points(e.0),
    )).collect();
    let body = format!(
        r#"<form class="crm-settings rise" style="--i:2" method="post" action="/vuuut/crm/settings/" id="crm-settings">
<section class="card padded"><h3>Deal pipeline</h3><p class="muted">Stages in order, left to right on the board, with the chance a deal there is won (for the weighted forecast). Clear a name to remove a stage; its deals move to the first stage.</p>
<div class="crm-pipe-edits">{pipeline}</div>
<div class="grid2" style="margin-top:14px"><label class="field"><input name="currency" value="{cur}" placeholder=" " maxlength="3"><span>Currency (ISO code)</span></label></div></section>
<section class="card padded"><h3>Lead scoring</h3><p class="muted">Points a contact earns for each thing they do. Their score is the total plus any adjustment made by hand. Saving re-scores everyone.</p>
<div class="crm-score-grid">{scoring}</div>
<div class="grid2" style="margin-top:14px"><label class="field"><input type="number" name="mql_score" value="{mql}" min="0" max="100000" placeholder=" "><span>Mark as "Marketing qualified" at (0 = never)</span></label></div></section>
<section class="card padded"><h3>Journey email</h3><div class="grid2"><label class="field"><input name="from_name" value="{from}" placeholder=" " maxlength="80"><span>Sender name (blank: the site title)</span></label></div>
<p class="muted">Journey email goes through the site's mail settings. Unsubscribes, suppressed addresses and members with email turned off never receive it.</p></section>
</form>"#,
        cur = esc(&cfg.currency),
        mql = cfg.mql_score,
        from = esc(&cfg.from_name),
    );
    let head = crate::tools::tool_head_back("crm", BASE, Some("crm-settings"), "");
    crm_page(&actor, "CRM settings", head, tabs_for(&state, "settings", &actor).await, flash_banner(&q), body)
}

pub(crate) async fn crm_settings_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let f = F(form);
    let keys = f.all("stage_key");
    let labels = f.all("stage_label");
    let probs = f.all("stage_prob");
    let pipeline: Vec<rules::PipelineStage> = labels
        .iter()
        .enumerate()
        .map(|(i, l)| rules::PipelineStage {
            key: keys.get(i).cloned().unwrap_or_default(),
            label: l.clone(),
            probability: probs.get(i).and_then(|p| p.parse().ok()).unwrap_or(0),
        })
        .collect();
    let mut scoring = std::collections::BTreeMap::new();
    for e in rules::scorable_kinds() {
        if let Ok(v) = f.get(&format!("score_{}", e.0)).trim().parse::<i64>() {
            scoring.insert(e.0.to_string(), v);
        }
    }
    let cfg = rules::Config {
        pipeline,
        scoring,
        currency: f.get("currency"),
        mql_score: f.num("mql_score"),
        from_name: f.get("from_name"),
    }
    .normalize();
    let db = &state.db;
    if let Err(e) = repo::save_config(db, &cfg).await {
        return flash_to("/vuuut/crm/settings/", "error", &e.message());
    }
    // Deals in a stage that no longer exists go to the first stage.
    let keys: Vec<String> = cfg.pipeline.iter().map(|s| s.key.clone()).collect();
    let open: Vec<(String, String)> =
        sqlx::query_as("SELECT id, stage FROM crm_deals WHERE status = 'open'").fetch_all(db).await.unwrap_or_default();
    for (id, stage) in open {
        if !keys.contains(&stage) {
            let _ = sqlx::query("UPDATE crm_deals SET stage = ? WHERE id = ?")
                .bind(cfg.first_stage())
                .bind(&id)
                .execute(db)
                .await;
        }
    }
    let _ =
        sqlx::query("UPDATE crm_deals SET currency = ? WHERE status = 'open'").bind(&cfg.currency).execute(db).await;
    if let Err(e) = repo::rescore_all(db, &cfg).await {
        return flash_to("/vuuut/crm/settings/", "error", &e.message());
    }
    flash_to("/vuuut/crm/settings/", "ok", "Settings saved and scores recalculated.")
}

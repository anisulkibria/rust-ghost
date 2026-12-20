//! Posts, pages and tags over the Admin API (the markdown pipeline in).

use super::*;

// ---------------------------------------------------------------------------
// posts / pages CRUD (markdown pipeline in)
// ---------------------------------------------------------------------------

pub(crate) fn markdown_pipeline(markdown: &str) -> (String, String, i64) {
    vuuut_render::markdown::render_markdown(markdown)
}

pub(crate) async fn admin_browse_posts_impl(
    state: AppState,
    params: HashMap<String, String>,
    post_type: &str,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(r) => return r,
    };
    let q = crate::content::parse_browse(&params);
    let filter = match q.filter.as_deref().map(vuuut_nql::parse).transpose() {
        Ok(f) => f,
        Err(e) => return from_ghost(e),
    };
    // admin can also filter by ?status=
    let filter = match params.get("status") {
        Some(s) if !s.is_empty() => {
            Some(vuuut_nql::Expr::And(vec![filter.unwrap_or(vuuut_nql::Expr::Cond(vuuut_nql::Cond {
                key: "status".into(),
                cmp: vuuut_nql::Cmp::Eq,
                value: vuuut_nql::NqlValue::Str(s.clone()),
            }))]))
        }
        _ => filter,
    };
    let filter = if crate::permissions::role(&state, &user).await.unwrap_or(crate::permissions::Role::Contributor)
        < crate::permissions::Role::Editor
    {
        let own = vuuut_nql::Expr::Cond(vuuut_nql::Cond {
            key: "authors.slug".into(),
            cmp: vuuut_nql::Cmp::Eq,
            value: vuuut_nql::NqlValue::Str(user.slug.clone().unwrap_or_default()),
        });
        vuuut_nql::and(filter, Some(own))
    } else {
        filter
    };
    let result = repos::posts::browse(
        &state.db,
        &repos::posts::BrowsePosts {
            filter,
            order: q.order.clone(),
            limit: q.limit,
            page: q.page,
            post_type: Some(post_type.to_string()),
            public: false,
            include_authors: true,
            include_tags: true,
            locale: None,
            default_locale: None,
        },
    )
    .await;
    match result {
        Ok(page) => {
            let resolver = crate::content::resolve(&state).await;
            let rel = repos::posts::load_relations(&state.db, &page.posts).await.unwrap_or_default();
            let items: Vec<Value> = page
                .posts
                .iter()
                .map(|p| {
                    let authors = rel.authors_for(&p.id);
                    let tags = rel.tags_for(&p.id);
                    let mut j = vuuut_core::models::post_to_json(p, &authors, &tags, "");
                    j["url"] = json!(resolver(&j));
                    j["type"] = json!(post_type);
                    j["status"] = json!(p.status);
                    apply_post_options(&mut j, p, &params);
                    j
                })
                .collect();
            let doc = if post_type == "page" { "pages" } else { "posts" };
            let pagination = vuuut_core::models::pagination_json(page.page, page.limit.max(1), page.total);
            ok_json(json!({ doc: items, "meta": { "pagination": pagination } }))
        }
        Err(e) => from_ghost(e),
    }
}

pub(crate) async fn admin_browse_posts(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    admin_browse_posts_impl(state, params, "post", headers).await
}

pub(crate) async fn admin_browse_pages(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    admin_browse_posts_impl(state, params, "page", headers).await
}

pub(crate) fn apply_post_options(value: &mut Value, post: &vuuut_core::models::Post, params: &HashMap<String, String>) {
    let q = crate::content::parse_browse(params);
    for (format, body) in [
        ("lexical", &post.lexical),
        ("mobiledoc", &post.mobiledoc),
        ("plaintext", &post.plaintext),
        ("markdown", &post.markdown),
    ] {
        if q.formats.iter().any(|f| f == format) {
            value[format] = json!(body);
        }
    }
    if !q.formats.iter().any(|f| f == "html") {
        value.as_object_mut().unwrap().remove("html");
    }
    value["created_at"] = json!(vuuut_core::dates::db_to_api(post.created_at.as_deref()));
    crate::content::select_fields(value, &q);
}

pub(crate) fn validate_post_input(input: &Value, existing: Option<&vuuut_core::models::Post>) -> Result<(), Response> {
    if let Some(value) = input.get("status") {
        if !matches!(value.as_str(), Some("draft" | "published" | "scheduled" | "sent")) {
            return Err(err(StatusCode::UNPROCESSABLE_ENTITY, "Invalid post status", "ValidationError"));
        }
    }
    if let Some(value) = input.get("published_at").filter(|value| !value.is_null()) {
        if value.as_str().and_then(vuuut_core::dates::from_api_string).is_none() {
            return Err(err(StatusCode::UNPROCESSABLE_ENTITY, "Invalid published_at date", "ValidationError"));
        }
    }
    let status = input.get("status").and_then(Value::as_str).or_else(|| existing.map(|p| p.status.as_str()));
    if status == Some("scheduled") {
        let date =
            input.get("published_at").and_then(Value::as_str).and_then(vuuut_core::dates::from_api_string).or_else(
                || existing.and_then(|p| p.published_at.as_deref()).and_then(vuuut_core::dates::from_api_string),
            );
        if !date.is_some_and(|date| date > chrono::Utc::now()) {
            return Err(err(
                StatusCode::UNPROCESSABLE_ENTITY,
                "Scheduled posts need a future published_at date",
                "ValidationError",
            ));
        }
    }
    Ok(())
}

pub(crate) async fn resolve_tags(
    state: &AppState,
    values: &[Value],
    allow_create: bool,
) -> Result<Vec<String>, vuuut_core::VuuutError> {
    let mut ids = Vec::new();
    for value in values {
        let id = if let Some(id) = value.get("id").and_then(Value::as_str) {
            id.to_string()
        } else if let Some(name) = value.as_str().or_else(|| value.get("name").and_then(Value::as_str)) {
            let slug = vuuut_core::slug::safe_string(name);
            match repos::tags::find_by_slug(&state.db, &slug).await? {
                Some(tag) => tag.id,
                None if !allow_create => {
                    return Err(vuuut_core::VuuutError::NoPermissionError {
                        message: "You do not have permission to create tags.".into(),
                        context: None,
                    })
                }
                None => {
                    repos::tags::insert(&state.db, &repos::tags::NewTag { name: name.into(), ..Default::default() })
                        .await?
                        .id
                }
            }
        } else {
            return Err(vuuut_core::VuuutError::ValidationError {
                message: "Tags need an id or name".into(),
                context: None,
            });
        };
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

pub(crate) fn post_tiers(input: &Value) -> Result<Option<Vec<String>>, Response> {
    let Some(value) = input.get("tiers") else {
        return Ok(None);
    };
    let Some(values) = value.as_array() else {
        return Err(err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Tiers must be an array of paid tier IDs",
            "ValidationError",
        ));
    };
    let mut ids = Vec::new();
    for value in values {
        let Some(id) = value.as_str().or_else(|| value.get("id").and_then(Value::as_str)).filter(|id| !id.is_empty())
        else {
            return Err(err(StatusCode::UNPROCESSABLE_ENTITY, "Each tier needs an ID", "ValidationError"));
        };
        if !ids.iter().any(|existing| existing == id) {
            ids.push(id.to_string());
        }
    }
    Ok(Some(ids))
}

/// Whether a `mobiledoc` value holds content, rather than being the empty
/// placeholder Vuuut writes or an empty Ghost document.
pub(crate) fn mobiledoc_has_content(raw: &str) -> bool {
    let raw = raw.trim();
    if raw.is_empty() || raw == "{}" {
        return false;
    }
    serde_json::from_str::<Value>(raw)
        .ok()
        .and_then(|doc| doc.get("sections").and_then(Value::as_array).map(|s| !s.is_empty()))
        .unwrap_or(false)
}

/// The Lexical a request supplies, converting Mobiledoc when that is the
/// source given.
///
/// Ghost stores one format or the other, never both, and resolves a request
/// carrying both in favour of the Lexical (`Post.onSaving`): a client that
/// sends Lexical has written it deliberately, while Mobiledoc alongside it is
/// usually the stored legacy copy coming back on a round trip. Mobiledoc on
/// its own — a migration, an old export, an integration written against
/// Ghost 4 — is converted so the post is renderable and editable.
pub(crate) fn incoming_lexical(posts: &Value) -> Option<String> {
    let field = |key: &str| posts.get(key).and_then(Value::as_str).filter(|v| !v.trim().is_empty());
    if let Some(lexical) = field("lexical") {
        return Some(lexical.to_string());
    }
    field("mobiledoc").filter(|m| mobiledoc_has_content(m)).map(|m| vuuut_render::mobiledoc::to_lexical(Some(m)))
}

pub(crate) fn post_input_to_new(body: &Value, post_type: &str) -> repos::posts::NewPost {
    let posts = body
        .get(if post_type == "page" { "pages" } else { "posts" })
        .and_then(|p| p.as_array())
        .and_then(|a| a.first())
        .cloned()
        .unwrap_or_else(|| body.clone());

    let str_field = |key: &str| posts.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let markdown = str_field("markdown");
    let lexical = incoming_lexical(&posts);
    let html_in = str_field("html");
    // Markdown is this server's own editor format and html is what a client
    // sends ready-made; lexical is Ghost's, and is rendered the same way the
    // admin editor's documents are.
    let (html, plaintext, reading_time) = if let Some(md) = &markdown {
        markdown_pipeline(md)
    } else {
        // Ready-made HTML wins over lexical, because a client that sends
        // both has already rendered the cards with Ghost's own renderer.
        let html = match (&html_in, &lexical) {
            (Some(html), _) => html.clone(),
            (None, Some(lexical)) => vuuut_render::lexical::to_html(lexical),
            (None, None) => String::new(),
        };
        let plain = vuuut_render::markdown::html_to_plaintext(&html);
        let rt = vuuut_render::markdown::reading_time(&plain);
        (html, plain, rt)
    };

    repos::posts::NewPost {
        title: posts.get("title").and_then(|v| v.as_str()).unwrap_or("Untitled").to_string(),
        slug: str_field("slug"),
        lexical,
        markdown,
        html: Some(html),
        plaintext: Some(plaintext),
        custom_excerpt: str_field("custom_excerpt"),
        feature_image: str_field("feature_image"),
        featured: posts.get("featured").and_then(|v| v.as_bool()).unwrap_or(false),
        post_type: post_type.to_string(),
        status: posts.get("status").and_then(|v| v.as_str()).unwrap_or("draft").to_string(),
        visibility: posts.get("visibility").and_then(|v| v.as_str()).unwrap_or("public").to_string(),
        published_at: str_field("published_at")
            .and_then(|s| vuuut_core::dates::from_api_string(&s))
            .map(|dt| vuuut_core::dates::to_db_string(&dt)),
        codeinjection_head: str_field("codeinjection_head"),
        codeinjection_foot: str_field("codeinjection_foot"),
        custom_template: str_field("custom_template"),
        canonical_url: str_field("canonical_url"),
        show_title_and_feature_image: posts.get("show_title_and_feature_image").and_then(|v| v.as_bool()),
        meta_title: str_field("meta_title"),
        meta_description: str_field("meta_description"),
        og_title: str_field("og_title"),
        og_description: str_field("og_description"),
        og_image: str_field("og_image"),
        twitter_title: str_field("twitter_title"),
        twitter_description: str_field("twitter_description"),
        twitter_image: str_field("twitter_image"),
        email_subject: str_field("email_subject"),
        feature_image_alt: str_field("feature_image_alt"),
        feature_image_caption: str_field("feature_image_caption"),
        author_ids: posts
            .get("authors")
            .and_then(|a| a.as_array())
            .map(|a| a.iter().filter_map(|x| x.get("id").and_then(|i| i.as_str()).map(str::to_string)).collect())
            .unwrap_or_default(),
        tier_ids: Vec::new(),
        tag_ids: posts
            .get("tags")
            .and_then(|a| a.as_array())
            .map(|a| a.iter().filter_map(|x| x.get("id").and_then(|i| i.as_str()).map(str::to_string)).collect())
            .unwrap_or_default(),
        reading_time,
        // Tools → Custom fields are written in the admin's editor, where
        // they are checked against their definitions; the API leaves them.
        custom_fields: None,
    }
}

pub(crate) async fn admin_add_post_impl(
    state: AppState,
    user: vuuut_core::models::User,
    body: Value,
    post_type: &str,
    params: HashMap<String, String>,
) -> Response {
    let mut new = post_input_to_new(&body, post_type);
    let input = first_of(&body, if post_type == "page" { "pages" } else { "posts" }).unwrap_or(&body);
    if let Err(response) = crate::permissions::post_input(&state, &user, input, None).await {
        return response;
    }
    if let Err(response) = validate_post_input(input, None) {
        return response;
    }
    new.tier_ids = match post_tiers(input) {
        Ok(ids) => ids.unwrap_or_default(),
        Err(r) => return r,
    };
    if let Some(tags) = input.get("tags").and_then(Value::as_array) {
        new.tag_ids = match resolve_tags(
            &state,
            tags,
            crate::permissions::role(&state, &user).await.unwrap_or(crate::permissions::Role::Contributor)
                >= crate::permissions::Role::Author,
        )
        .await
        {
            Ok(ids) => ids,
            Err(error) => return from_ghost(error),
        };
    }
    match repos::posts::insert(&state.db, &new, &user.id).await {
        Ok(post) => {
            let resolver = crate::content::resolve(&state).await;
            let rel = repos::posts::load_relations(&state.db, std::slice::from_ref(&post)).await.unwrap_or_default();
            let j = vuuut_core::models::post_to_json(&post, &rel.authors_for(&post.id), &rel.tags_for(&post.id), "");
            let mut j = j;
            j["url"] = json!(resolver(&j));
            j["type"] = json!(post_type);
            let _ = repos::actions::record(&state.db, post_type, &post.id, &user.id, "added").await;
            crate::webhooks::fire_post_change(&state, &j, None, "added");
            apply_post_options(&mut j, &post, &params);
            let doc = if post_type == "page" { "pages" } else { "posts" };
            (StatusCode::CREATED, Json(json!({ doc: [j] }))).into_response()
        }
        Err(e) => from_ghost(e),
    }
}

pub(crate) async fn admin_add_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
    Json(body): Json<Value>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    admin_add_post_impl(state, user, body, "post", params).await
}

pub(crate) async fn admin_add_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
    Json(body): Json<Value>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    admin_add_post_impl(state, user, body, "page", params).await
}

pub(crate) async fn admin_read_post(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    match repos::posts::find_by_id(&state.db, &id).await {
        Ok(Some(post)) => {
            if let Err(r) = crate::permissions::post_access(&state, &user, &post).await {
                return r;
            }
            let resolver = crate::content::resolve(&state).await;
            let rel = repos::posts::load_relations(&state.db, std::slice::from_ref(&post)).await.unwrap_or_default();
            let mut j =
                vuuut_core::models::post_to_json(&post, &rel.authors_for(&post.id), &rel.tags_for(&post.id), "");
            j["url"] = json!(resolver(&j));
            j["type"] = json!(post.post_type);
            apply_post_options(&mut j, &post, &params);
            let mut m = Map::new();
            m.insert(if post.post_type == "page" { "pages" } else { "posts" }.to_string(), Value::Array(vec![j]));
            ok_json(Value::Object(m))
        }
        _ => err(StatusCode::NOT_FOUND, "Post not found", "NotFoundError"),
    }
}

pub(crate) async fn admin_edit_post(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
    Json(body): Json<Value>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    let before = match repos::posts::find_by_id(&state.db, &id).await {
        Ok(Some(post)) => post,
        _ => return err(StatusCode::NOT_FOUND, "Post not found", "NotFoundError"),
    };
    let post_type = before.post_type.clone();
    if let Err(r) = crate::permissions::post_access(&state, &user, &before).await {
        return r;
    }
    let before_rel = repos::posts::load_relations(&state.db, std::slice::from_ref(&before)).await.unwrap_or_default();

    let posts = body
        .get(if post_type == "page" { "pages" } else { "posts" })
        .and_then(|p| p.as_array())
        .and_then(|a| a.first())
        .cloned()
        .unwrap_or_else(|| body.clone());

    if let Err(r) = crate::permissions::post_input(&state, &user, &posts, Some(&before)).await {
        return r;
    }
    if let Err(response) = validate_post_input(&posts, Some(&before)) {
        return response;
    }

    // Refuse to overwrite a newer edit from another session. This runs before
    // anything is written — including the relation tables — which is the part
    // upstream has to roll back after the fact.
    let stored = vuuut_core::models::post_to_json(
        &before,
        &before_rel.authors_for(&before.id),
        &before_rel.tags_for(&before.id),
        "",
    );
    if crate::collision::collides(&posts, &stored) {
        return err_coded(
            StatusCode::CONFLICT,
            crate::collision::MESSAGE,
            "UpdateCollisionError",
            crate::collision::CODE,
        );
    }
    let tag_ids = match posts.get("tags").and_then(Value::as_array) {
        Some(values) => match resolve_tags(
            &state,
            values,
            crate::permissions::role(&state, &user).await.unwrap_or(crate::permissions::Role::Contributor)
                >= crate::permissions::Role::Author,
        )
        .await
        {
            Ok(ids) => Some(ids),
            Err(error) => return from_ghost(error),
        },
        None => None,
    };
    let str_field = |key: &str| posts.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let markdown = str_field("markdown");
    // A post still stored as Mobiledoc migrates on this save, as it does in
    // Ghost: converting it to Lexical here is what permanently moves it to a
    // format the renderer and the editor both read. Only when the request
    // brings no content of its own — otherwise that content wins.
    let lexical = incoming_lexical(&posts).or_else(|| {
        let stored = before.mobiledoc.as_deref().filter(|m| mobiledoc_has_content(m))?;
        (before.lexical.as_deref().unwrap_or("").trim().is_empty())
            .then(|| vuuut_render::mobiledoc::to_lexical(Some(stored)))
    });
    // Only recompute the rendered columns when the request actually carries
    // content; a PUT that just flips `featured` leaves the body alone.
    let (html, plaintext, reading_time) = if let Some(md) = &markdown {
        let (h, p, rt) = markdown_pipeline(md);
        (Some(h), Some(p), Some(rt))
    } else {
        let rendered = match (str_field("html"), &lexical) {
            (Some(html), _) => Some(html),
            (None, Some(lexical)) => Some(vuuut_render::lexical::to_html(lexical)),
            (None, None) => None,
        };
        match rendered {
            Some(html) => {
                let plain = vuuut_render::markdown::html_to_plaintext(&html);
                let rt = vuuut_render::markdown::reading_time(&plain);
                (Some(html), Some(plain), Some(rt))
            }
            None => (None, None, None),
        }
    };

    let changes = repos::posts::PostChanges {
        title: str_field("title"),
        slug: str_field("slug"),
        lexical,
        markdown,
        html,
        plaintext,
        custom_excerpt: str_field("custom_excerpt"),
        feature_image: str_field("feature_image"),
        featured: posts.get("featured").and_then(|v| v.as_bool()),
        status: str_field("status"),
        visibility: str_field("visibility"),
        published_at: str_field("published_at")
            .and_then(|s| vuuut_core::dates::from_api_string(&s))
            .map(|dt| vuuut_core::dates::to_db_string(&dt)),
        codeinjection_head: str_field("codeinjection_head"),
        codeinjection_foot: str_field("codeinjection_foot"),
        custom_template: str_field("custom_template"),
        canonical_url: str_field("canonical_url"),
        show_title_and_feature_image: posts.get("show_title_and_feature_image").and_then(|v| v.as_bool()),
        meta_title: str_field("meta_title"),
        meta_description: str_field("meta_description"),
        og_title: str_field("og_title"),
        og_description: str_field("og_description"),
        og_image: str_field("og_image"),
        twitter_title: str_field("twitter_title"),
        twitter_description: str_field("twitter_description"),
        twitter_image: str_field("twitter_image"),
        email_subject: str_field("email_subject"),
        feature_image_alt: str_field("feature_image_alt"),
        feature_image_caption: str_field("feature_image_caption"),
        reading_time,
        tag_ids,
        tier_ids: match post_tiers(&posts) {
            Ok(ids) => ids,
            Err(r) => return r,
        },
        author_ids: posts
            .get("authors")
            .and_then(|a| a.as_array())
            .map(|a| a.iter().filter_map(|x| x.get("id").and_then(|i| i.as_str()).map(str::to_string)).collect()),
        clearing: [
            "custom_excerpt",
            "feature_image",
            "canonical_url",
            "custom_template",
            "codeinjection_head",
            "codeinjection_foot",
            "meta_title",
            "meta_description",
            "og_title",
            "og_description",
            "og_image",
            "twitter_title",
            "twitter_description",
            "twitter_image",
            "email_subject",
            "feature_image_alt",
            "feature_image_caption",
        ]
        .into_iter()
        .filter(|key| posts.get(*key).is_some_and(Value::is_null))
        .collect(),
        // Recorded on the revision this update snapshots, so Post history can
        // name whoever made the edit — including an edit made through the API.
        editor_id: Some(user.id.clone()),
        // An API call is a deliberate write; there is no autosave behind it.
        explicit_save: true,
        custom_fields: None,
        // Accepted only in canonical form; an explicit empty string resets
        // the entry to the site's default language.
        locale: posts.get("locale").and_then(|v| v.as_str()).map(|raw| {
            if raw.trim().is_empty() {
                String::new()
            } else {
                vuuut_core::locales::normalise(raw).unwrap_or_default()
            }
        }),
    };

    match repos::posts::update(&state.db, &id, &changes).await {
        Ok(post) => {
            let resolver = crate::content::resolve(&state).await;
            let rel = repos::posts::load_relations(&state.db, std::slice::from_ref(&post)).await.unwrap_or_default();
            let mut j =
                vuuut_core::models::post_to_json(&post, &rel.authors_for(&post.id), &rel.tags_for(&post.id), "");
            j["url"] = json!(resolver(&j));
            let _ = repos::actions::record(&state.db, &post_type, &post.id, &user.id, "edited").await;
            let mut previous =
                vuuut_core::models::post_to_json(&before, &before_rel.authors_for(&id), &before_rel.tags_for(&id), "");
            previous["url"] = json!(resolver(&previous));
            crate::webhooks::fire_post_change(&state, &j, Some(&previous), "edited");
            apply_post_options(&mut j, &post, &params);
            let doc = if post.post_type == "page" { "pages" } else { "posts" };
            ok_json(json!({ doc: [j] }))
        }
        Err(e) => from_ghost(e),
    }
}

pub(crate) async fn admin_delete_post(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    let before = match repos::posts::find_by_id(&state.db, &id).await {
        Ok(Some(post)) => post,
        _ => return err(StatusCode::NOT_FOUND, "Post not found", "NotFoundError"),
    };
    if let Err(r) = crate::permissions::post_access(&state, &user, &before).await {
        return r;
    }
    if let Err(r) = crate::permissions::post_input(&state, &user, &json!({}), Some(&before)).await {
        return r;
    }
    let rel = repos::posts::load_relations(&state.db, std::slice::from_ref(&before)).await.unwrap_or_default();
    let mut payload = vuuut_core::models::post_to_json(&before, &rel.authors_for(&id), &rel.tags_for(&id), "");
    let resolver = crate::content::resolve(&state).await;
    payload["url"] = json!(resolver(&payload));
    match repos::posts::destroy(&state.db, &id).await {
        Ok(()) => {
            crate::webhooks::fire_post_change(&state, &payload, None, "deleted");
            let _ = repos::actions::record(&state.db, &before.post_type, &id, &user.id, "deleted").await;
            (StatusCode::NO_CONTENT, Json(json!({ "posts": [] }))).into_response()
        }
        Err(e) => from_ghost(e),
    }
}

// ---------------------------------------------------------------------------
// tags CRUD
// ---------------------------------------------------------------------------

pub(crate) async fn admin_browse_tags(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = require_user(&state, &headers).await {
        return r;
    }
    let q = crate::content::parse_browse(&params);
    let include_count = q.include.iter().any(|i| i == "count.posts");
    match repos::tags::browse(&state.db, None, q.order.as_deref(), q.limit, q.page, false, include_count).await {
        Ok((tags, total)) => {
            let resolver = crate::content::resolve(&state).await;
            let items: Vec<Value> = tags
                .iter()
                .map(|t| {
                    let mut j = vuuut_core::models::tag_to_json(t, None);
                    let url = resolver(&j);
                    if let Value::Object(m) = &mut j {
                        m.insert("url".into(), json!(url));
                    }
                    j
                })
                .collect();
            let pagination = vuuut_core::models::pagination_json(q.page, if q.limit > 0 { q.limit } else { 15 }, total);
            ok_json(json!({ "tags": items, "meta": { "pagination": pagination } }))
        }
        Err(e) => from_ghost(e),
    }
}

pub(crate) async fn admin_read_tag(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = require_user(&state, &headers).await {
        return r;
    }
    let found = if vuuut_core::ids::is_objectid(&id) {
        repos::tags::find_by_id(&state.db, &id).await
    } else {
        repos::tags::find_by_slug(&state.db, &id).await
    };
    match found {
        Ok(Some(t)) => {
            let resolver = crate::content::resolve(&state).await;
            let mut j = vuuut_core::models::tag_to_json(&t, None);
            let url = resolver(&j);
            if let Value::Object(m) = &mut j {
                m.insert("url".into(), json!(url));
            }
            ok_json(json!({ "tags": [j] }))
        }
        _ => err(StatusCode::NOT_FOUND, "Tag not found", "NotFoundError"),
    }
}

pub(crate) async fn admin_add_tag(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let user = match crate::permissions::require(&state, &headers, crate::permissions::Role::Editor).await {
        Ok(u) => u,
        Err(r) => return r,
    };
    let tag = body.get("tags").and_then(|t| t.as_array()).and_then(|a| a.first()).cloned().unwrap_or(body);
    let new = repos::tags::NewTag {
        name: tag.get("name").and_then(|v| v.as_str()).unwrap_or("Untitled").to_string(),
        slug: tag.get("slug").and_then(|v| v.as_str()).map(str::to_string),
        description: tag.get("description").and_then(|v| v.as_str()).map(str::to_string),
        feature_image: tag.get("feature_image").and_then(|v| v.as_str()).map(str::to_string),
        visibility: tag.get("visibility").and_then(|v| v.as_str()).unwrap_or("public").to_string(),
        accent_color: tag.get("accent_color").and_then(|v| v.as_str()).map(str::to_string),
        meta_title: tag.get("meta_title").and_then(|v| v.as_str()).map(str::to_string),
        meta_description: tag.get("meta_description").and_then(|v| v.as_str()).map(str::to_string),
        // Reduced to a code this site publishes in, so an API client cannot
        // store a locale the site has no language for.
        locale: tag.get("locale").and_then(|v| v.as_str()).and_then(vuuut_core::locales::normalise),
    };
    match repos::tags::insert(&state.db, &new).await {
        Ok(t) => {
            crate::webhooks::fire_tag_change(&state, &vuuut_core::models::tag_to_json(&t, None), None, "tag.added");
            let _ = repos::actions::record(&state.db, "tag", &t.id, &user.id, "added").await;
            (StatusCode::CREATED, Json(json!({ "tags": [vuuut_core::models::tag_to_json(&t, None)] }))).into_response()
        }
        Err(e) => from_ghost(e),
    }
}

pub(crate) async fn admin_edit_tag(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Editor).await {
        return r;
    }
    let before = match repos::tags::find_by_id(&state.db, &id).await {
        Ok(Some(tag)) => tag,
        _ => return err(StatusCode::NOT_FOUND, "Tag not found", "NotFoundError"),
    };
    let tag = body.get("tags").and_then(|t| t.as_array()).and_then(|a| a.first()).cloned().unwrap_or(body);
    // Absent key means "leave it alone"; a present key (even empty) is a
    // change, which is what lets a client clear a field.
    let f = |key: &str| tag.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let changes = repos::tags::TagChanges {
        name: f("name"),
        slug: f("slug"),
        description: f("description"),
        feature_image: f("feature_image"),
        visibility: f("visibility"),
        accent_color: f("accent_color"),
        meta_title: f("meta_title"),
        meta_description: f("meta_description"),
        canonical_url: f("canonical_url"),
        og_image: f("og_image"),
        og_title: f("og_title"),
        og_description: f("og_description"),
        twitter_image: f("twitter_image"),
        twitter_title: f("twitter_title"),
        twitter_description: f("twitter_description"),
        codeinjection_head: f("codeinjection_head"),
        codeinjection_foot: f("codeinjection_foot"),
        // An explicit empty string clears it back to "every language"; a
        // value is accepted only in canonical form.
        locale: f("locale").map(|raw| {
            if raw.trim().is_empty() {
                String::new()
            } else {
                vuuut_core::locales::normalise(&raw).unwrap_or_default()
            }
        }),
    };
    match repos::tags::update(&state.db, &id, &changes).await {
        Ok(t) => {
            let current = vuuut_core::models::tag_to_json(&t, None);
            crate::webhooks::fire_tag_change(
                &state,
                &current,
                Some(&vuuut_core::models::tag_to_json(&before, None)),
                "tag.edited",
            );
            ok_json(json!({ "tags": [current] }))
        }
        Err(e) => from_ghost(e),
    }
}

pub(crate) async fn admin_delete_tag(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = crate::permissions::require(&state, &headers, crate::permissions::Role::Editor).await {
        return r;
    }
    let before = match repos::tags::find_by_id(&state.db, &id).await {
        Ok(Some(tag)) => tag,
        _ => return err(StatusCode::NOT_FOUND, "Tag not found", "NotFoundError"),
    };
    match repos::tags::destroy(&state.db, &id).await {
        Ok(()) => {
            crate::webhooks::fire_tag_change(
                &state,
                &vuuut_core::models::tag_to_json(&before, None),
                None,
                "tag.deleted",
            );
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => from_ghost(e),
    }
}

//! Staff permissions shared by Admin API handlers.
use crate::AppState;
use axum::{
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde_json::{json, Value};
use vuuut_core::models::{Post, User};
use vuuut_db::repos;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Contributor,
    Author,
    Editor,
    Administrator,
    Owner,
}

pub fn denied() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"errors":[{"message":"You do not have permission to perform this action.","errorType":"NoPermissionError"}]}))).into_response()
}

pub async fn role(state: &AppState, user: &User) -> Result<Role, Response> {
    if user.status.as_deref() != Some("active") {
        return Err(denied());
    }
    match repos::users::role_name(&state.db, &user.id).await.ok().flatten().as_deref() {
        Some("Owner") => Ok(Role::Owner),
        Some("Administrator") => Ok(Role::Administrator),
        Some("Editor" | "Super Editor") => Ok(Role::Editor),
        Some("Author") => Ok(Role::Author),
        Some("Contributor") => Ok(Role::Contributor),
        _ => Err(denied()),
    }
}

pub async fn require(state: &AppState, headers: &HeaderMap, minimum: Role) -> Result<User, Response> {
    let user = crate::admin::current_user(state, headers).await.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"errors":[{"message":"Authentication required","errorType":"NoPermissionError"}]})),
        )
            .into_response()
    })?;
    if role(state, &user).await? < minimum {
        return Err(denied());
    }
    Ok(user)
}

pub async fn post_access(state: &AppState, user: &User, post: &Post) -> Result<(), Response> {
    if role(state, user).await? >= Role::Editor {
        return Ok(());
    }
    let owns: bool =
        sqlx::query_scalar::<_, i64>("SELECT EXISTS(SELECT 1 FROM posts_authors WHERE post_id = ? AND author_id = ?)")
            .bind(&post.id)
            .bind(&user.id)
            .fetch_one(&state.db)
            .await
            .unwrap_or(0)
            != 0;
    if !owns {
        return Err(denied());
    }
    Ok(())
}

pub async fn post_input(state: &AppState, user: &User, input: &Value, existing: Option<&Post>) -> Result<(), Response> {
    let role = role(state, user).await?;
    if role == Role::Contributor {
        let status = input
            .get("status")
            .and_then(Value::as_str)
            .or_else(|| existing.map(|p| p.status.as_str()))
            .unwrap_or("draft");
        if status != "draft" || existing.is_some_and(|p| p.status != "draft") {
            return Err(denied());
        }
    }
    if role < Role::Editor {
        if let Some(authors) = input.get("authors") {
            let Some(authors) = authors.as_array() else {
                return Err(denied());
            };
            let requested: Vec<_> = authors.iter().filter_map(|a| a.get("id").and_then(Value::as_str)).collect();
            let current = if let Some(post) = existing {
                sqlx::query_scalar::<_, String>(
                    "SELECT author_id FROM posts_authors WHERE post_id = ? ORDER BY sort_order",
                )
                .bind(&post.id)
                .fetch_all(&state.db)
                .await
                .unwrap_or_default()
            } else {
                vec![user.id.clone()]
            };
            if requested.len() != authors.len() || requested != current.iter().map(String::as_str).collect::<Vec<_>>() {
                return Err(denied());
            }
        }
        for key in ["codeinjection_head", "codeinjection_foot"] {
            if let Some(value) = input.get(key) {
                let old = existing.and_then(|p| {
                    if key == "codeinjection_head" {
                        p.codeinjection_head.as_deref()
                    } else {
                        p.codeinjection_foot.as_deref()
                    }
                });
                if value.as_str().filter(|s| !s.is_empty()) != old.filter(|s| !s.is_empty()) {
                    return Err(denied());
                }
            }
        }
        let field = |key: &str| input.get(key).and_then(Value::as_str);
        let lexical = crate::admin::incoming_lexical(input);
        let content = Content {
            html: field("html"),
            lexical: lexical.as_deref(),
            markdown: field("markdown"),
            caption: field("feature_image_caption"),
        };
        if let Err(message) = post_scripts(content, existing) {
            return Err((
                StatusCode::FORBIDDEN,
                Json(json!({"errors":[{"message":message,"errorType":"NoPermissionError"}]})),
            )
                .into_response());
        }
    }
    Ok(())
}

/// What a low role is told when a save would put script on the site.
pub const SCRIPT_REFUSED: &str = "Only an Editor can add scripts. Remove the script from this post, or ask an Editor to add it. Embeds and iframes are fine.";

/// The forms a post's content can arrive in or be stored in. A request may
/// carry several that disagree, and an editor opening the post later sees a
/// different one from the site's readers, so all of them count.
#[derive(Default, Clone, Copy)]
pub struct Content<'a> {
    pub html: Option<&'a str>,
    pub lexical: Option<&'a str>,
    pub markdown: Option<&'a str>,
    pub caption: Option<&'a str>,
}

impl<'a> Content<'a> {
    pub fn of(post: &'a Post) -> Self {
        Content {
            html: post.html.as_deref(),
            lexical: post.lexical.as_deref(),
            markdown: post.markdown.as_deref(),
            caption: post.meta.as_ref().and_then(|m| m.feature_image_caption.as_deref()),
        }
    }

    fn drawn(&self) -> Vec<String> {
        [
            self.html.map(str::to_string),
            self.lexical.map(vuuut_render::lexical::to_html),
            self.markdown.map(vuuut_render::markdown::to_html),
            self.caption.map(str::to_string),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

/// Refuse content with script in it that `existing` does not already have.
///
/// For staff below Editor, who may not use code injection either: the admin
/// is at the same address as the site, so script in a post runs as whoever is
/// signed in and reads it, the Owner included. The caller checks the role.
pub fn post_scripts(new: Content<'_>, existing: Option<&Post>) -> Result<(), &'static str> {
    use vuuut_core::post_scripts::{find, first_new};
    let all = |content: Content<'_>| -> Vec<String> { content.drawn().iter().flat_map(|html| find(html)).collect() };
    let before = || {
        let Some(post) = existing else { return Vec::new() };
        let mut found = all(Content::of(post));
        if let Some(old) = post.mobiledoc.as_deref().filter(|m| !m.trim().is_empty()) {
            found.extend(find(&vuuut_render::lexical::to_html(&vuuut_render::mobiledoc::to_lexical(Some(old)))));
        }
        found
    };
    match first_new(all(new), before) {
        Some(script) => {
            tracing::info!("refused a post with script in it: {}", script.chars().take(120).collect::<String>());
            Err(SCRIPT_REFUSED)
        }
        None => Ok(()),
    }
}

pub async fn edit_user(state: &AppState, actor: &User, target: &User, input: &Value) -> Result<(), Response> {
    let actor_role = role(state, actor).await?;
    let target_role = role(state, target).await?;
    if actor.id != target.id
        && !(actor_role == Role::Owner
            || (actor_role >= Role::Administrator && target_role < Role::Owner)
            || (actor_role == Role::Editor && target_role < Role::Editor))
    {
        return Err(denied());
    }
    if input.get("roles").is_some() || (input.get("status").is_some() && actor_role < Role::Editor) {
        return Err(denied());
    }
    Ok(())
}

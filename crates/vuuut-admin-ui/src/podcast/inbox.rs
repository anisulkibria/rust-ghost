//! The inbox — guest applications, listener questions, feedback and
//! sponsorship enquiries sent from the site. Listener reviews moved to
//! Tools → Reviews (migration 0079).
//!
//! Requests hold a visitor's name and email address. They are shown to
//! staff only and can be deleted outright.

use super::*;

const REQUESTS: &str = "/vuuut/podcast/requests/";

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct RequestForm {
    status: String,
    note: String,
}

pub(crate) async fn request_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(f): Form<RequestForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    if repo::find_request(&state.db, &id).await.is_none() {
        return flash_to(REQUESTS, "error", "That message could not be found.");
    }
    let status = rules::RequestStatus::from_key(&f.status).key();
    match repo::update_request(&state.db, &id, status, &vuuut_core::directory::clean_text(&f.note, 4000)).await {
        Ok(()) => flash_to(REQUESTS, "ok", "Saved."),
        Err(_) => flash_to(REQUESTS, "error", "That could not be saved."),
    }
}

pub(crate) async fn request_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, true).await {
        return r;
    }
    match repo::delete_request(&state.db, &id).await {
        Ok(()) => flash_to(REQUESTS, "ok", "Deleted."),
        Err(_) => flash_to(REQUESTS, "error", "That could not be deleted."),
    }
}

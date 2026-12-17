//! The academic calendar moved to Tools → Calendars in migration 0079: it is
//! the calendar there with `app = 'ims'`, edited like any other and shown on
//! `/institute/calendar/`, in the portal and on the IMS dashboard. This tab
//! opens it (making it the first time).

use super::*;

pub(crate) async fn calendar_page(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    match repo::academic_calendar(&state.db).await {
        Ok(cal) => Redirect::to(&format!("{}{}/", crate::calendars::BASE, cal.id)).into_response(),
        Err(_) => Redirect::to(crate::calendars::BASE).into_response(),
    }
}

//! The academic calendar moved to Tools → Calendars in migration 0079: it is
//! the calendar there with `app = 'ims'`, edited like any other and shown on
//! `/institute/calendar/`, in the portal and on the IMS dashboard. This tab
//! makes it the first time, then opens Calendars & Schedules' All calendars
//! on the Institute's dates.

use super::*;

pub(crate) async fn calendar_page(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Editor, false).await {
        return r;
    }
    match repo::academic_calendar(&state.db).await {
        Ok(_) => Redirect::to("/vuuut/calendars/all/?app=ims").into_response(),
        Err(_) => Redirect::to(crate::calendars::BASE).into_response(),
    }
}

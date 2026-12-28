//! The cards on the Apps hub (`/vuuut/apps/`), and the switch on each.
//!
//! An app is a whole part of the site, so its card is not a tool's: it shows
//! a small drawing of the thing the app makes, says whether the app is on,
//! and turns it on or off where it stands. The switch is the same setting as
//! the one at the top of the app's own settings page — the public pages
//! already answer to it — so the two can never disagree. Switching an app
//! off takes its pages off the site and deletes nothing.
//!
//! The drawings are shapes, not pictures: they take the app's colour, follow
//! light and dark, and stand still for anyone who asked for less motion.

use super::*;

/// The setting that puts an app on the site, and its front page there.
fn on_site(state: &AppState, key: &str) -> Option<(&'static str, bool, String)> {
    macro_rules! app {
        ($settings:expr, $setting:expr, $home:literal) => {{
            let s = $settings;
            Some(($setting, s.enabled, vuuut_core::url::base(&s.paths.public_path($home))))
        }};
    }
    match key {
        "booking" => app!(crate::booking::booking_settings(state), "booking_enabled", "/book/"),
        "communities" => app!(vuuut_api::community::settings(state), "community_enabled", "/community/"),
        "directories" => app!(crate::directory::dir_settings(state), "directory_enabled", "/directory/"),
        // each space has its own address; the card opens the first shown one
        "docs" => {
            let s = vuuut_api::docs::settings(state);
            Some((
                vuuut_core::docs::SETTING_ENABLED,
                s.enabled,
                vuuut_api::docs::first_address(state).unwrap_or_else(|| vuuut_core::url::base("/docs/")),
            ))
        }
        // the store keeps its addresses apart from its settings
        "ecom" => Some((
            "ecom_enabled",
            vuuut_api::ecom::settings(state).enabled,
            vuuut_core::url::base(&vuuut_api::ecom::paths(state).public_path("/shop/")),
        )),
        "events" => app!(vuuut_api::events::settings(state), "events_enabled", "/events/"),
        "forums" => app!(vuuut_api::forums::settings(state), "forums_enabled", "/forums/"),
        "ims" => app!(vuuut_api::ims::settings(state), "ims_enabled", "/institute/"),
        "jobs" => app!(vuuut_api::jobs::settings(state), "jobs_enabled", "/jobs/"),
        "lms" => app!(vuuut_api::lms::settings(state), "lms_enabled", "/courses/"),
        "podcast" => app!(vuuut_api::podcast::settings(state), "podcast_enabled", "/podcast/"),
        "portfolio" => app!(vuuut_api::portfolio::settings(state), "portfolio_enabled", "/portfolio/"),
        "properties" => app!(crate::properties::property_settings(state), "properties_enabled", "/properties/"),
        _ => None,
    }
}

/// Whether an app is on the site.
pub(crate) fn is_on(state: &AppState, key: &str) -> bool {
    on_site(state, key).is_some_and(|(_, on, _)| on)
}

/// An app's front page on the site, when it is on.
pub(crate) fn public_page(state: &AppState, key: &str) -> Option<String> {
    on_site(state, key).filter(|(_, on, _)| *on).map(|(_, _, url)| url)
}

/// Whether the site's hosting plan includes an app. Every one, on a site of
/// one's own.
pub(crate) fn included(state: &AppState, key: &str) -> bool {
    state.limits.allows("limitApps", key)
}

/// Stops at the door of an app the plan does not include. What the site
/// published with it stays online, so its switch still turns it off.
pub(crate) async fn in_plan(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let path = req.uri().path();
    let Some(tool) = crate::app_nav::owner(path).filter(|t| crate::tools::is_app(t.key) && !included(&state, t.key))
    else {
        return next.run(req).await;
    };
    if path.ends_with("/active/") && req.method() == axum::http::Method::POST {
        return next.run(req).await;
    }
    // Somebody signed out goes to the sign-in page, as everywhere.
    let Ok(actor) = require_actor(&state, req.headers()).await else { return next.run(req).await };
    let why = state.limits.error_message("limitApps").unwrap_or("Your plan does not include this app.");
    (
        StatusCode::FORBIDDEN,
        page_for(
            tool.title,
            "",
            Some(&actor.user),
            actor.role,
            &format!(
                r#"<header class="page-head rise"><div><h1>{title}</h1><p class="sub">Not in your plan</p></div></header>
<div class="card padded rise" style="--i:1;text-align:center">
<p class="muted" style="margin:8px 0 16px">{why} What is already on your site with it stays online.</p>
<a class="btn" href="{link}" target="_blank" rel="noopener">See the plans</a> <a class="btn text" href="/vuuut/apps/">Back to Apps</a></div>"#,
                title = esc(tool.title),
                why = esc(why),
                link = esc(state.limits.help_link()),
            ),
            true,
        ),
    )
        .into_response()
}

/// One app's card. `find` is what the search box matches inside it, `line`
/// its live state in a few words, `show` the tab the page is on.
pub(crate) fn card(
    state: &AppState,
    t: &crate::tools::Tool,
    find: &str,
    line: &str,
    may_write: bool,
    show: &str,
) -> String {
    let (_, on, public) = on_site(state, t.key).unwrap_or_default();
    let has = included(state, t.key);
    let line = if has { line } else { "Not in your plan" };
    let switch = if may_write && (has || on) {
        format!(
            r#"<form method="post" action="{home}active/" class="app-switch"><input type="hidden" name="show" value="{show}">
<label class="switch" title="{verb} {title}"><input type="checkbox" name="on" value="1" data-submit-on-change aria-label="{title} is on the site"{ck}><span class="track"><span class="thumb"></span></span></label><noscript><button class="btn text small" type="submit">Save</button></noscript></form>"#,
            home = esc(t.href),
            show = esc(show),
            verb = if on { "Turn off" } else { "Turn on" },
            title = esc(t.title),
            ck = if on { " checked" } else { "" },
        )
    } else {
        String::new()
    };
    format!(
        r#"<article class="tool-card app-card{cls}" id="app-{key}" data-tint="{tint}" data-tool="{key}" data-find="{find}">
<div class="app-scene" aria-hidden="true"><svg viewBox="0 0 320 150" preserveAspectRatio="xMidYMid slice">{scene}</svg></div>
<div class="tool-text"><div class="app-name"><h2><a class="app-link" href="{href}">{title}</a></h2>{switch}</div><p title="{description}">{description}</p></div>
<span class="tool-found" hidden></span>
<div class="app-foot"><span class="tool-state{cls_state}"><i></i>{line}</span>{visit}</div>
</article>"#,
        cls = if on { " is-on" } else { "" },
        cls_state = if on { " on" } else { "" },
        key = esc(t.key),
        tint = t.tint,
        scene = scene(t.key),
        href = t.href,
        title = esc(t.title),
        description = esc(t.description),
        line = esc(line),
        visit = if on {
            format!(
                r#"<a class="app-visit" href="{public}" target="_blank" rel="noopener" title="Open it on the site" aria-label="Open {title} on the site">{open}</a>"#,
                public = esc(&public),
                title = esc(t.title),
                open = svg("open"),
            )
        } else {
            String::new()
        },
    )
}

/// POST `{app home}active/` — the switch on an app's card. Mounted under each
/// app's own address so the permissions middleware judges it as a write to
/// that app.
pub(crate) async fn app_active_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    uri: axum::http::Uri,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let Some(key) = crate::tools::APPS.iter().find(|k| {
        let home = crate::tools::tool(k).href.strip_prefix("/vuuut").unwrap_or("");
        uri.path() == format!("{home}active/")
    }) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if let Err(r) = crate::reviews::guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let Some((setting, _, _)) = on_site(&state, key) else { return StatusCode::NOT_FOUND.into_response() };
    let on = form.get("on").is_some_and(|v| v == "1");
    let back = match form.get("show").map(String::as_str) {
        Some("on") => "/vuuut/apps/?filter=on",
        Some("off") => "/vuuut/apps/?filter=off",
        _ => "/vuuut/apps/",
    };
    let title = crate::tools::tool(key).title;
    if on && !included(&state, key) {
        let why = state.limits.error_message("limitApps").unwrap_or("Your plan does not include this app.").to_string();
        return crate::tools::tool_flash(back, "error", &why);
    }
    if let Err(e) = state.settings.set(&state.db, setting, &serde_json::json!(on)).await {
        tracing::error!("apps: switching {key} failed: {}", e.message());
        return crate::tools::tool_flash(back, "error", &format!("{title} could not be switched. Check the logs."));
    }
    let message = if on {
        format!("{title} is on. Its pages are on the site.")
    } else {
        format!("{title} is off. Its pages are off the site, and everything in it is kept.")
    };
    crate::tools::tool_saved(&state, back, &message)
}

// ---------------------------------------------------------------------------
// the drawings
// ---------------------------------------------------------------------------

/// A box. The class picks its fill: `p` paper, `a` the app's colour, `s` a
/// soft wash of it, `l` a line of text.
fn r(class: &str, x: i32, y: i32, w: i32, h: i32, round: i32) -> String {
    format!(r#"<rect class="{class}" x="{x}" y="{y}" width="{w}" height="{h}" rx="{round}"/>"#)
}

fn o(class: &str, x: i32, y: i32, radius: i32) -> String {
    format!(r#"<circle class="{class}" cx="{x}" cy="{y}" r="{radius}"/>"#)
}

fn d(class: &str, path: &str) -> String {
    format!(r#"<path class="{class}" d="{path}"/>"#)
}

/// A group that moves when the card is pointed at: `up`, `down`, `left`,
/// `right` or `pop`.
fn g(moves: &str, parts: &[String]) -> String {
    format!(r#"<g class="mv {moves}">{}</g>"#, parts.concat())
}

fn scene(key: &str) -> String {
    match key {
        // a month, one day taken, and the appointment it holds
        "booking" => {
            let mut month = vec![r("p", 66, 26, 136, 118, 12), r("a", 66, 26, 136, 24, 12), r("a", 66, 38, 136, 12, 0)];
            for row in 0..4 {
                for col in 0..6 {
                    let class = if (row, col) == (1, 3) { "a" } else { "l" };
                    month.push(r(class, 78 + col * 20, 60 + row * 20, 12, 12, 4));
                }
            }
            g("up", &month)
                + &*g("right", &[
                    r("p", 178, 66, 92, 48, 11),
                    r("a", 188, 76, 5, 28, 2),
                    r("l", 201, 78, 54, 7, 3),
                    r("s", 201, 93, 36, 7, 3),
                ])
        }
        // people, and what runs between them
        "communities" => {
            d("w", "M92 92 L160 58 L232 88 M160 58 L168 118 L232 88 M92 92 L168 118")
                + &*g("up", &[o("p", 160, 58, 24), o("a", 160, 51, 8), d("a", "M146 72a14 11 0 0 1 28 0z")])
                + &*g("left", &[o("p", 92, 92, 19), o("s", 92, 87, 6), d("s", "M81 103a11 9 0 0 1 22 0z")])
                + &*g("right", &[o("p", 232, 88, 21), o("s", 232, 82, 7), d("s", "M220 100a12 10 0 0 1 24 0z")])
                + &*g("down", &[o("p", 168, 118, 15), o("a", 168, 114, 5), d("a", "M159 127a9 7 0 0 1 18 0z")])
        }
        // listings, with their stars
        "directories" => (0..3)
            .map(|i| {
                let (x, y) = (66 + i * 14, 24 + i * 42);
                let mut row = vec![
                    r("p", x, y, 176, 34, 10),
                    r(if i == 1 { "a" } else { "s" }, x + 7, y + 6, 26, 22, 6),
                    r("l", x + 42, y + 9, 72 - i * 10, 6, 3),
                ];
                for star in 0..5 {
                    row.push(o(if star < 4 { "a" } else { "l" }, x + 45 + star * 10, y + 24, 3));
                }
                g(["right", "left", "right"][i as usize], &row)
            })
            .collect(),
        // a page beside its contents, and an update that has just come out
        "docs" => g("left", &[
            r("p", 52, 26, 58, 118, 11),
            r("a", 62, 38, 36, 6, 3),
            r("l", 62, 54, 28, 6, 3),
            r("l", 62, 68, 34, 6, 3),
            r("l", 62, 82, 24, 6, 3),
            r("l", 62, 96, 32, 6, 3),
        ]) + &*g("up", &[
            r("p", 118, 26, 112, 118, 11),
            r("a", 130, 40, 62, 9, 4),
            r("l", 130, 60, 88, 6, 3),
            r("l", 130, 73, 80, 6, 3),
            r("s", 130, 88, 88, 30, 6),
        ]) + &*g("pop", &[
            r("p", 204, 78, 74, 46, 11),
            o("a", 219, 94, 5),
            r("l", 230, 91, 36, 6, 3),
            r("s", 214, 107, 46, 6, 3),
        ]),
        // a shelf of products
        "ecom" => (0..3)
            .map(|i| {
                let (x, y) = (58 + i * 72, if i == 1 { 24 } else { 36 });
                g(if i == 1 { "up" } else { "down" }, &[
                    r("p", x, y, 62, 92, 11),
                    r(if i == 1 { "a" } else { "s" }, x + 7, y + 7, 48, 44, 7),
                    r("l", x + 7, y + 59, 38, 6, 3),
                    r(if i == 1 { "a" } else { "s" }, x + 7, y + 72, 25, 12, 6),
                ])
            })
            .collect(),
        // a ticket, torn along its stub
        "events" => g("left", &[
            d("p", "M66 40h122v12a6 6 0 0 0 0 0v58H66a10 10 0 0 1-10-10V50a10 10 0 0 1 10-10z"),
            r("a", 70, 54, 40, 42, 9),
            r("k", 79, 62, 22, 5, 2),
            r("k", 82, 73, 16, 14, 3),
            r("l", 122, 58, 52, 7, 3),
            r("s", 122, 73, 38, 7, 3),
            r("s", 122, 88, 46, 7, 3),
        ]) + &*g("right", &[
            d("p", "M192 40h62a10 10 0 0 1 10 10v50a10 10 0 0 1-10 10h-62z"),
            r("a", 208, 56, 4, 38, 1),
            r("a", 216, 56, 8, 38, 1),
            r("a", 228, 56, 3, 38, 1),
            r("a", 235, 56, 7, 38, 1),
            r("a", 246, 56, 3, 38, 1),
        ]),
        // a question, an answer, and somebody agreeing
        "forums" => {
            g("left", &[
                d("p", "M72 26h118a12 12 0 0 1 12 12v26a12 12 0 0 1-12 12H88l-14 12V76a12 12 0 0 1-14-12V38a12 12 0 0 1 12-12z"),
                r("l", 76, 40, 92, 7, 3),
                r("l", 76, 55, 62, 7, 3),
            ]) + &*g("right", &[
                d("a", "M150 88h98a12 12 0 0 1 12 12v18a12 12 0 0 1-12 12v12l-14-12h-84a12 12 0 0 1-12-12v-18a12 12 0 0 1 12-12z"),
                r("k", 154, 101, 76, 6, 3),
                r("k", 154, 114, 50, 6, 3),
            ]) + &*g("pop", &[o("p", 226, 60, 14), d("a", "M219 60l5 5 9-10-2-2-7 8-3-3z")])
        }
        // the week's timetable
        "ims" => {
            let mut week = vec![r("p", 62, 24, 196, 120, 12)];
            for col in 0..5 {
                week.push(r("l", 78 + col * 35, 36, 22, 6, 3));
            }
            let lessons = [(0, 0, "a"), (1, 0, "s"), (3, 0, "s"), (4, 0, "a"), (0, 1, "s"), (2, 1, "a"), (3, 1, "s"), (1, 2, "a"), (2, 2, "s"), (4, 2, "s")];
            let blocks: String =
                lessons.iter().map(|(col, row, class)| r(class, 74 + col * 35, 52 + row * 29, 30, 23, 6)).collect();
            g("up", &week) + &*g("down", &[blocks])
        }
        // applicants on their way along the pipeline
        "jobs" => (0..3)
            .map(|i| {
                let x = 58 + i * 72;
                let mut column = vec![r("q", x, 24, 62, 120, 11), r(["s", "s", "a"][i as usize], x + 8, 33, 26, 6, 3)];
                for card in 0..(3 - i) {
                    let y = 47 + card * 31;
                    column.push(r("p", x + 6, y, 50, 25, 7));
                    column.push(o(if i == 2 { "a" } else { "s" }, x + 17, y + 12, 6));
                    column.push(r("l", x + 28, y + 10, 21, 5, 2));
                }
                g(["up", "down", "up"][i as usize], &column)
            })
            .collect(),
        // a lesson playing, and the ones around it
        "lms" => g("left", &[
            r("p", 52, 30, 138, 100, 12),
            r("a", 60, 38, 122, 62, 7),
            o("k", 121, 69, 15),
            d("a", "M117 61l12 8-12 8z"),
            r("l", 62, 110, 118, 7, 3),
            r("a", 62, 110, 66, 7, 3),
        ]) + &*(0..3)
            .map(|i| {
                let y = 32 + i * 34;
                g("right", &[
                    r("p", 200, y, 74, 28, 8),
                    o(if i < 2 { "a" } else { "l" }, 213, y + 14, 6),
                    r("l", 225, y + 11, 38 - i * 5, 6, 3),
                ])
            })
            .collect::<String>(),
        // an episode's sound
        "podcast" => {
            let heights = [22, 44, 30, 66, 48, 88, 58, 100, 70, 46, 82, 54, 34, 62, 28, 42, 18];
            let bars: String = heights
                .iter()
                .enumerate()
                .map(|(i, h)| {
                    format!(
                        r#"<rect class="bar {}" style="--n:{i}" x="{}" y="{}" width="8" height="{h}" rx="4"/>"#,
                        if i < 9 { "a" } else { "s" },
                        62 + i as i32 * 12,
                        75 - h / 2,
                    )
                })
                .collect();
            bars + &*g("pop", &[o("p", 158, 75, 23), d("a", "M151 63l19 12-19 12z")])
        }
        // work, hung on a wall
        "portfolio" => {
            g("left", &[r("p", 58, 24, 92, 72, 9), r("a", 64, 30, 80, 60, 5), d("k", "M64 86l24-30 17 18 12-11 27 23v4H64z")])
                + &*g("up", &[r("p", 158, 24, 52, 44, 9), r("s", 164, 30, 40, 32, 5)])
                + &*g("right", &[r("p", 218, 24, 46, 72, 9), r("s", 224, 30, 34, 60, 5), o("a", 241, 54, 9)])
                + &*g("down", &[r("p", 58, 104, 60, 40, 9), r("s", 64, 110, 48, 28, 5)])
                + &*g("down", &[r("p", 126, 76, 84, 68, 9), r("s", 132, 82, 72, 56, 5), d("a", "M132 134l20-24 14 14 10-9 28 23H132z")])
        }
        // a street, and the house you came for
        "properties" => {
            g("up", &[d("p", "M60 144V92l32-24 32 24v52z"), r("s", 82, 112, 20, 32, 3), r("s", 72, 94, 12, 11, 2), r("s", 100, 94, 12, 11, 2)])
                + &*g("up", &[d("p", "M196 144V92l32-24 32 24v52z"), r("s", 218, 112, 20, 32, 3), r("s", 208, 94, 12, 11, 2), r("s", 236, 94, 12, 11, 2)])
                + &*g("down", &[d("a", "M122 144V84l38-28 38 28v60z"), r("k", 149, 108, 22, 36, 3), r("k", 134, 88, 14, 13, 2), r("k", 172, 88, 14, 13, 2)])
                + &*g("pop", &[d("p", "M160 58c-11-13-16-19-16-27a16 16 0 0 1 32 0c0 8-5 14-16 27z"), o("a", 160, 31, 6)])
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_has_a_drawing_of_its_own() {
        let drawings: Vec<String> = crate::tools::APPS.iter().map(|k| scene(k)).collect();
        assert!(drawings.iter().all(|d| d.len() > 200));
        let different: std::collections::HashSet<&String> = drawings.iter().collect();
        assert_eq!(different.len(), crate::tools::APPS.len());
    }
}

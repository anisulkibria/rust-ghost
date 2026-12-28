//! Tools → Dummy content: fill a site with demonstration content, and take it
//! away again.
//!
//! One screen, `/vuuut/demos/`, organised by where the content belongs:
//!
//! * **App samples** — each of the apps gets its sample, linked to the
//!   Apps page (`/vuuut/apps/`): store products, directory listings, courses, a
//!   booking business, a podcast, a portfolio, an events programme, a job
//!   board, an estate agency, forums and a community.
//! * **Theme demo content** — every installed theme that ships a `demo/`
//!   folder (a Ghost export, a Shopify product CSV) can install it here; see
//!   [`theme_files`] for the file format.
//! * **Core dummy content** and **Custom content** — the site's own posts, pages,
//!   tags, authors, members and menus.
//! * **Generated content** — every batch still on the site, each removable,
//!   or all of it at once.
//!
//! The content itself (titles, bodies, people, products) is written by
//! [`vuuut_core::demos`]; what was made is recorded by
//! [`vuuut_db::repos::demos`], which is also where removal decides what may
//! go. Removal deletes all of a batch, edited or not; only what the site's
//! own records still depend on stays (a tag or author on your own posts, a
//! product with real orders, a service with real bookings).
//! The Podcast, Portfolio, Events, Jobs, Properties, Forums and Community
//! samples come from those tools’ own loaders; the records they make are found
//! by comparing ids before and after and recorded row by row, so removing the
//! batch removes the whole sample, edited or not.
//!
//! ## What generating does not do
//!
//! Generated content goes straight in through the repos, not through the
//! editor's save path, so it never sends a newsletter, posts to Slack or
//! social accounts, or fires webhooks: demonstration material must not
//! announce itself. Menu links are appended to the existing menus and removed
//! one by one, so a site's own menu is never replaced.
//!
//! ## The security contract
//!
//! Administrator and above, every write origin-checked. The screen creates
//! staff accounts and members, so it is not offered to lower roles even
//! through Permissions (it is not in the permissions catalogue, which leaves
//! the role check in force). Generated staff are Authors or Contributors with
//! a password hash nothing can match, so nobody can sign in as one; every
//! generated address is `@example.com`, and generated members have email
//! disabled. A batch id from the form is checked to be an object id and to
//! exist before it is used; a theme name is looked up among the installed
//! themes, never joined onto a path.

use super::*;
use vuuut_core::demos::{self as rules, Generator, Kind, Menu, Plan, Sample};
use vuuut_db::repos::demos as repo;

pub(crate) mod theme_files;
use theme_files::ThemeDemo;

const BASE: &str = "/vuuut/demos/";
// Concurrent demo requests share the batch tables and the site's menus.
static DUMMY_WRITES: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Stored as a generated author's password. Not a bcrypt hash, so
/// `bcrypt::verify` fails against it for every password there is.
const NO_PASSWORD: &str = "!dummy-content-cannot-sign-in";

async fn guard(state: &AppState, headers: &HeaderMap, writes: bool) -> Result<Actor, Response> {
    let actor = require_role(state, headers, Role::Administrator).await?;
    if writes && !vuuut_api::forms::same_origin(headers, &state.site_url()) {
        return Err((StatusCode::FORBIDDEN, "This request did not come from the admin.").into_response());
    }
    Ok(actor)
}

fn flash_to(kind: &str, message: &str) -> Response {
    crate::tools::tool_flash(BASE, kind, message)
}

/// The kinds Custom content offers: the site's own content. Each tool's
/// kinds are offered on that tool's card instead.
const CUSTOM_KINDS: [Kind; 6] = [Kind::Tags, Kind::Users, Kind::Posts, Kind::Pages, Kind::Members, Kind::Navigation];

/// A tool card: the tool, how it is drawn, and what it makes.
struct ToolCard {
    key: &'static str,
    name: &'static str,
    tool: &'static str,
    href: &'static str,
    icon: &'static str,
    tint: &'static str,
    hint: &'static str,
    /// Whether the content carries photos that can be left out.
    photos: bool,
    /// The versions a theme's demo uses, as `(sample key, label)`. Empty for
    /// an app with one sample. The first is the card's own key.
    variants: &'static [(&'static str, &'static str)],
}

/// The loader samples a variant loads, recorded as one batch: a theme's
/// app content together with the notice board that theme pairs it with.
fn sample_keys(key: &str) -> Vec<&str> {
    match key {
        "ims-school" => vec!["ims-school", "notices-school"],
        "ims-university" => vec!["ims-university", "notices-university"],
        "events-city" => vec!["events-city", "notices-office"],
        "events-ngo" => vec!["events-ngo", "notices-ngo"],
        key => vec![key],
    }
}

const TOOL_CARDS: &[ToolCard] = &[
    ToolCard {
        key: "store",
        name: "Store",
        tool: "E-commerce",
        href: "/vuuut/ecom/",
        icon: "store",
        tint: "green",
        hint: "Products with prices and photos, ready to sell.",
        photos: true,
        variants: &[],
    },
    ToolCard {
        key: "directory",
        name: "Directory",
        tool: "Directory",
        href: "/vuuut/directories/",
        icon: "library",
        tint: "teal",
        hint: "Places in four cities with hours, maps and contact details.",
        photos: true,
        variants: &[],
    },
    ToolCard {
        key: "courses",
        name: "Courses",
        tool: "LMS",
        href: "/vuuut/lms/",
        icon: "school",
        tint: "amber",
        hint: "Complete courses with lessons, quizzes, students and reviews.",
        photos: false,
        variants: &[("courses", "Academy"), ("courses-languages", "Language school")],
    },
    ToolCard {
        key: "booking",
        name: "Booking",
        tool: "Booking",
        href: "/vuuut/booking/",
        icon: "calendar",
        tint: "teal",
        hint: "Services, a team, opening hours and sample bookings.",
        photos: false,
        variants: &[
            ("booking", "Wellness studio"),
            ("booking-dental", "Dental practice"),
            ("booking-legal", "Law firm"),
            ("booking-hvac", "Heating and cooling company"),
            ("booking-plumber", "Plumber"),
            ("booking-restaurant", "Restaurant"),
        ],
    },
    ToolCard {
        key: "podcast",
        name: "Podcast",
        tool: "Podcast",
        href: "/vuuut/podcast/",
        icon: "mic",
        tint: "purple",
        hint: "A show with episodes, hosts, guests, sponsors and reviews.",
        photos: false,
        variants: &[
            ("podcast", "Conversation show"),
            ("podcast-crime", "True crime show"),
            ("podcast-network", "Network of three shows"),
        ],
    },
    ToolCard {
        key: "portfolio",
        name: "Portfolio",
        tool: "Portfolio",
        href: "/vuuut/portfolio/",
        icon: "work",
        tint: "blue",
        hint: "Projects with photos and the profile of whoever made them.",
        photos: false,
        variants: &[
            ("portfolio", "Designer"),
            ("portfolio-studio", "Design studio"),
            ("agency-studio", "Digital agency"),
            ("designer-developer", "Web and brand designer"),
            ("designer-photographer", "Designer and photographer"),
            ("product-designer", "Product designer"),
            ("factory", "Factory"),
            ("growth-agency", "Growth agency"),
            ("growth-consultant", "Growth consultant"),
            ("interior-studio", "Interior studio"),
            ("photo-studio", "Photographer"),
        ],
    },
    ToolCard {
        key: "events",
        name: "Events",
        tool: "Events",
        href: "/vuuut/events/",
        icon: "event",
        tint: "red",
        hint: "Events in calendars and venues, with tickets and attendees.",
        photos: false,
        variants: &[
            ("events", "Workshops and talks"),
            ("events-university", "University"),
            ("events-school", "School"),
            ("events-city", "Public meetings"),
            ("events-ngo", "Charity"),
            ("events-tours", "Tour departures"),
        ],
    },
    ToolCard {
        key: "jobs",
        name: "Jobs",
        tool: "Jobs",
        href: "/vuuut/jobs/",
        icon: "badge",
        tint: "blue",
        hint: "Jobs from several employers, with salaries and applications.",
        photos: false,
        variants: &[("jobs", "Job board"), ("jobs-university", "University careers")],
    },
    ToolCard {
        key: "docs",
        name: "Docs and updates",
        tool: "Docs & Updates",
        href: "/vuuut/docs/",
        icon: "book",
        tint: "blue",
        hint: "Documentation, a helpdesk and updates for a made-up product.",
        photos: false,
        variants: &[],
    },
    ToolCard {
        key: "ims",
        name: "Institute",
        tool: "Institute",
        href: "/vuuut/ims/",
        icon: "school",
        tint: "blue",
        hint: "A school or university with classes, staff, students and a notice board.",
        photos: false,
        variants: &[
            ("ims", "Greenfield Model School"),
            ("ims-school", "Brightwater International School"),
            ("ims-university", "Northbridge University"),
        ],
    },
    ToolCard {
        key: "properties",
        name: "Properties",
        tool: "Properties",
        href: "/vuuut/properties/",
        icon: "house",
        tint: "green",
        hint: "Twelve homes for sale and to rent with photos and agents.",
        photos: false,
        variants: &[],
    },
    ToolCard {
        key: "forums",
        name: "Forums",
        tool: "Forums",
        href: "/vuuut/forums/",
        icon: "forum",
        tint: "blue",
        hint: "Ten forums with members, topics, replies and accepted answers.",
        photos: false,
        variants: &[],
    },
    ToolCard {
        key: "community",
        name: "Community",
        tool: "Community",
        href: "/vuuut/networks/",
        icon: "group",
        tint: "purple",
        hint: "Member profiles, groups and two weeks of posts and comments.",
        photos: false,
        variants: &[],
    },
];

/// What a batch is called on the screen.
fn batch_name(label: &str) -> String {
    if label == "full" {
        return "Core demo content".into();
    }
    if let Some(key) = label.strip_prefix("tool:") {
        if let Some(theme) = key.strip_prefix("store-") {
            return format!("Store: {} products", title_case(theme));
        }
        if let Some(theme) = key.strip_prefix("docs-") {
            return format!("Docs and updates: {} pages", title_case(theme));
        }
        for c in TOOL_CARDS {
            if let Some((_, variant)) = c.variants.iter().find(|(k, _)| *k == key) {
                return format!("{}: {variant}", c.name);
            }
            if c.key == key {
                return c.name.to_string();
            }
        }
        return Some(sample_label(key))
            .filter(|l| !l.is_empty())
            .map(|l| format!("{l} sample"))
            .unwrap_or_else(|| "App content".into());
    }
    if let Some(cmd) = label.strip_prefix("cli:") {
        return format!("{} sample (command line)", title_case(cmd.trim_start_matches("seed-")));
    }
    if let Some(theme) = label.strip_prefix("theme:") {
        return format!("{} theme demo", title_case(theme));
    }
    if label.starts_with("demo:") {
        return "Theme demo".into();
    }
    "Custom content".into()
}

// ---------------------------------------------------------------------------
// The screen
// ---------------------------------------------------------------------------

pub(crate) async fn demos_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let batches = repo::batches(&state.db).await;
    let full = Plan::full(true);

    let full_list: String = Kind::ALL
        .into_iter()
        .filter(|k| full.count(*k) > 0)
        .map(|k| match k {
            Kind::Navigation => "<li>Navigation links</li>".to_string(),
            _ => format!(
                r#"<li><span class="dm-count">{n}</span><span>{label}</span></li>"#,
                n = full.count(k),
                label = esc(k.label())
            ),
        })
        .collect();

    let custom_rows: String = CUSTOM_KINDS
        .into_iter()
        .map(|k| {
            let control = if k == Kind::Navigation {
                r#"<label class="switch"><input type="checkbox" id="dm-count-navigation" name="count_navigation" value="1" aria-describedby="dm-hint-navigation"><span class="track"><span class="thumb"></span></span></label>"#.to_string()
            } else {
                format!(
                    r#"<input class="dm-number" type="number" id="dm-count-{key}" name="count_{key}" min="0" max="{max}" value="0" inputmode="numeric" aria-describedby="dm-hint-{key}">"#,
                    key = k.key(),
                    max = k.max(),
                )
            };
            format!(
                r#"<div class="dm-row"><div class="dm-copy"><label class="dm-title" for="dm-count-{key}">{label}</label><p class="dm-detail" id="dm-hint-{key}">{hint}{limit}</p></div>{control}</div>"#,
                key = k.key(),
                label = esc(k.label()),
                hint = esc(k.hint()),
                limit = if k == Kind::Navigation { String::new() } else { format!(" Up to {}.", k.max()) },
            )
        })
        .collect();

    let generated = if batches.is_empty() {
        r#"<div class="card padded"><p class="muted dm-empty">Nothing generated yet. Every batch of tool, theme, demo and custom content appears here, ready to remove.</p></div>"#.to_string()
    } else {
        let rows: String = batches
            .iter()
            .map(|b| {
                let mut left: Vec<String> = b.remaining.iter().map(|(k, n)| rules::counted(*n, *k)).collect();
                if b.tool_rows > 0 {
                    left.push(format!("{} tool {}", b.tool_rows, if b.tool_rows == 1 { "record" } else { "records" }));
                }
                if b.settings > 0 {
                    left.push(format!("{} changed {}", b.settings, if b.settings == 1 { "setting" } else { "settings" }));
                }
                let (tint, icon) = if b.label == "full" {
                    ("purple", "layout")
                } else if let Some(card) = b.label.strip_prefix("tool:").and_then(|k| TOOL_CARDS.iter().find(|c| c.key == k)) {
                    (card.tint, card.icon)
                } else if b.label.starts_with("theme:") || b.label.starts_with("demo:") {
                    ("pink", "themes")
                } else {
                    ("blue", "tune")
                };
                format!(
                    r#"<div class="dm-choice dm-batch"><span class="ic tint-{tint}">{ic}</span><div class="dm-copy"><h3 class="dm-title">{name}</h3>
<p class="dm-detail">{left} still on the site</p><p class="dm-detail">{when} · {who}</p></div>
<form class="dm-choice-actions" method="post" action="{BASE}remove/" data-confirm="Remove this batch|Deletes all the demo content in this batch, including anything edited since. Only what your own content still uses stays.">
<input type="hidden" name="batch" value="{id}"><button class="btn tonal small danger" type="submit">Remove</button></form></div>"#,
                    ic = svg(icon),
                    name = esc(&batch_name(&b.label)),
                    when = esc(&friendly_date(&b.created_at)),
                    left = esc(&rules::join_and(&left)),
                    who = esc(b.created_by.as_deref().unwrap_or("a former staff member")),
                    id = esc(&b.id),
                )
            })
            .collect();
        format!(r#"<div class="card dm-choices">{rows}</div>"#)
    };

    // The batch a card loaded, if it is still listed: its card swaps its
    // generate or install button for a remove button.
    let loaded = |label: &str| batches.iter().find(|b| b.label == label).map(|b| b.id.as_str());
    // The store's versions: a general shop, and each theme's own products.
    let store_sets: Vec<(String, String)> = std::iter::once(("store".to_string(), "General store".to_string()))
        .chain(
            theme_files::store_sets(&state.config.themes_dir())
                .into_iter()
                .map(|(theme, _)| (format!("store-{theme}"), format!("{} products", title_case(&theme)))),
        )
        .collect();
    // The same for documentation: the made-up product's, and each theme's.
    let mut docs_sets: Vec<(String, String)> = theme_files::docs_sets(&state.config.themes_dir())
        .into_iter()
        .map(|theme| (format!("docs-{theme}"), format!("{} pages", title_case(&theme))))
        .collect();
    if !docs_sets.is_empty() {
        docs_sets.insert(0, ("docs".to_string(), "Orchard, a planner".to_string()));
    }
    let tool_cards: String = TOOL_CARDS
        .iter()
        .map(|c| {
            let variants: Vec<(String, String)> = if c.key == "store" {
                store_sets.clone()
            } else if c.key == "docs" {
                docs_sets.clone()
            } else {
                c.variants.iter().map(|(k, l)| (k.to_string(), l.to_string())).collect()
            };
            let control = match Sample::from_key(c.key) {
                _ if !variants.is_empty() => format!(
                    r#"<label class="dm-qty"><span class="sr-only">Which {name}</span><select class="dm-select" name="variant" aria-label="Which {name}">{options}</select></label>"#,
                    name = esc(&c.name.to_lowercase()),
                    options = variants
                        .iter()
                        .map(|(k, l)| format!(r#"<option value="{}">{}</option>"#, esc(k), esc(l)))
                        .collect::<String>(),
                ),
                Some(sample) => format!(
                    r#"<label class="dm-qty"><span class="sr-only">How many</span><input class="dm-number" type="number" name="count" min="1" max="{max}" value="{n}" inputmode="numeric" aria-label="How many {name}"></label>"#,
                    max = sample.kind().max(),
                    n = sample.default_count(),
                    name = esc(&c.name.to_lowercase()),
                ),
                None => String::new(),
            };
            let photos = if c.photos { r#"<label class="dm-check"><input type="checkbox" name="images" value="1" checked> Photos</label>"# } else { "" };
            // Loaded in any of its versions: the card removes that batch.
            let batch = std::iter::once(c.key.to_string())
                .chain(variants.iter().map(|(k, _)| k.clone()))
                .find_map(|k| loaded(&format!("tool:{k}")).map(|id| (id, k)));
            let (open, chip, foot) = match batch {
                Some((id, k)) => {
                    // Which version is on the site, when there is a choice.
                    let version = variants.iter().find(|(v, _)| *v == k).map(|(_, l)| l.as_str());
                    let chip = match version {
                        Some(l) => format!(r#"<span class="chip tonal">Loaded: {}</span>"#, esc(l)),
                        None => r#"<span class="chip tonal">Loaded</span>"#.to_string(),
                    };
                    (remove_form_open(id), chip, REMOVE_BUTTON.to_string())
                }
                None => (
                    format!(r#"<form method="post" action="{BASE}tool/" class="dm-tile"><input type="hidden" name="tool" value="{}">"#, c.key),
                    String::new(),
                    format!(r#"{control}{photos}<button class="btn tonal small" type="submit">Generate</button>"#),
                ),
            };
            format!(
                r#"{open}
<div class="dm-tile-top"><span class="ic tint-{tint}">{ic}</span>{chip}</div>
<h3 class="dm-title">{name}</h3><p class="dm-theme-name"><a href="{href}">{tool}</a></p>
<p class="dm-detail dm-clamp" title="{hint}">{hint}</p>
<div class="dm-tile-foot">{foot}</div></form>"#,
                tint = c.tint,
                ic = svg(c.icon),
                name = esc(c.name),
                href = c.href,
                tool = esc(c.tool),
                hint = esc(c.hint),
            )
        })
        .collect();

    let active_theme = state.theme.read().await.name.clone();
    let mut themes = theme_files::discover(&state.config.themes_dir());
    themes.sort_by_key(|d| d.theme != active_theme);
    let theme_cards = if themes.is_empty() {
        format!(
            r#"<div class="dm-tile dm-tile-empty"><div class="dm-tile-top"><span class="ic tint-pink">{}"#,
            svg("themes")
        ) + r#"</span></div><h3 class="dm-title">No installed theme ships demo content</h3><p class="dm-detail">A theme can include a <code>demo/</code> folder with a Ghost content export (<code>.json</code>) or a Shopify product CSV. It shows up here, ready to install and remove.</p></div>"#
    } else {
        themes.iter().map(|d| theme_card(d, &active_theme, loaded(&format!("theme:{}", d.theme)))).collect()
    };

    let remove_all = if batches.is_empty() {
        String::new()
    } else {
        format!(
            r#"<form method="post" action="{BASE}remove/" data-confirm="Remove all demo content|Deletes all the demo content on the site, including anything edited since. Only what your own content still uses stays."><input type="hidden" name="batch" value="all"><button class="btn tonal small danger" type="submit">{} Remove all demo content</button></form>"#,
            svg("delete")
        )
    };

    page_for_role(
        actor.role,
        "Demo content",
        "tools",
        Some(&actor.user),
        &format!(
            r##"{head}{banner}
<nav class="dm-jump" aria-label="On this page">
<a href="#dm-themes">{themes_ic}<span>Theme demos</span><b>{n_themes}</b></a>
<a href="#dm-tools">{tools_ic}<span>App samples</span><b>{n_tools}</b></a>
<a href="#dm-core">{full_ic}<span>Core content</span></a>
<a href="#dm-custom">{custom_ic}<span>Custom</span></a>
<a href="#dm-generated">{gen_ic}<span>Generated</span><b>{n_batches}</b></a>
</nav>

<section class="dm-sec" id="dm-themes" aria-labelledby="dm-themes-title">
<div class="dm-section-head"><div><h2 id="dm-themes-title">Theme demos</h2><p class="dm-detail">A whole site in one click: the posts, pages, menus and app samples a theme ships in its <code>demo/</code> folder. Existing posts, pages and menu links are kept.</p></div><a href="/vuuut/themes/">Manage themes</a></div>
<div class="dm-tiles">{theme_cards}</div>
</section>

<section class="dm-sec" id="dm-tools" aria-labelledby="dm-tools-title">
<div class="dm-section-head"><div><h2 id="dm-tools-title">App samples</h2><p class="dm-detail">Sample content for each app. Every batch can be removed again below.</p></div><a href="/vuuut/apps/">All apps</a></div>
<div class="dm-tiles">{tool_cards}</div>
</section>

<section class="dm-sec card padded dm-card dm-core" id="dm-core" aria-labelledby="dm-full-title">
<header class="dm-card-head"><span class="ic tint-purple">{full_ic}</span><div>
<h2 id="dm-full-title">Core demo content</h2>
<p class="dm-detail">The site's own content: posts, pages, tags, authors, members and menus. App content comes from the app samples above. Existing pages and menu links are kept.</p>
</div></header>
<ul class="dm-list">{full_list}</ul>
<form method="post" action="{BASE}full/" class="dm-actions">
<label class="dm-check"><input type="checkbox" name="images" value="1" checked> Include Unsplash photos</label>
<button class="btn" type="submit">Generate core demo content</button>
</form>
</section>

<section class="dm-sec card padded dm-card dm-custom" id="dm-custom" aria-labelledby="dm-custom-title">
<header class="dm-card-head"><span class="ic tint-blue">{custom_ic}</span><div>
<h2 id="dm-custom-title">Custom content</h2>
<p class="dm-detail">Set a quantity for each kind of content you want to generate.</p>
</div></header>
<form method="post" action="{BASE}custom/">
<div class="dm-rows">{custom_rows}</div>
<div class="dm-options">
<div><label class="field fixed"><select name="status" aria-describedby="dm-status-hint"><option value="published" selected>Published</option><option value="draft">Draft</option></select><span>Publishing status</span>{caret}</label>
<p class="dm-detail" id="dm-status-hint">For posts and pages.</p></div>
<label class="dm-check"><input type="checkbox" name="images" value="1"> Include Unsplash photos</label>
<button class="btn" type="submit">Generate custom content</button>
</div>
</form>
</section>

<section class="dm-sec dm-generated" id="dm-generated" aria-labelledby="dm-generated-title">
<div class="dm-section-head"><div><h2 id="dm-generated-title">Generated content</h2><p class="dm-detail">Every batch you've made, with what is still on the site. Removing a batch deletes all of it.</p></div>{remove_all}</div>
{generated}
</section>"##,
            n_themes = themes.len(),
            n_tools = TOOL_CARDS.len(),
            n_batches = batches.len(),
            themes_ic = svg("themes"),
            tools_ic = svg("box"),
            gen_ic = svg("history"),
            head = crate::tools::tool_head("dummies", None, ""),
            banner = flash_banner(&q),
            full_ic = svg("layout"),
            custom_ic = svg("tune"),
            caret = SELECT_CARET,
        ),
        true,
    )
    .into_response()
}

/// What a loader sample is called on this screen.
fn sample_label(key: &str) -> String {
    match key {
        "portfolio-studio" => "Portfolio (studio)".to_string(),
        "booking-dental" => "Booking (dental practice)".to_string(),
        "booking-legal" => "Booking (law firm)".to_string(),
        "booking-hvac" => "Booking (heating and cooling company)".to_string(),
        "booking-plumber" => "Booking (plumber)".to_string(),
        "booking-restaurant" => "Booking (restaurant)".to_string(),
        "ims-university" => "Institute (university)".to_string(),
        "events-university" => "Events (university programme)".to_string(),
        "jobs-university" => "Jobs (university careers)".to_string(),
        "ims-school" => "Institute (English-medium school)".to_string(),
        "events-school" => "Events (school calendar)".to_string(),
        "notices-school" => "Notice board (school)".to_string(),
        "notices-university" => "Notice board (university)".to_string(),
        "notices-office" => "Notice board (public office)".to_string(),
        "events-city" => "Events (public meetings)".to_string(),
        "notices-ngo" => "Notice board (charity reports)".to_string(),
        "events-ngo" => "Events (charity calendar)".to_string(),
        "events-tours" => "Events (tour departures)".to_string(),
        "interior-studio" => "Interior studio (portfolio, booking, brief form, popup)".to_string(),
        "photo-studio" => "Photographer (portfolio and booking)".to_string(),
        "courses-languages" => "Courses (language school)".to_string(),
        "podcast-crime" => "Podcast (true crime show)".to_string(),
        "podcast-network" => "Podcast (network of three shows)".to_string(),
        "agency-studio" => "Digital agency (portfolio: case studies, services, team)".to_string(),
        "designer-developer" => "Web and brand designer (portfolio: projects, services, experience)".to_string(),
        "designer-photographer" => "Designer and photographer (portfolio: projects, services, experience)".to_string(),
        "product-designer" => "Product designer (portfolio: projects, services, experience)".to_string(),
        "factory" => "Factory (portfolio: projects, services, clients, team)".to_string(),
        "growth-agency" => "SEO and growth agency (portfolio: case studies, services, team)".to_string(),
        "growth-consultant" => "SEO and growth consultant (portfolio: case studies, services, experience)".to_string(),
        "reviews" => "Reviews".to_string(),
        "reviews-dental" => "Reviews (dental practice)".to_string(),
        "reviews-law" => "Reviews (law firm)".to_string(),
        "reviews-trades" => "Reviews (trade business)".to_string(),
        "reviews-studio" => "Reviews (design studio)".to_string(),
        key => TOOL_CARDS.iter().find(|c| c.key == key).map(|c| c.tool.to_string()).unwrap_or_default(),
    }
}

/// A loaded card is a remove form for its batch, with the same confirm as
/// the batch row below.
fn remove_form_open(batch: &str) -> String {
    format!(
        r#"<form method="post" action="{BASE}remove/" class="dm-tile is-loaded" data-confirm="Remove this batch|Deletes all the demo content in this batch, including anything edited since. Only what your own content still uses stays."><input type="hidden" name="batch" value="{}">"#,
        esc(batch)
    )
}

const REMOVE_BUTTON: &str = r#"<button class="btn tonal small danger" type="submit">Remove</button>"#;

fn theme_card(d: &ThemeDemo, active_theme: &str, loaded: Option<&str>) -> String {
    let theme_name = title_case(&d.theme);
    let title = if d.title.is_empty() { format!("{theme_name} demo") } else { d.title.clone() };
    let tools: Vec<String> = d.tools.iter().map(|t| sample_label(t)).filter(|t| !t.is_empty()).collect();
    let mut makes = Vec::new();
    if !d.contents().is_empty() {
        makes.push(d.contents());
    }
    if !tools.is_empty() {
        makes.push(format!("{} sample", rules::join_and(&tools)));
    }
    let description = if d.description.is_empty() {
        String::new()
    } else {
        format!(r#"<p class="dm-detail dm-clamp" title="{0}">{0}</p>"#, esc(first_sentence(&d.description)))
    };
    let active = d.theme == active_theme;
    let chips = format!(
        "{}{}",
        if active { r#"<span class="chip tonal">Active theme</span>"# } else { "" },
        if loaded.is_some() { r#"<span class="chip tonal">Installed</span>"# } else { "" },
    );
    let photos = if d.contents().is_empty() {
        ""
    } else {
        r#"<label class="dm-check"><input type="checkbox" name="images" value="1" checked> Photos</label>"#
    };
    let active_cls = if active { " is-active" } else { "" };
    let (open, foot) = match loaded {
        Some(id) => {
            (remove_form_open(id).replacen("dm-tile", &format!("dm-tile{active_cls}"), 1), REMOVE_BUTTON.to_string())
        }
        None => (
            format!(
                r#"<form method="post" action="{BASE}theme/" class="dm-tile{active_cls}"><input type="hidden" name="theme" value="{}">"#,
                esc(&d.theme)
            ),
            format!(r#"{photos}<button class="btn tonal small" type="submit">Install</button>"#),
        ),
    };
    // One sentence on the card; what it makes is the title's tooltip.
    format!(
        r#"{open}
<div class="dm-tile-top"><span class="ic tint-pink">{ic}</span>{chips}</div>
<h3 class="dm-title" title="{makes}">{title}</h3><p class="dm-theme-name">{theme_name} theme</p>
{description}
<div class="dm-tile-foot">{foot}</div></form>"#,
        ic = svg("themes"),
        title = esc(&title),
        theme_name = esc(&theme_name),
        makes = esc(&rules::join_and(&makes)),
    )
}

/// The first sentence of a description, so a card never runs long.
fn first_sentence(text: &str) -> &str {
    let text = text.trim();
    match text.find(". ") {
        Some(i) => &text[..=i],
        None => text,
    }
}

/// "24 Nov 2026" from a stored timestamp.
fn friendly_date(stored: &str) -> String {
    chrono::NaiveDateTime::parse_from_str(stored, "%Y-%m-%d %H:%M:%S")
        .map(|d| d.format("%-d %b %Y, %H:%M").to_string())
        .unwrap_or_else(|_| stored.to_string())
}

// ---------------------------------------------------------------------------
// Generating
// ---------------------------------------------------------------------------

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct FullForm {
    images: String,
}

pub(crate) async fn generate_full(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<FullForm>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let plan = Plan::full(!form.images.is_empty());
    finish(&state, &actor, &plan, "full", None).await
}

pub(crate) async fn generate_custom(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    match Plan::custom(&fields) {
        Ok(plan) => finish(&state, &actor, &plan, "custom", None).await,
        Err(message) => flash_to("error", &message),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct ToolForm {
    tool: String,
    count: String,
    images: String,
    /// Portfolio: `personal` or `studio`.
    variant: String,
}

pub(crate) async fn generate_tool(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<ToolForm>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    // The card's own sample, or the version picked on it.
    let chosen = form.variant.trim();
    let key: String = match TOOL_CARDS.iter().find(|c| c.key == form.tool) {
        Some(c) if chosen.is_empty() || chosen == c.key => c.key.to_string(),
        Some(c) if matches!(c.key, "store" | "docs") && chosen.starts_with(&format!("{}-", c.key)) => {
            chosen.to_string()
        }
        Some(c) if c.variants.iter().any(|(k, _)| *k == chosen) => chosen.to_string(),
        Some(c) if c.key == "portfolio" && chosen == "studio" => "portfolio-studio".to_string(),
        Some(c) if c.key == "portfolio" && chosen == "personal" => "portfolio".to_string(),
        None if theme_files::TOOL_KEYS.contains(&form.tool.as_str()) => form.tool.clone(),
        _ => return flash_to("error", "Choose one of the apps."),
    };
    let images = !form.images.is_empty();
    if let Some(theme) = key.strip_prefix("store-") {
        let _guard = DUMMY_WRITES.lock().await;
        return match load_store_set(&state, &actor.user.id, theme, images).await {
            Ok(message) => flash_to("ok", &message),
            Err(message) => flash_to("error", &message),
        };
    }
    if let Some(theme) = key.strip_prefix("docs-") {
        let _guard = DUMMY_WRITES.lock().await;
        return match load_docs_set(&state, &actor.user.id, theme).await {
            Ok(message) => flash_to("ok", &message),
            Err(message) => flash_to("error", &message),
        };
    }
    if let Some(sample) = Sample::from_key(&key) {
        let plan = sample.plan(form.count.trim().parse().unwrap_or(0), images);
        return finish(&state, &actor, &plan, &format!("tool:{}", sample.key()), None).await;
    }
    let _guard = DUMMY_WRITES.lock().await;
    match load_sample(&state.db, &state.settings, &state.config.files_dir(), &actor.user.id, &key).await {
        Ok(message) => flash_to("ok", &message),
        Err(message) => flash_to("error", &message),
    }
}

/// A theme's products and collections as the Store's sample, one batch
/// (`tool:store-<theme>`): the same products the theme's own demo installs.
async fn load_store_set(state: &AppState, user_id: &str, theme: &str, images: bool) -> Result<String, String> {
    let Some(demo) = theme_files::find(&state.config.themes_dir(), theme) else {
        return Err("That theme ships no products.".into());
    };
    let (db, settings) = (&state.db, &state.settings);
    let failed = |e: vuuut_core::VuuutError| {
        tracing::error!("demo content: {theme} products failed: {e}");
        "The products could not be loaded.".to_string()
    };
    let settings_before = repo::settings_before(db).await.map_err(failed)?;
    let batch = repo::create_batch(db, &format!("tool:store-{theme}"), "", user_id).await.map_err(failed)?;
    let made = theme_files::install_store(db, settings, &batch, &demo, images).await;
    let _ = repo::record_settings(db, &batch, &settings_before).await;
    match made {
        Ok(Some(n)) if n > 0 => Ok(format!("Loaded {n} {} products.", title_case(theme))),
        Ok(_) => {
            let _ = repo::remove(db, settings, Some(&batch)).await;
            Err(format!("This site already has the {} products, so nothing was added.", title_case(theme)))
        }
        Err(e) => Err(failed(e)),
    }
}

/// A theme's documentation as the Docs & Updates sample, one batch
/// (`tool:docs-<theme>`): the same pages the theme's own demo installs.
async fn load_docs_set(state: &AppState, user_id: &str, theme: &str) -> Result<String, String> {
    let Some(demo) = theme_files::find(&state.config.themes_dir(), theme).filter(|d| !d.docs.is_empty()) else {
        return Err("That theme ships no documentation.".into());
    };
    let (db, settings) = (&state.db, &state.settings);
    let failed = |e: vuuut_core::VuuutError| {
        tracing::error!("demo content: {theme} documentation failed: {e}");
        "The pages could not be loaded.".to_string()
    };
    let settings_before = repo::settings_before(db).await.map_err(failed)?;
    let batch = repo::create_batch(db, &format!("tool:docs-{theme}"), "", user_id).await.map_err(failed)?;
    let made = theme_files::install_docs(db, settings, &batch, &demo).await;
    let _ = repo::record_settings(db, &batch, &settings_before).await;
    match made {
        Ok(n) if n > 0 => Ok(format!("Loaded {} from {}.", theme_files::docs_pages(n), title_case(theme))),
        Ok(_) => {
            let _ = repo::remove(db, settings, Some(&batch)).await;
            Err("This site already has pages at those addresses, so nothing was added.".into())
        }
        Err(e) => Err(failed(e)),
    }
}

/// A sample from that tool's own loader (Podcast, Portfolio, Events, Jobs,
/// Properties, Forums, Community). `Err` is the message to show.
///
/// The records the loader makes are found by comparing every tool table's
/// ids before and after, and kept as one batch (`tool:<key>`), so "Remove"
/// on this screen takes the sample away again and a theme's demo can be
/// installed afresh.
async fn load_sample(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    files_dir: &std::path::Path,
    user_id: &str,
    key: &str,
) -> Result<String, String> {
    let before = repo::tool_rows_before(db).await.ok();
    let settings_before = repo::settings_before(db).await.ok();
    // A version can bring a second tool's content with it (a school's
    // notice board): all of it goes in one batch, removed together.
    let keys = sample_keys(key);
    let mut outcome = run_sample(db, settings, files_dir, keys[0]).await;
    if outcome.is_ok() {
        for extra in &keys[1..] {
            if let (Ok(main), Ok(more)) = (&mut outcome, run_sample(db, settings, files_dir, extra).await) {
                // "Loaded A with 9 x, and B with 4 y."
                *main = format!("{}, and {}", main.trim_end_matches('.'), more.trim_start_matches("Loaded "));
            }
        }
    }
    if let (Ok(_), Some(before), Some(settings_before)) = (&outcome, before, settings_before) {
        let recorded = match repo::create_batch(db, &format!("tool:{key}"), "", user_id).await {
            Ok(batch) => match repo::record_tool_rows(db, &batch, &before).await {
                Ok(n) => repo::record_settings(db, &batch, &settings_before).await.map(|m| n + m),
                Err(e) => Err(e),
            },
            Err(e) => Err(e),
        };
        if let Err(e) = recorded {
            tracing::warn!("demo content: the {key} sample was loaded but not recorded: {e}");
        }
    }
    outcome
}

async fn run_sample(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    files_dir: &std::path::Path,
    key: &str,
) -> Result<String, String> {
    let (result, label, item, existing) = match key {
        "podcast" => {
            (crate::podcast::seed_sample_podcast(db, settings).await, "Open Workshop", "episodes", "a podcast show")
        }
        "courses-languages" => (
            crate::lms::seed_language_academy(db, settings).await,
            "the language school",
            "courses",
            "the language courses",
        ),
        "podcast-network" => (
            crate::podcast::seed_podcast_network(db, settings).await,
            "the Good Company network",
            "episodes",
            "the network's shows",
        ),
        "podcast-crime" => (
            crate::podcast::seed_true_crime_podcast(db, settings).await,
            "The Quiet Mile",
            "episodes",
            "a podcast show",
        ),
        "booking-dental" => (
            crate::booking::seed_dental_practice(db, settings).await,
            "the Alder Street dental practice",
            "services",
            "the dental services",
        ),
        "booking-legal" => (
            crate::booking::seed_law_firm(db, settings).await,
            "the Halloran & Vey law firm",
            "consultations",
            "the law firm's consultations",
        ),
        "booking-hvac" => (
            crate::booking::seed_hvac_company(db, settings).await,
            "the Merritt heating and cooling company",
            "visits",
            "the company's visits",
        ),
        "booking-plumber" => (
            crate::booking::seed_plumber(db, settings).await,
            "the Marlow plumbing company",
            "visits",
            "the plumber's visits",
        ),
        "booking-restaurant" => (
            crate::booking::seed_restaurant(db, settings).await,
            "the Fennel & Fig restaurant",
            "meals to book",
            "the restaurant's tables",
        ),
        "interior-studio" => (
            crate::portfolio::seed_interior_studio(db, settings).await,
            "the Atelier Vale interior studio",
            "projects and consultations",
            "the studio's projects and consultations",
        ),
        "photo-studio" => (
            crate::portfolio::seed_photo_studio(db, settings).await,
            "Maren Holt's photography",
            "stories and sessions",
            "the photographer's stories and sessions",
        ),
        "agency-studio" => (
            crate::portfolio::seed_agency_studio(db, settings).await,
            "the Brightside digital agency",
            "case studies",
            "portfolio projects",
        ),
        "designer-developer" => (
            crate::portfolio::seed_designer_developer(db, settings).await,
            "Mika Lorenz's portfolio",
            "projects",
            "portfolio projects",
        ),
        "designer-photographer" => (
            crate::portfolio::seed_designer_photographer(db, settings).await,
            "Noah Reyes's portfolio",
            "projects",
            "portfolio projects",
        ),
        "product-designer" => (
            crate::portfolio::seed_product_designer(db, settings).await,
            "Malcolm Avery's portfolio",
            "projects",
            "portfolio projects",
        ),
        "factory" => (
            crate::portfolio::seed_factory(db, settings).await,
            "the Calder Works factory",
            "projects",
            "portfolio projects",
        ),
        "growth-agency" => (
            crate::portfolio::seed_growth_agency(db, settings).await,
            "the Wexmoor agency",
            "case studies",
            "portfolio projects",
        ),
        "growth-consultant" => (
            crate::portfolio::seed_growth_consultant(db, settings).await,
            "Elena Marsh's consulting portfolio",
            "case studies",
            "portfolio projects",
        ),
        "events" => (crate::events::seed_sample_events(db, settings).await, "the sample programme", "events", "events"),
        "docs" => {
            (crate::docs::seed_sample_docs(db, settings).await, "the Orchard documentation", "pages", "documentation")
        }
        "jobs" => (
            crate::jobs::seed_sample_jobs(db, settings).await.map(|l| l.jobs),
            "the sample job board",
            "jobs",
            "the sample jobs",
        ),
        "ims" => {
            // The school comes with its notice board: admissions, routines,
            // fees and holidays, each with files to download.
            let school = crate::ims::seed_sample_institute(db, settings, vuuut_core::ims::Kind::School).await;
            if let Some(students) = school.as_ref().ok().map(|l| l.students).filter(|n| *n > 0) {
                return match crate::notices::seed_sample_notices(
                    db,
                    files_dir,
                    crate::notices::NoticeSample::Greenfield,
                )
                .await
                {
                    Ok(0) => Ok(format!("Loaded Greenfield Model School with {students} students.")),
                    Ok(notices) => {
                        Ok(format!("Loaded Greenfield Model School with {students} students and {notices} notices."))
                    }
                    Err(error) => {
                        tracing::error!("demo content: Greenfield notices failed: {error}");
                        Ok(format!(
                            "Loaded Greenfield Model School with {students} students; its notices could not be added."
                        ))
                    }
                };
            }
            (school.map(|l| l.students), "Greenfield Model School", "students", "an institute")
        }
        "events-university" => (
            crate::events::seed_university_events(db, settings).await,
            "the university's events programme",
            "events",
            "events",
        ),
        "jobs-university" => (
            crate::jobs::seed_university_jobs(db, settings).await.map(|l| l.jobs),
            "the university careers board",
            "jobs",
            "the university jobs",
        ),
        "ims-university" => (
            crate::ims::seed_sample_institute(db, settings, vuuut_core::ims::Kind::University)
                .await
                .map(|l| l.students),
            "Northbridge University",
            "students",
            "an institute",
        ),
        "ims-school" => (
            crate::ims::seed_english_school(db, settings).await.map(|l| l.students),
            "Brightwater International School",
            "students",
            "an institute",
        ),
        "events-school" => {
            (crate::events::seed_school_events(db, settings).await, "the school's events calendar", "events", "events")
        }
        "notices-school" => (
            crate::notices::seed_sample_notices(db, files_dir, crate::notices::NoticeSample::School).await,
            "the school's notice board",
            "notices",
            "notices",
        ),
        "notices-university" => (
            crate::notices::seed_sample_notices(db, files_dir, crate::notices::NoticeSample::University).await,
            "the university's notice board",
            "notices",
            "notices",
        ),
        "notices-office" => (
            crate::notices::seed_sample_notices(db, files_dir, crate::notices::NoticeSample::Office).await,
            "the public office's notice board",
            "notices",
            "notices",
        ),
        "events-city" => {
            (crate::events::seed_city_events(db, settings).await, "the district's public meetings", "events", "events")
        }
        "notices-ngo" => (
            crate::notices::seed_sample_notices(db, files_dir, crate::notices::NoticeSample::Ngo).await,
            "the charity's reports and notices",
            "notices",
            "notices",
        ),
        "events-ngo" => {
            (crate::events::seed_ngo_events(db, settings).await, "the charity's events calendar", "events", "events")
        }
        "events-tours" => {
            (crate::events::seed_tour_departures(db, settings).await, "the tour departures", "tours", "events")
        }
        "properties" => (
            crate::properties::seed_sample_properties(db, settings).await.map(|l| l.properties),
            "Harbor & Pine Realty",
            "listings",
            "the sample properties",
        ),
        "forums" => {
            (crate::forums::seed_sample_forums(db, settings).await, "the Fieldnotes forums", "topics", "forums")
        }
        "community" => (
            crate::community::seed_sample_community(db, settings).await,
            "the makers community",
            "member profiles",
            "community members",
        ),
        "reviews" | "reviews-dental" | "reviews-law" | "reviews-trades" | "reviews-studio" => (
            vuuut_db::repos::reviews::seed_sample(db, key.strip_prefix("reviews-").unwrap_or("")).await,
            "the sample reviews",
            "reviews",
            "reviews of the business",
        ),
        "portfolio" | "portfolio-studio" => {
            let studio = key == "portfolio-studio";
            (
                crate::portfolio::seed_sample_portfolio(db, settings, studio).await,
                if studio { "the Harbour Lane studio portfolio" } else { "the Lena Hart portfolio" },
                "projects",
                "portfolio projects",
            )
        }
        _ => return Err("Choose one of the tools.".into()),
    };
    match result {
        Ok(0) => Err(format!("This site already has {existing}, so nothing was added.")),
        Ok(count) => Ok(format!("Loaded {label} with {count} {item}.")),
        Err(error) => {
            tracing::error!("demo content: {label} sample failed: {error}");
            Err("The sample could not be loaded.".into())
        }
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct ThemeForm {
    theme: String,
    images: String,
}

pub(crate) async fn install_theme(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<ThemeForm>,
) -> Response {
    let actor = match guard(&state, &headers, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(demo) = theme_files::find(&state.config.themes_dir(), &form.theme) else {
        return flash_to("error", "That theme has no demo content to install.");
    };
    let _guard = DUMMY_WRITES.lock().await;
    match install(&state.db, &state.settings, &state.config.files_dir(), &actor.user.id, &demo, !form.images.is_empty())
        .await
    {
        Ok(done) if !done.problems.is_empty() => {
            let made = if done.made.is_empty() {
                String::new()
            } else {
                format!("Installed {}. ", rules::join_and(&done.made))
            };
            flash_to("error", &format!("{made}{}", done.problems.join(" ")))
        }
        // Everything it brings is already here, from the app samples or an
        // earlier install: nothing wrong, nothing to add.
        Ok(done) if done.made.is_empty() => {
            flash_to("ok", "Nothing new was made: everything in this demo already exists on the site.")
        }
        Ok(done) => flash_to("ok", &format!("Installed {}.", rules::join_and(&done.made))),
        Err(e) => {
            tracing::error!("demo content: theme demo {} stopped: {e}", demo.theme);
            flash_to("error", "Installing stopped part-way. What was made is listed below and can be removed.")
        }
    }
}

/// What installing a theme's demo did.
pub struct ThemeInstall {
    /// "12 posts", "the makers community with 10 member profiles", …
    pub made: Vec<String>,
    /// Sentences about the parts that were not installed: a tool this build
    /// does not know, a sample already on the site, or one that failed.
    pub problems: Vec<String>,
}

/// A theme's demo: its tool samples and files as one recorded batch, then
/// the samples that come from a tool's own loader (Podcast, Community, …).
/// Those are the theme's real content, so one that is not loaded is
/// reported, never skipped in silence.
async fn install(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    files_dir: &std::path::Path,
    user_id: &str,
    demo: &ThemeDemo,
    images: bool,
) -> vuuut_core::Result<ThemeInstall> {
    // A sample already loaded from its app's card is reused, not made twice.
    let loaded: Vec<String> = repo::batches(db).await.into_iter().map(|b| b.label).collect();
    let plan = demo
        .tools
        .iter()
        .filter_map(|t| Sample::from_key(t))
        .filter(|s| !loaded.contains(&format!("tool:{}", s.key())))
        .fold(Plan::menus_only(images), Plan::with_sample);
    let mut made = generate(db, settings, user_id, &plan, &format!("theme:{}", demo.theme), Some(demo)).await?;
    let mut problems = Vec::new();
    if !demo.unknown_tools.is_empty() {
        problems.push(format!(
            "This version of Vuuut has no {} sample, which this theme's demo asks for; update Vuuut and install the demo again.",
            rules::join_and(&demo.unknown_tools)
        ));
    }
    for key in demo.tools.iter().filter(|t| Sample::from_key(t).is_none()) {
        match load_sample(db, settings, files_dir, user_id, key).await {
            Ok(message) => made.push(message.trim_start_matches("Loaded ").trim_end_matches('.').to_string()),
            // Already loaded from the app's card (or with another part of
            // this demo): the theme uses what is there.
            Err(message) if message.starts_with("This site already has") => {}
            Err(message) => problems.push(message),
        }
    }
    Ok(ThemeInstall { made, problems })
}

/// Also the `vuuut seed-theme-demo --theme NAME` command: an installed
/// theme's demo, recorded like one installed on the screen, by the owner.
pub async fn seed_theme_demo(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    themes_dir: &std::path::Path,
    theme: &str,
) -> vuuut_core::Result<ThemeInstall> {
    let demo = theme_files::find(themes_dir, theme).ok_or_else(|| {
        let names: Vec<String> = theme_files::discover(themes_dir).into_iter().map(|d| d.theme).collect();
        vuuut_core::VuuutError::Internal(format!(
            "theme {theme:?} has no demo/ folder; themes with one: {}",
            names.join(", ")
        ))
    })?;
    let owner: String = sqlx::query_scalar("SELECT u.id FROM users u JOIN roles_users ru ON ru.user_id = u.id JOIN roles r ON r.id = ru.role_id WHERE r.name = 'Owner' LIMIT 1")
        .fetch_optional(db)
        .await
        .ok()
        .flatten()
        .ok_or_else(|| vuuut_core::VuuutError::Internal("the site has no owner yet".into()))?;
    let _guard = DUMMY_WRITES.lock().await;
    // content/themes → content/files
    let files_dir = themes_dir.parent().map(|c| c.join("files")).unwrap_or_else(|| themes_dir.join("../files"));
    install(db, settings, &files_dir, &owner, &demo, true).await
}

pub(crate) fn title_case(s: &str) -> String {
    s.split(['-', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

async fn finish(state: &AppState, actor: &Actor, plan: &Plan, label: &str, theme: Option<&ThemeDemo>) -> Response {
    let _guard = DUMMY_WRITES.lock().await;
    match generate(&state.db, &state.settings, &actor.user.id, plan, label, theme).await {
        Ok(made) if made.is_empty() => {
            flash_to("error", "Nothing new was made: everything asked for already exists on the site.")
        }
        Ok(made) => flash_to("ok", &format!("Generated {}.", rules::join_and(&made))),
        Err(e) => {
            tracing::error!("demo content: generation stopped: {e}");
            flash_to("error", "Generation stopped part-way. What was made is listed below and can be removed.")
        }
    }
}

/// Make everything in `plan` (and `theme`'s files), recording each item as
/// it goes, so a failure part-way still leaves a removable batch. `label`
/// names the batch: `full`, `custom`, `tool:<key>` or `theme:<name>`.
/// Returns what was made, in words.
pub(crate) async fn generate(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    user_id: &str,
    plan: &Plan,
    label: &str,
    theme: Option<&ThemeDemo>,
) -> vuuut_core::Result<Vec<String>> {
    let batch = repo::create_batch(db, label, &plan.summary(), user_id).await?;
    // Settings the demo changes (the directory switched on, a theme's mega
    // menu and extra menus, its custom settings) are put back on removal.
    let settings_before = repo::settings_before(db).await?;
    let seed = u64::from_str_radix(&batch[batch.len().saturating_sub(16)..], 16).unwrap_or(1);
    let mut g = Generator::new(seed);
    let mut made: Vec<(Kind, i64)> = Vec::new();
    let mut note = |kind: Kind, n: i64| {
        if n > 0 {
            made.push((kind, n));
        }
    };

    // Tags. One that already exists is used, not duplicated, and the next
    // name in the shuffled catalogue is tried, so asking for one tag on a
    // site that already has "News" still makes one.
    let mut tag_ids: Vec<(String, String, String)> = Vec::new(); // id, name, slug
    let wanted = i64::from(plan.count(Kind::Tags));
    let mut n = 0;
    for tag in g.tags(vuuut_core::demos::TAGS.len() as u32) {
        if n == wanted {
            break;
        }
        let slug = vuuut_core::slug::safe_string(tag.name);
        if let Some(existing) = repos::tags::find_by_slug(db, &slug).await? {
            if existing.visibility == "public" {
                tag_ids.push((existing.id, existing.name.unwrap_or_else(|| tag.name.to_string()), slug));
            }
            continue;
        }
        let new = repos::tags::NewTag {
            name: tag.name.to_string(),
            slug: Some(slug.clone()),
            description: Some(tag.description.to_string()),
            visibility: "public".into(),
            accent_color: Some(tag.accent.to_string()),
            ..Default::default()
        };
        let created = repos::tags::insert(db, &new).await?;
        repo::record(db, &batch, Kind::Tags, &created.id).await?;
        tag_ids.push((created.id, tag.name.to_string(), slug));
        n += 1;
    }
    note(Kind::Tags, n);

    // Authors.
    let mut author_ids: Vec<String> = Vec::new();
    let mut n = 0;
    for person in g.people(plan.count(Kind::Users)) {
        let user = match repos::users::insert_staff(db, person.name, &person.email, NO_PASSWORD, person.role).await {
            Ok(u) => u,
            Err(e) => {
                tracing::warn!("demo content: author {} skipped: {e}", person.email);
                continue;
            }
        };
        repo::set_user_profile(db, &user.id, person.bio, person.location).await?;
        repo::record(db, &batch, Kind::Users, &user.id).await?;
        author_ids.push(user.id);
        n += 1;
    }
    note(Kind::Users, n);

    // Posts, by this batch's authors (or whoever is generating) and tagged
    // with this batch's tags (or the site's own).
    let posts = plan.count(Kind::Posts);
    if posts > 0 {
        let tag_pool: Vec<String> = if tag_ids.is_empty() {
            repo::public_tag_ids(db, 12).await
        } else {
            tag_ids.iter().map(|t| t.0.clone()).collect()
        };
        let authors: Vec<String> = if author_ids.is_empty() { vec![user_id.to_string()] } else { author_ids.clone() };
        let mut n = 0;
        for post in g.posts(posts) {
            let author = authors[g.pick(authors.len())].clone();
            let tags: Vec<String> = g.pick_some(tag_pool.len()).into_iter().map(|i| tag_pool[i].clone()).collect();
            let published = chrono::Utc::now()
                - chrono::Duration::days(post.days_ago)
                - chrono::Duration::minutes(g.pick(600) as i64);
            let new = content(
                &post.title,
                None,
                post.excerpt,
                &post.lexical,
                "post",
                plan.publish,
                Some(published),
                post.featured,
                if plan.images { post.image } else { None },
                &author,
                tags,
            );
            let created = repos::posts::insert(db, &new, &author).await?;
            repo::record(db, &batch, Kind::Posts, &created.id).await?;
            n += 1;
        }
        note(Kind::Posts, n);
    }

    // Existing pages keep their content. Only published, public pages can
    // become navigation targets.
    let mut menu: Vec<(Menu, String, String, serde_json::Value)> = Vec::new(); // menu, label, url
    let mut n = 0;
    for page in g.pages(plan.count(Kind::Pages)) {
        let saved = match repos::posts::find_by_slug(db, page.slug, "page", false).await? {
            Some(existing) => existing,
            None => {
                let new = content(
                    page.title,
                    Some(page.slug),
                    page.excerpt,
                    &page.lexical,
                    "page",
                    plan.publish,
                    None,
                    false,
                    None,
                    user_id,
                    Vec::new(),
                );
                let created = repos::posts::insert(db, &new, user_id).await?;
                repo::record(db, &batch, Kind::Pages, &created.id).await?;
                n += 1;
                created
            }
        };
        if saved.status == "published" && saved.visibility == "public" {
            if let Some(slug) = saved.slug {
                menu.push((page.menu, page.title.to_string(), format!("/{slug}/"), serde_json::Value::Null));
            }
        }
    }
    note(Kind::Pages, n);

    // Members, never emailed.
    let mut n = 0;
    for member in g.members(plan.count(Kind::Members)) {
        let joined = vuuut_core::dates::to_db_string(
            &(chrono::Utc::now()
                - chrono::Duration::days(member.days_ago)
                - chrono::Duration::minutes(g.pick(1400) as i64)),
        );
        if let Some(id) = repo::insert_member(db, &member.name, &member.email, &joined).await? {
            repo::record(db, &batch, Kind::Members, &id).await?;
            n += 1;
        }
    }
    note(Kind::Members, n);

    // Store products.
    let mut n = 0;
    let vendor = settings.get_str("title").unwrap_or_default();
    for product in g.products(plan.count(Kind::Products)) {
        let input = repos::ecom::ProductInput {
            handle: vuuut_core::ecom::handleize(product.title),
            title: product.title.to_string(),
            status: if plan.publish { "active".into() } else { "draft".into() },
            description_html: vuuut_render::lexical::to_html(&product.lexical),
            description_lexical: product.lexical.clone(),
            excerpt: product.excerpt.to_string(),
            vendor: vendor.clone(),
            product_type: product.product_type.to_string(),
            tags: product.tags.clone(),
            images: if plan.images { vec![product.photo.clone()] } else { Vec::new() },
            requires_shipping: !product.digital,
            taxable: true,
            featured: product.featured,
            ..Default::default()
        };
        let variant = repos::ecom::VariantInput {
            price_cents: product.price_cents,
            compare_at_cents: product.compare_at_cents,
            track_inventory: !product.digital,
            inventory: if product.digital { 0 } else { 25 },
            ..Default::default()
        };
        let id = repos::ecom::save_product(db, None, &input, &[variant], &[]).await?;
        repo::record(db, &batch, Kind::Products, &id).await?;
        n += 1;
    }
    note(Kind::Products, n);

    // App samples add no menu links: a theme demo brings its own menu.
    let (cats_made, listings_made, _) = directory(db, settings, &batch, &mut g, plan).await?;
    note(Kind::ListingCategories, cats_made);
    note(Kind::Listings, listings_made);

    // Courses, with their categories, demo students and store products.
    let courses = plan.count(Kind::Courses);
    if courses > 0 {
        let loaded = crate::lms::load_courses(db, settings, user_id, courses as usize).await?;
        for (kind, ids) in [
            (Kind::CourseCategories, &loaded.categories),
            (Kind::Members, &loaded.members),
            (Kind::Products, &loaded.products),
            (Kind::Courses, &loaded.courses),
        ] {
            for id in ids {
                repo::record(db, &batch, kind, id).await?;
            }
            note(kind, ids.len() as i64);
        }
    }

    // A booking business: services, categories, team and sample bookings.
    let services = plan.count(Kind::Services);
    if services > 0 {
        let loaded = crate::booking::load_business(db, settings, services as usize).await?;
        for (kind, ids) in [
            (Kind::ServiceCategories, &loaded.categories),
            (Kind::BookingStaff, &loaded.staff),
            (Kind::Services, &loaded.services),
        ] {
            for id in ids {
                repo::record(db, &batch, kind, id).await?;
            }
            note(kind, ids.len() as i64);
        }
    }

    // A theme's own demo files: its content, menus and settings.
    let mut docs = 0;
    let mut set_aside = false;
    if let Some(demo) = theme {
        set_aside = repo::set_starter_post_aside(db, &batch).await?;
        let kinds;
        (kinds, docs) = theme_files::install(db, settings, &batch, user_id, demo, plan.images, &mut menu).await?;
        for (kind, n) in kinds {
            note(kind, n);
        }
    }

    // Append links while preserving any links already in either menu.
    if plan.count(Kind::Navigation) > 0 {
        let menus_only = Kind::ALL.into_iter().all(|k| k == Kind::Navigation || plan.count(k) == 0);
        if theme.is_none() && menus_only {
            for page in rules::PAGES {
                if repos::posts::find_by_slug(db, page.slug, "page", true)
                    .await?
                    .is_some_and(|post| post.visibility == "public")
                {
                    menu.push((page.menu, page.title.to_string(), format!("/{}/", page.slug), serde_json::Value::Null));
                }
            }
            for (name, slug) in repo::public_tag_links(db, 4).await? {
                menu.push((Menu::Primary, name, format!("/tag/{slug}/"), serde_json::Value::Null));
            }
        } else if menu.is_empty() {
            menu.extend(tag_ids.iter().take(4).map(|(_, name, slug)| {
                (Menu::Primary, name.clone(), format!("/tag/{slug}/"), serde_json::Value::Null)
            }));
        }
        let mut n = 0;
        for (key, which) in [("navigation", Menu::Primary), ("secondary_navigation", Menu::Secondary)] {
            let mut links: Vec<serde_json::Value> = match settings.get(key) {
                Some(serde_json::Value::Array(links)) => links,
                _ => Vec::new(),
            };
            let mut added = Vec::new();
            for (_, label, url, children) in menu.iter().filter(|(m, _, _, _)| *m == which) {
                if links.iter().any(|l| l.get("url").and_then(|u| u.as_str()) == Some(url.as_str())) {
                    continue;
                }
                // a theme demo's sub-menu comes with its item
                let mut link = serde_json::json!({ "label": label, "url": url });
                if !children.is_null() {
                    link["children"] = children.clone();
                }
                links.push(link);
                added.push((label.clone(), url.clone()));
            }
            if added.is_empty() {
                continue;
            }
            settings.set(db, key, &serde_json::Value::Array(links)).await?;
            for (label, url) in added {
                repo::record_with(db, &batch, Kind::Navigation, &format!("{key}|{url}"), &label).await?;
                n += 1;
            }
        }
        note(Kind::Navigation, n);
    }

    let changed = repo::record_settings(db, &batch, &settings_before).await?;
    if made.is_empty() && docs == 0 && changed == 0 && !set_aside {
        // Nothing to track: leave no empty batch behind.
        let _ = repo::remove(db, settings, Some(&batch)).await;
    }
    let pages = (docs > 0).then(|| theme_files::docs_pages(docs));
    Ok(pages.into_iter().chain(made.into_iter().map(|(k, n)| rules::counted(n, k))).collect())
}

/// A post or page, ready for `repos::posts::insert`, with its HTML rendered
/// from the Lexical document the way the editor's save would.
#[allow(clippy::too_many_arguments)]
fn content(
    title: &str,
    slug: Option<&str>,
    excerpt: &str,
    lexical: &str,
    post_type: &str,
    publish: bool,
    published_at: Option<chrono::DateTime<chrono::Utc>>,
    featured: bool,
    image: Option<&str>,
    author: &str,
    tag_ids: Vec<String>,
) -> repos::posts::NewPost {
    let plaintext = vuuut_render::lexical::to_plaintext(lexical);
    repos::posts::NewPost {
        title: title.to_string(),
        slug: slug.map(str::to_string),
        lexical: Some(lexical.to_string()),
        html: Some(vuuut_render::lexical::to_html(lexical)),
        reading_time: vuuut_render::markdown::reading_time(&plaintext),
        plaintext: Some(plaintext),
        custom_excerpt: Some(excerpt.to_string()),
        feature_image: image.map(str::to_string),
        featured,
        post_type: post_type.to_string(),
        status: if publish { "published".into() } else { "draft".into() },
        visibility: "public".into(),
        published_at: if publish { published_at.map(|d| vuuut_core::dates::to_db_string(&d)) } else { None },
        author_ids: vec![author.to_string()],
        tag_ids,
        ..Default::default()
    }
}

// ---------------------------------------------------------------------------
// Removing
// ---------------------------------------------------------------------------

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct RemoveForm {
    /// A batch id, or "all".
    batch: String,
}

pub(crate) async fn remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<RemoveForm>,
) -> Response {
    if let Err(r) = guard(&state, &headers, true).await {
        return r;
    }
    let _guard = DUMMY_WRITES.lock().await;
    let batch = match form.batch.as_str() {
        "all" => None,
        id if vuuut_core::ids::is_objectid(id) && repo::batch_exists(&state.db, id).await => Some(id.to_string()),
        _ => return flash_to("error", "That batch is not on this site any more."),
    };
    match repo::remove(&state.db, &state.settings, batch.as_deref()).await {
        Ok(r) => flash_to("ok", &removal_message(&r)),
        Err(e) => {
            tracing::error!("demo content: removal stopped: {e}");
            flash_to("error", "Removal stopped part-way. Whatever is still listed can be removed again.")
        }
    }
}

fn removal_message(r: &repo::Removal) -> String {
    let item = |n: i64| if n == 1 { "item" } else { "items" };
    let mut msg = if r.deleted > 0 {
        format!("Removed {} demo {}.", r.deleted, item(r.deleted))
    } else {
        "Nothing was removed.".to_string()
    };
    if r.kept > 0 {
        msg.push_str(&format!(
            " Kept {} that your own content still {}; {} now ordinary content.",
            r.kept,
            if r.kept == 1 { "uses" } else { "use" },
            if r.kept == 1 { "it is" } else { "they are" },
        ));
    }
    msg
}

/// The directory's share of a batch: categories (one that already exists is
/// used, not duplicated), then listings filed under them. Making published
/// listings switches the public directory on, since a guide nobody can open
/// is not a demo; the directory's address comes back for the menu.
async fn directory(
    db: &vuuut_db::Db,
    settings: &vuuut_db::SettingsCache,
    batch: &str,
    g: &mut Generator,
    plan: &Plan,
) -> vuuut_core::Result<(i64, i64, Option<String>)> {
    let mut dir_cats: HashMap<usize, String> = HashMap::new();
    let wants_listings = plan.count(Kind::Listings) > 0;
    let mut n = 0;
    for (i, seed) in rules::LISTING_CATEGORIES.iter().enumerate() {
        if let Some(existing) = repos::directory::category_by_slug(db, seed.slug).await {
            dir_cats.insert(i, existing.id);
            continue;
        }
        if (i as u32) >= plan.count(Kind::ListingCategories) {
            continue;
        }
        let image = if plan.images { seed.image_url() } else { String::new() };
        let id = repos::directory::save_category_with_image(
            db,
            None,
            seed.name,
            seed.slug,
            seed.description,
            seed.tint,
            i as i64,
            Some(&image),
        )
        .await?;
        repo::record(db, batch, Kind::ListingCategories, &id).await?;
        dir_cats.insert(i, id);
        n += 1;
    }
    let cats_made = n;
    let mut n = 0;
    for l in g.listings(plan.count(Kind::Listings)) {
        let photos = if plan.images { l.photos.clone() } else { Vec::new() };
        let input = vuuut_core::directory::ListingInput {
            title: l.title.to_string(),
            slug: vuuut_core::directory::slugify(l.title),
            kind: "directory".into(),
            category_id: dir_cats.get(&l.category).cloned(),
            summary: l.summary.to_string(),
            description: vuuut_render::markdown::html_to_plaintext(&vuuut_render::lexical::to_html(&l.lexical))
                .chars()
                .take(vuuut_core::directory::MAX_DESCRIPTION)
                .collect(),
            image: photos.first().cloned().unwrap_or_default(),
            website: l.website.clone(),
            email: l.email.clone(),
            phone: l.phone.clone(),
            address: l.street.to_string(),
            location: l.city.name.to_string(),
            price_type: "none".into(),
            keywords: l.keywords.clone(),
            featured: l.featured,
            description_html: vuuut_render::lexical::to_html(&l.lexical),
            description_lexical: l.lexical.clone(),
            details: vuuut_core::directory::Details {
                gallery: photos.iter().skip(1).cloned().collect(),
                region: l.city.region.to_string(),
                postal_code: l.city.postal.to_string(),
                country: l.city.country.to_string(),
                latitude: l.latitude.clone(),
                longitude: l.longitude.clone(),
                hours: vuuut_core::directory::Hours::from_json(l.hours),
                price_level: l.price_level,
                amenities: l.amenities.clone(),
                payments: l.payments.clone(),
                socials: l.socials.clone(),
                established: l.established.to_string(),
                ..Default::default()
            },
            ..Default::default()
        };
        let id =
            repos::directory::insert(db, &input, if plan.publish { "published" } else { "draft" }, None, None).await?;
        repo::record(db, batch, Kind::Listings, &id).await?;
        n += 1;
    }
    let listings_made = n;
    if wants_listings && plan.publish && n > 0 {
        if settings.get_str(vuuut_core::directory::SETTING_ENABLED).as_deref() != Some("true") {
            settings.set(db, vuuut_core::directory::SETTING_ENABLED, &serde_json::json!(true)).await?;
        }
        let paths = vuuut_core::directory::Paths::read(|k| settings.get_str(k));
        return Ok((cats_made, listings_made, Some(paths.public_path("/directory/"))));
    }
    Ok((cats_made, listings_made, None))
}

/// `vuuut seed-directory`: the directory demo — every category and listing
/// in the catalogue, with photos, published (no menu link) — as
/// one ordinary dummy batch, so Tools → Dummy content can remove it again.
pub async fn seed_directory_demo(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<String> {
    let fields: Vec<(String, String)> = [
        ("count_listing_categories", Kind::ListingCategories.max().to_string()),
        ("count_listings", Kind::Listings.max().to_string()),
        ("images", "on".to_string()),
        ("status", "published".to_string()),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    let plan = Plan::custom(&fields).map_err(vuuut_core::VuuutError::BadRequest)?;
    let owner: Option<String> = sqlx::query_scalar(
        "SELECT ru.user_id FROM roles_users ru JOIN roles r ON r.id = ru.role_id WHERE r.name = 'Owner' LIMIT 1",
    )
    .fetch_optional(db)
    .await
    .ok()
    .flatten();
    let batch = repo::create_batch(db, "tool:directory", &plan.summary(), owner.as_deref().unwrap_or("")).await?;
    let seed = u64::from_str_radix(&batch[batch.len().saturating_sub(16)..], 16).unwrap_or(1);
    let mut g = Generator::new(seed);
    let (cats, listings, _) = directory(db, settings, &batch, &mut g, &plan).await?;
    Ok(format!("{cats} directory categories and {listings} directory listings"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removal_message_says_what_was_kept_and_why() {
        let r = repo::Removal { deleted: 12, kept: 2, gone: 1 };
        assert_eq!(
            removal_message(&r),
            "Removed 12 demo items. Kept 2 that your own content still use; they are now ordinary content."
        );
        let r = repo::Removal { deleted: 1, kept: 0, gone: 0 };
        assert_eq!(removal_message(&r), "Removed 1 demo item.");
        let r = repo::Removal { deleted: 0, kept: 1, gone: 0 };
        assert_eq!(
            removal_message(&r),
            "Nothing was removed. Kept 1 that your own content still uses; it is now ordinary content."
        );
    }

    #[test]
    fn the_unmatchable_password_is_not_a_bcrypt_hash() {
        assert!(!bcrypt::verify("", NO_PASSWORD).unwrap_or(false));
        assert!(!bcrypt::verify(NO_PASSWORD, NO_PASSWORD).unwrap_or(false));
    }

    #[test]
    fn friendly_dates_fall_back_to_the_stored_text() {
        assert_eq!(friendly_date("2026-11-24 09:05:00"), "24 Nov 2026, 09:05");
        assert_eq!(friendly_date("soon"), "soon");
    }
}

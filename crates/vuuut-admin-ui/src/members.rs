//! The members list, one member's screen, imports, exports and bulk actions.

use super::*;

mod editor;
mod import_export;
pub(crate) use editor::*;
pub(crate) use import_export::*;

// ---------------------------------------------------------------------------
// members (Ghost's Members list: everyone subscribed to the site)
// ---------------------------------------------------------------------------

use vuuut_core::ids::uuid_v4;

/// The members list's status tabs. Ghost offers exactly these buckets, and
/// so does the posts list's filter bar — same component, same behaviour.
pub(crate) const MEMBER_FILTERS: &[(&str, &str, Option<&str>)] = &[
    ("all", "All", None),
    ("free", "Free", Some("free")),
    ("paid", "Paid", Some("paid")),
    ("comped", "Comped", Some("comped")),
];

/// Build the NQL a members view compiles to: a status bucket and/or a search
/// term over name, email and note.
///
/// The search term is an NQL *value*, so every character the tokenizer would
/// read as syntax is stripped rather than escaped — a member called
/// `O'Brien (VIP)` must be findable by typing exactly that, without their
/// name breaking out of the quoted value.
pub(crate) fn members_nql(filter: &str, search: &str, nql: &str) -> Option<String> {
    let clean: String = search
        .chars()
        .filter(|c| !"[](),+~<>'\"\\".contains(*c))
        .take(60)
        .collect();
    let clean = clean.trim();
    let mut parts: Vec<String> = Vec::new();
    if matches!(filter, "free" | "paid" | "comped") {
        parts.push(format!("status:{filter}"));
    }
    // The toolbar's filter menu writes raw NQL. It is parenthesised before it
    // joins the tab and the search term, so an `or` inside it cannot swallow
    // them — `status:free+a,b` and `status:free+(a,b)` are different queries.
    let nql = nql.trim();
    if !nql.is_empty() {
        parts.push(format!("({nql})"));
    }
    if !clean.is_empty() {
        // `:~` is the comparator form — `key:~'value'` compiles to a
        // LIKE; the bare `~` the tokenizer also accepts still needs its
        // colon first, or the parse stops at the key.
        parts.push(format!("(name:~'{clean}',email:~'{clean}',note:~'{clean}')"));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("+"))
    }
}

pub(crate) async fn members_page(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let (user, actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    let mut banner = flash_banner(&q);

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM members")
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);
    let status_rows: Vec<(String, i64)> = sqlx::query_as("SELECT status, COUNT(*) FROM members GROUP BY status")
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();
    let counts: HashMap<String, i64> = status_rows.into_iter().collect();

    let filter = q
        .get("filter")
        .map(|s| s.as_str())
        .filter(|s| MEMBER_FILTERS.iter().any(|(key, _, _)| key == s))
        .unwrap_or("all");
    let search = q.get("search").map(|s| s.trim()).unwrap_or("").to_string();
    // A filter that does not parse is the operator's typo, not a broken
    // page: keep the list and say so, rather than replacing the screen with
    // an error they cannot navigate out of.
    let nql_raw = q.get("nql").map(|s| s.trim()).unwrap_or("").to_string();
    let (nql, nql_error) = match vuuut_nql::parse(&nql_raw) {
        _ if nql_raw.is_empty() => (String::new(), None),
        Ok(_) => (nql_raw.clone(), None),
        Err(e) => (String::new(), Some(e.message())),
    };
    if let Some(message) = nql_error {
        banner = format!(
            r#"<div class="banner error rise" style="--i:1">{warn}That filter did not parse, so it was ignored — {message}</div>"#,
            warn = svg("flag"),
            message = esc(&message),
        );
    }
    let page = q.get("page").and_then(|v| v.parse::<i64>().ok()).unwrap_or(1).max(1);
    let (members, filtered_count) = match repos::members::browse(&state.db, members_nql(filter, &search, &nql).as_deref(), 100, page).await {
        Ok(result) => result,
        Err(e) => return (StatusCode::UNPROCESSABLE_ENTITY, e.message()).into_response(),
    };

    // Labels: the page's rows need their own, the remove-label popover needs
    // every label there is. One query for both — a join table at site scale
    // is smaller than the member list it hangs off.
    let label_rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT ml.member_id, l.name FROM members_labels ml JOIN labels l ON l.id = ml.label_id ORDER BY l.name",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    let mut labels_by_member: HashMap<String, Vec<String>> = HashMap::new();
    for (member_id, name) in &label_rows {
        labels_by_member.entry(member_id.clone()).or_default().push(name.clone());
    }
    let all_labels: Vec<String> = {
        let mut names: Vec<String> = label_rows.into_iter().map(|(_, name)| name).collect();
        names.sort();
        names.dedup();
        names
    };

    let timezone = state.settings.get_str("timezone").unwrap_or_else(|| "Etc/UTC".into());
    let per_page = 100;
    let total_pages = (filtered_count + per_page - 1) / per_page;

    let rows: String = members
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let name = m.name.as_deref().filter(|n| !n.trim().is_empty()).unwrap_or(&m.email);
            let initial = name.chars().next().unwrap_or('?').to_uppercase().to_string();
            let (chip, status_label) = match m.status.as_str() {
                "paid" => ("paid", "Paid"),
                "comped" => ("comped", "Comped"),
                _ => ("free", "Free"),
            };
            // Three pills fit the column; the rest fold into a "+N" that
            // carries the full set in its tooltip.
            let labels = labels_by_member.get(&m.id).cloned().unwrap_or_default();
            let pills: String = match labels.len() {
                0 => String::new(),
                n if n > 3 => format!(
                    r#"{shown}<span class="label-pill more" title="{all}">+{rest}</span>"#,
                    shown = labels[..3].iter().map(|l| pill(l)).collect::<String>(),
                    all = esc(&labels.join(", ")),
                    rest = n - 3,
                ),
                _ => labels.iter().map(|l| pill(l)).collect::<String>(),
            };
            format!(
                r#"<article class="member-row rise" style="--i:{delay}">
<label class="row-check"><input type="checkbox" form="batch-list" name="ids" value="{id}" aria-label="Select {name_attr}"><span class="box">{check}</span></label>
<a class="member-row-link" href="/vuuut/members/{id}/">
<span class="member-face" aria-hidden="true">{initial}</span>
<span class="member-main"><span class="member-name"{note_attr}>{name}</span><span class="member-email">{email}</span></span>
<span class="member-labels">{pills}</span>
<span class="member-status"><span class="chip {chip}">{status_label}</span></span>
<span class="member-added" title="Joined {added_title}">{added}</span>
</a>
<div class="row-end">
<form class="post-row-action" method="post" action="/vuuut/members/{id}/delete/" data-confirm="Delete member|&#8220;{name_attr}&#8221; will be permanently removed, along with their subscriptions and labels.">
<button class="icon-btn danger" title="Delete" aria-label="Delete {name_attr}">{del}</button></form>
</div>
</article>"#,
                delay = i.min(14),
                id = esc(&m.id),
                check = svg("check"),
                initial = esc(&initial),
                name = esc(name),
                name_attr = esc(name),
                note_attr = m
                    .note
                    .as_deref()
                    .filter(|n| !n.trim().is_empty())
                    .map(|n| format!(" title=\"{}\"", esc(n)))
                    .unwrap_or_default(),
                email = esc(&m.email),
                pills = pills,
                chip = chip,
                status_label = status_label,
                added = esc(&vuuut_core::dates::short_date_in_zone(&m.created_at, &timezone)),
                added_title = esc(&vuuut_core::dates::short_date_in_zone(&m.created_at, &timezone)),
                del = svg("delete"),
            )
        })
        .collect();

    // Query params that every link on this page must carry — the tabs, the
    // pager and the search form would each otherwise drop the others' state.
    let carry = |page_no: i64| -> String {
        let mut s = form_urlencoded::Serializer::new(String::new());
        if filter != "all" {
            s.append_pair("filter", filter);
        }
        if !search.is_empty() {
            s.append_pair("search", &search);
        }
        if page_no > 1 {
            s.append_pair("page", &page_no.to_string());
        }
        s.finish()
    };
    let seg_suffix = if search.is_empty() {
        String::new()
    } else {
        format!("&amp;search={}", esc(&search))
    };

    let pager = if total_pages > 1 || (filtered_count != count) {
        format!(
            r#"<div class="pager"><span>{matching}{page_of}</span>{prev}{next}</div>"#,
            matching = if filtered_count != count {
                format!("{} matching", filtered_count)
            } else {
                String::new()
            },
            page_of = if total_pages > 1 {
                format!(" · page {} of {}", page, total_pages.max(1))
            } else {
                String::new()
            },
            prev = if page > 1 {
                format!(r#"<a class="btn tonal small" href="?{}">Previous</a>"#, carry(page - 1))
            } else {
                String::new()
            },
            next = if page < total_pages {
                format!(r#"<a class="btn tonal small" href="?{}">Next</a>"#, carry(page + 1))
            } else {
                String::new()
            },
        )
    } else {
        String::new()
    };

    let list = if count == 0 {
        // Nothing exists yet: tabs, search and checkboxes would all be
        // furniture in an empty room. The create form is one click up in
        // the header.
        r#"<div class="card padded rise" style="--i:3;text-align:center;padding:48px 20px">
<p style="margin:0 0 4px;font-weight:600;font-size:17px">No members yet</p>
<p class="muted" style="margin:0 0 20px">Add the first one with <b>New member</b>, above.</p></div>"#
            .to_string()
    } else {
        let head = if members.is_empty() {
            // A view with nothing in it — say so, and offer the way back,
            // which the old page left as a bare empty card.
            r#"<div class="filter-empty on"><p>No members match this view.</p>
<a class="btn tonal small" href="/vuuut/members/">Clear filter &amp; search</a></div>"#
                .to_string()
        } else {
            format!(
                r#"<div class="list-head">
<label class="row-check" title="Select all members on this page"><input type="checkbox" data-select-all form="batch-list" aria-label="Select all members on this page"><span class="box">{check}</span></label>
<span class="lh-spacer face" aria-hidden="true"></span>
<div class="lh-main"><span class="lh-label">Member</span></div>
<div class="lh-labels"><span class="lh-label">Labels</span></div>
<div class="lh-status"><span class="lh-label">Status</span></div>
<div class="lh-label" style="width:96px;text-align:right">Added</div>
</div>
{rows}"#,
                check = svg("check"),
                rows = rows,
            )
        };
        // The search is its own form; the filter menu holds another. Forms
        // cannot nest, so the toolbar is the row that holds them both rather
        // than being one of them.
        format!(
            r#"{seg}
<div class="list-tools rise" style="--i:0">
<form class="tool-form" method="get" action="/vuuut/members/">
<input type="hidden" name="filter" value="{filter}">
<input type="hidden" name="nql" value="{nql_attr}">
<div class="search">{search_icon}<input name="search" type="search" value="{search_attr}" placeholder="Search by name, email or note" aria-label="Search members"></div>
</form>
{filter_menu}</div>
<div data-batch>
<div class="member-list rise">{head}</div>
{batch}
</div>
{pager}"#,
            seg = seg_filter_bar(MEMBER_FILTERS, "/vuuut/members/", filter, &seg_suffix, &counts),
            filter = esc(filter),
            nql_attr = esc(&nql),
            search_icon = svg("search"),
            search_attr = esc(&search),
            filter_menu = filter_menu(
                "/vuuut/members/",
                "members",
                &nql,
                &format!(
                    r#"<input type="hidden" name="filter" value="{filter}"><input type="hidden" name="search" value="{search_attr}">"#,
                    filter = esc(filter),
                    search_attr = esc(&search),
                ),
                "status:paid+label:vip · created_at:>'2026-01-01' · email:~'@acme.com'",
            ),
            head = head,
            batch = member_batch_bar(&all_labels),
            pager = pager,
        )
    };

    page_for_role(
        actor_role,
        "Members",
        "members",
        Some(&user),
        &format!(
            r#"<header class="page-head rise"><a class="icon-btn" style="transform:rotate(180deg)" href="/vuuut/memberships/" title="Back to Memberships">{up}</a>
<div><h1>Members</h1><p class="sub">{count} {word}</p></div>
<div class="actions">
<details class="head-pop" data-menu>
<summary class="btn tonal">{upload} Import</summary>
<div class="pop">
<p style="margin:0 0 14px;font-weight:600">Import members</p>
<form method="post" action="/vuuut/members/import/" enctype="multipart/form-data">
<input type="file" name="file" accept=".csv,text/csv" required class="filefield">
<button class="btn tonal" type="submit" style="margin-top:14px">Import CSV</button>
</form>
<p class="muted" style="margin:12px 0 0;font-size:12px">A CSV with at least an <code>email</code> column. Rows whose email already exists update that member instead of duplicating it.</p>
</div>
</details>
<a class="btn tonal" href="/vuuut/members/export/{export_query}" title="{export_title}">{download} Export</a>
<a class="btn" href="/vuuut/members/new/">{add} New member</a>
</div></header>
{banner}
{list}"#,
            // The list is the Memberships module's Members tab, so it leads
            // back up to the overview the way every other child screen in
            // this admin does. It does not carry the module's tab bar: it
            // has a segmented bar of its own for the status filters, and two
            // stacked bars read as a mistake rather than as navigation.
            up = svg("chevron"),
            upload = svg("upload"),
            download = svg("open"),
            add = svg("add"),
            count = count,
            word = if count == 1 { "member" } else { "members" },
            // Export follows the view on screen. The old page had a second
            // "Export filtered members" button bolted on beside this one,
            // which meant two buttons whose difference you had to know.
            export_query = match members_nql(filter, &search, &nql) {
                Some(view) => format!("?filter={}", url_value(&view)),
                None => String::new(),
            },
            export_title = if members_nql(filter, &search, &nql).is_some() {
                "Download the members matching the current view as CSV"
            } else {
                "Download every member as CSV"
            },
            banner = banner,
            list = list,
        ),
        true,
    )
    .into_response()
}

/// One label pill.
pub(crate) fn pill(name: &str) -> String {
    format!(r#"<span class="label-pill">{}</span>"#, esc(name))
}

/// The members batch bar: label on, label off, unsubscribe, delete. The
/// label pickers open out of the bar: "add" takes typed text (with the
/// site's labels as datalist suggestions, and unknown names are created),
/// "remove" offers only labels that exist, as chips.
///
/// Unsubscribe used to live in a script-built modal reached from a "Bulk
/// actions" button parked in the page header, beside a bare checkbox that
/// selected rows through a second, invisible selection. One bar, one
/// selection.
///
/// Every button except "Remove label" carries `formnovalidate`, for the same
/// reason the posts bar's do: the remove picker's `required` radios belong to
/// this one form, so with none picked the browser refuses every submit on the
/// bar — and refuses silently, the radio being inside a closed `<details>`
/// and therefore not focusable enough to complain about.
pub(crate) fn member_batch_bar(all_labels: &[String]) -> String {
    let options: String = all_labels
        .iter()
        .map(|l| format!("<option value=\"{}\">", esc(l)))
        .collect();
    let remove_chips: String = if all_labels.is_empty() {
        r#"<p class="muted" style="margin:4px 0 0;font-size:12.5px">No labels exist yet.</p>"#.to_string()
    } else {
        all_labels
            .iter()
            .map(|l| {
                format!(
                    r#"<label class="fchip"><input type="radio" name="label" value="{v}" required><span class="ck">{check}</span>{v}</label>"#,
                    v = esc(l),
                    check = svg("check"),
                )
            })
            .collect()
    };
    format!(
        r#"<form id="batch-list" class="batch" method="post" action="/vuuut/members/bulk/" data-word="member">
<div class="batch-bar">
<span class="bb-count"><b data-count>0 members</b> selected</span>
<details class="batch-pop" data-menu>
<summary class="bb-btn">{tags} Add label</summary>
<div class="pop">
<label class="field"><input name="label" list="all-labels" placeholder=" "><span>Label</span></label>
<datalist id="all-labels">{options}</datalist>
<button class="btn" type="submit" formnovalidate name="action" value="add_label">{check} Add label</button>
<p>Existing labels are suggested; a new name is created.</p>
</div>
</details>
<details class="batch-pop" data-menu>
<summary class="bb-btn">{close} Remove label</summary>
<div class="pop">
<div class="chips" style="margin-bottom:12px">{remove_chips}</div>
<button class="btn tonal" type="submit" name="action" value="remove_label">{close} Remove label</button>
</div>
</details>
<button class="bb-btn" type="submit" formnovalidate name="action" value="unsubscribe"
 data-confirm="Unsubscribe selected members|They stay members and keep their access; they stop receiving every newsletter."
 data-confirm-one="Unsubscribe 1 member|They stay a member and keep their access; they stop receiving every newsletter."
 data-confirm-many="Unsubscribe {{n}} members|They stay members and keep their access; they stop receiving every newsletter.">{mail} Unsubscribe</button>
<button class="bb-btn danger" type="submit" formnovalidate name="action" value="delete"
 data-confirm="Delete selected members|The selected members will be permanently removed, along with their subscriptions and labels."
 data-confirm-one="Delete 1 member|This member will be permanently removed, along with their subscriptions and labels."
 data-confirm-many="Delete {{n}} members|The {{n}} selected members will be permanently removed, along with their subscriptions and labels.">{del} Delete</button>
</div>
</form>"#,
        tags = svg("tags"),
        check = svg("check"),
        close = svg("close"),
        mail = svg("mail"),
        del = svg("delete"),
        options = options,
        remove_chips = remove_chips,
    )
}

/// What the members list's batch bar posted. `ids` repeats under one name,
/// and `label` arrives as a list because the add and remove popovers each
/// hold an input under that name — whichever was filled is the one that
/// means anything.
#[derive(Debug, Default)]
pub(crate) struct BulkMembersForm {
    action: String,
    ids: Vec<String>,
    label: Vec<String>,
}

impl BulkMembersForm {
    pub(crate) fn parse(body: &str) -> Self {
        let mut f = BulkMembersForm::default();
        for (k, v) in form_urlencoded::parse(body.as_bytes()) {
            match k.as_ref() {
                "action" => f.action = v.into_owned(),
                "ids" => f.ids.push(v.into_owned()),
                "label" => f.label.push(v.into_owned()),
                _ => {}
            }
        }
        f
    }
}

impl<S: Send + Sync> axum::extract::FromRequest<S> for BulkMembersForm {
    type Rejection = Response;
    async fn from_request(req: axum::extract::Request, state: &S) -> Result<Self, Self::Rejection> {
        let bytes = axum::body::Bytes::from_request(req, state)
            .await
            .map_err(axum::response::IntoResponse::into_response)?;
        Ok(BulkMembersForm::parse(&String::from_utf8_lossy(&bytes)))
    }
}

/// The members list's batch actions: add label, remove label, delete —
/// Ghost's own three. Labels are created by name when they do not exist,
/// exactly as the member editor's picker does.
pub(crate) async fn members_bulk(State(state): State<AppState>, headers: HeaderMap, form: BulkMembersForm) -> Response {
    let (user, _actor_role) = match require_role(&state, &headers, Role::Administrator).await {
        Ok(a) => (a.user, a.role),
        Err(r) => return r,
    };
    if form.ids.is_empty() {
        return members_flash("error", "Nothing was selected.");
    }
    let label = form
        .label
        .iter()
        .rev()
        .map(|l| l.trim().to_string())
        .find(|l| !l.is_empty());

    let mut done = 0usize;
    match form.action.as_str() {
        "delete" => {
            for id in &form.ids {
                if delete_member(&state, &user.id, id).await {
                    done += 1;
                }
            }
            if done == 0 {
                return members_flash("error", "Those members no longer exist.");
            }
            members_flash("ok", &format!("Deleted {} {}.", done, if done == 1 { "member" } else { "members" }))
        }
        "add_label" | "remove_label" => {
            let Some(label) = label else {
                return members_flash("error", "Type or pick a label first.");
            };
            let adding = form.action == "add_label";
            let label_id = if adding {
                match ensure_label(&state, &label).await {
                    Some(lid) => lid,
                    None => return members_flash("error", "The label could not be saved."),
                }
            } else {
                // Removing never creates anything; an unknown name simply
                // matches nothing, which is what was asked for.
                match sqlx::query_scalar::<_, String>("SELECT id FROM labels WHERE name = ?")
                    .bind(&label)
                    .fetch_optional(&state.db)
                    .await
                    .ok()
                    .flatten()
                {
                    Some(lid) => lid,
                    None => {
                        return members_flash("ok", &format!("No member has the label “{label}”."))
                    }
                }
            };
            for id in &form.ids {
                if adding {
                    let _ = sqlx::query(
                        vuuut_db::dialect::sql("INSERT INTO members_labels (id, member_id, label_id, sort_order) VALUES (?, ?, ?, 0) \
                         ON CONFLICT DO NOTHING"),
                    )
                    .bind(vuuut_core::ids::new_id())
                    .bind(id)
                    .bind(&label_id)
                    .execute(&state.db)
                    .await;
                } else {
                    let _ = sqlx::query("DELETE FROM members_labels WHERE member_id = ? AND label_id = ?")
                        .bind(id)
                        .bind(&label_id)
                        .execute(&state.db)
                        .await;
                }
                done += 1;
            }
            let verb = if adding { "added to" } else { "removed from" };
            members_flash(
                "ok",
                &format!("Label “{label}” {verb} {} {}.", done, if done == 1 { "member" } else { "members" }),
            )
        }
        "unsubscribe" => {
            // Off every newsletter, not deleted: the member keeps their
            // account, their tier and their access. Ghost's own bulk
            // unsubscribe does the same.
            for id in &form.ids {
                let _ = sqlx::query("DELETE FROM members_newsletters WHERE member_id = ?")
                    .bind(id)
                    .execute(&state.db)
                    .await;
                done += 1;
            }
            members_flash(
                "ok",
                &format!(
                    "Unsubscribed {} {} from every newsletter.",
                    done,
                    if done == 1 { "member" } else { "members" }
                ),
            )
        }
        _ => members_flash("error", "Unknown batch action."),
    }
}

/// Redirect back to the members page carrying a one-shot banner.
pub(crate) fn members_flash(kind: &str, message: &str) -> Response {
    let encoded: String = form_urlencoded::Serializer::new(String::new())
        .append_pair(kind, message)
        .finish();
    Redirect::to(&format!("/vuuut/members/?{encoded}")).into_response()
}

//! The inbox: conversations on the left, the thread in the middle, the
//! visitor on the right. Every action is a plain form that posts and
//! redirects back, so it all works without scripts; `support-inbox.js`
//! makes it live — it polls `live.json` for new messages, the list and the
//! visitor's typing, sends replies without a reload, reports the agent's
//! own typing and presence, and offers canned replies on `/`.

use super::*;

/// The list's filters, reduced to known values before they are linked.
#[derive(Debug, Clone, Default)]
pub(crate) struct Filters {
    pub status: &'static str,
    pub owner: &'static str,
    pub q: String,
    pub label: String,
}

impl Filters {
    pub fn from(q: &HashMap<String, String>) -> Filters {
        let status = match q.get("status").map(String::as_str) {
            Some("pending") => "pending",
            Some("resolved") => "resolved",
            Some("all") => "all",
            _ => "open",
        };
        let owner = match q.get("owner").map(String::as_str) {
            Some("mine") => "mine",
            Some("unassigned") => "unassigned",
            _ => "all",
        };
        Filters {
            status,
            owner,
            q: vuuut_core::directory::clean(q.get("q").map(String::as_str).unwrap_or(""), 100),
            label: rules::labels(q.get("label").map(String::as_str).unwrap_or(""))
                .split(',')
                .next()
                .unwrap_or("")
                .to_string(),
        }
    }

    /// The query string that keeps these filters, `?…` or empty.
    pub fn query(&self) -> String {
        let mut s = form_urlencoded::Serializer::new(String::new());
        if self.status != "open" {
            s.append_pair("status", self.status);
        }
        if self.owner != "all" {
            s.append_pair("owner", self.owner);
        }
        if !self.q.is_empty() {
            s.append_pair("q", &self.q);
        }
        if !self.label.is_empty() {
            s.append_pair("label", &self.label);
        }
        let out = s.finish();
        if out.is_empty() {
            out
        } else {
            format!("?{out}")
        }
    }

    fn with(&self, f: impl FnOnce(&mut Filters)) -> String {
        let mut c = self.clone();
        f(&mut c);
        c.query()
    }

    fn repo<'a>(&'a self, me: &'a str) -> repo::Filter<'a> {
        repo::Filter {
            status: (self.status != "all").then_some(self.status),
            owner: (self.owner != "all").then_some(self.owner),
            me,
            label: (!self.label.is_empty()).then_some(self.label.as_str()),
            q: (!self.q.is_empty()).then_some(self.q.as_str()),
            channel: None,
        }
    }
}

/// One conversation in the list.
pub(crate) fn list_row(c: &repo::Conversation, active: Option<&str>, query: &str) -> String {
    let (chip, label) = status_chip(&c.status);
    let unread = c.unread_agent > 0 && c.status != "resolved";
    let labels: String =
        c.label_list().iter().take(3).map(|l| format!(r#"<span class="sp-label">{}</span>"#, esc(l))).collect();
    format!(
        r#"<a class="sp-conv{on}{un}" href="{INBOX}{id}/{query}" data-id="{id}"><span class="sp-av tint-{tint}">{ini}</span>
<span class="sp-conv-body"><span class="sp-conv-top"><b>{name}</b><time>{when}</time></span>
<span class="sp-conv-preview">{from}{preview}</span>
<span class="sp-conv-meta"><span class="chip {chip}">{label}</span>{channel}{assignee}{labels}{count}</span></span></a>"#,
        on = if active == Some(c.id.as_str()) { " on" } else { "" },
        un = if unread { " unread" } else { "" },
        id = esc(&c.id),
        query = esc(query),
        tint = tint_for(c.number),
        ini = esc(&c.initials()),
        name = esc(&c.display_name()),
        when = esc(&ago(&c.last_message_at)),
        from = if c.last_from == "agent" { "You: " } else { "" },
        preview = esc(&c.last_preview),
        channel = if c.channel == "form" { r#"<span class="sp-tag">Left a message</span>"# } else { "" },
        assignee = if c.assignee_name.is_empty() {
            String::new()
        } else {
            format!(r#"<span class="sp-tag">{}</span>"#, esc(&c.assignee_name))
        },
        count = if unread { format!(r#"<span class="sp-count">{}</span>"#, c.unread_agent) } else { String::new() },
    )
}

/// One message in the thread. Text only through `render_text`.
pub(crate) fn message_html(m: &repo::Message, visitor_name: &str) -> String {
    let at = m.created_at.get(11..16).unwrap_or("");
    let date = m.created_at.get(..10).unwrap_or("");
    match m.author.as_str() {
        "system" => format!(
            r#"<div class="sp-msg system" data-seq="{seq}"><span>{body}</span> <time title="{date}">{at}</time></div>"#,
            seq = m.seq,
            body = rules::render_text(&m.body),
            date = esc(date),
            at = esc(at)
        ),
        "visitor" => format!(
            r#"<div class="sp-msg visitor" data-seq="{seq}"><div class="sp-bubble">{body}</div><div class="sp-msg-meta">{who} · <time title="{date} UTC">{at}</time></div></div>"#,
            seq = m.seq,
            body = rules::render_text(&m.body),
            who = esc(visitor_name),
            date = esc(date),
            at = esc(at)
        ),
        author => format!(
            r#"<div class="sp-msg {cls}" data-seq="{seq}"><div class="sp-bubble">{note}{body}</div><div class="sp-msg-meta">{who} · <time title="{date} UTC">{at}</time></div></div>"#,
            cls = if author == "note" { "note" } else { "agent" },
            note = if author == "note" { r#"<span class="sp-note-tag">Private note</span>"# } else { "" },
            seq = m.seq,
            body = rules::render_text(&m.body),
            who = esc(&m.author_name),
            date = esc(date),
            at = esc(at)
        ),
    }
}

fn folder(f: &Filters, key: &'static str, label: &str, n: Option<i64>) -> String {
    format!(
        r#"<a class="sp-folder{on}" href="{INBOX}{q}">{label}{n}</a>"#,
        on = if f.status == key { " on" } else { "" },
        q = esc(&f.with(|c| c.status = key)),
        label = esc(label),
        n = n.filter(|n| *n > 0).map(|n| format!("<span>{n}</span>")).unwrap_or_default(),
    )
}

async fn list_html(state: &AppState, f: &Filters, me: &str, active: Option<&str>) -> String {
    let list = repo::list(&state.db, &f.repo(me), 100).await;
    if list.is_empty() {
        let what = match f.status {
            "open" => "No open conversations. Nice work.",
            "pending" => "Nothing is waiting on a visitor.",
            "resolved" => "Nothing resolved yet.",
            _ => "No conversations.",
        };
        return format!(
            r#"<div class="sp-list-empty">{}<p>{}</p></div>"#,
            svg("inbox"),
            esc(if f.q.is_empty() && f.label.is_empty() { what } else { "Nothing matches." })
        );
    }
    let q = f.query();
    list.iter().map(|c| list_row(c, active, &q)).collect()
}

pub(crate) async fn inbox_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    inbox(state, headers, q, None).await
}

pub(crate) async fn conversation_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    inbox(state, headers, q, Some(id)).await
}

async fn inbox(state: AppState, headers: HeaderMap, q: HashMap<String, String>, id: Option<String>) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = sp_settings(&state);
    let f = Filters::from(&q);
    let me = actor.user.id.clone();
    repo::heartbeat(&state.db, &me, None).await;
    let conversation = match id.as_deref() {
        Some(id) if valid_id(id) => match repo::find(&state.db, id).await {
            Some(c) => Some(c),
            None => return flash_to(INBOX, "error", "That conversation no longer exists."),
        },
        Some(_) => return flash_to(INBOX, "error", "That conversation no longer exists."),
        None => None,
    };
    if let Some(c) = &conversation {
        repo::mark_read(&state.db, &c.id).await;
    }
    let counts = repo::counts(&state.db, &me).await;
    let list = list_html(&state, &f, &me, conversation.as_ref().map(|c| c.id.as_str())).await;
    let away = repo::is_away(&state.db, &me).await;
    let labels = repo::all_labels(&state.db).await;
    let owner_opts: String = [("all", "Everyone's"), ("mine", "Mine"), ("unassigned", "Unassigned")]
        .iter()
        .map(|(k, l)| {
            format!(r#"<option value="{k}"{s}>{l}</option>"#, s = if *k == f.owner { " selected" } else { "" })
        })
        .collect();
    let label_opts: String = std::iter::once(r#"<option value="">All labels</option>"#.to_string())
        .chain(labels.iter().take(30).map(|(l, n)| {
            format!(
                r#"<option value="{l}"{s}>{l} ({n})</option>"#,
                l = esc(l),
                s = if *l == f.label { " selected" } else { "" }
            )
        }))
        .collect();

    let (thread, side, after) = match &conversation {
        Some(c) => {
            let msgs = repo::messages(&state.db, &c.id, 0, true).await;
            let after = msgs.last().map(|m| m.seq).unwrap_or(0);
            (thread_html(&state, c, &msgs, &actor, &f).await, side_html(&state, c, &actor, &f).await, after)
        }
        None => (
            format!(
                r#"<div class="sp-thread-empty">{ic}<h3>{title}</h3><p class="muted">{sub}</p></div>"#,
                ic = svg("support"),
                title = if counts.unread > 0 {
                    format!(
                        "{} waiting for a reply",
                        if counts.unread == 1 {
                            "1 conversation".into()
                        } else {
                            format!("{} conversations", counts.unread)
                        }
                    )
                } else {
                    "Pick a conversation".into()
                },
                sub = if s.enabled {
                    "New chats appear on the left as they arrive. Keep this page open to show visitors you're online."
                } else {
                    "The widget is switched off, so no new chats will arrive. Turn it on in Settings."
                },
            ),
            String::new(),
            0,
        ),
    };
    let canned = repo::canned(&state.db).await;
    // Canned replies for the `/` picker, as JSON that cannot close the tag.
    let canned_json = serde_json::to_string(
        &canned
            .iter()
            .map(|c| serde_json::json!({ "id": c.id, "s": c.shortcut, "t": c.title, "b": c.body }))
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| "[]".into())
    .replace('<', "\\u003c")
    .replace('>', "\\u003e")
    .replace('&', "\\u0026");
    let hash = {
        static HASH: std::sync::LazyLock<String> =
            std::sync::LazyLock::new(|| crate::asset_hash(include_str!("../../assets/support-inbox.js")));
        HASH.as_str()
    };

    page_for_role(
        actor.role,
        "Inbox · Live Chat",
        "tools",
        Some(&actor.user),
        &format!(
            r#"{head}{tabs}{banner}
<div class="sp-inbox rise" style="--i:2" data-live="{INBOX}live.json" data-conversation="{cid}" data-after="{after}" data-query="{query}" data-me="{me_name}" data-sound="{sound}">
<aside class="sp-list-pane">
<div class="sp-list-head">
<form class="sp-search" method="get" action="{INBOX}" role="search">{search_ic}<input type="search" name="q" value="{qv}" placeholder="Search name, email, message or #" aria-label="Search conversations">
<input type="hidden" name="status" value="{status}"><input type="hidden" name="owner" value="{owner}"></form>
<div class="sp-folders">{f_open}{f_pending}{f_resolved}{f_all}</div>
<form class="sp-filters" method="get" action="{INBOX}"><input type="hidden" name="status" value="{status}">{qhidden}
<select name="owner" aria-label="Whose" onchange="this.form.submit()">{owner_opts}</select><select name="label" aria-label="Label" onchange="this.form.submit()">{label_opts}</select>
<noscript><button class="btn text small" type="submit">Filter</button></noscript></form>
</div>
<div class="sp-list" data-sp-list>{list}</div>
<form class="sp-presence" method="post" action="/vuuut/support/presence/"><input type="hidden" name="away" value="{away_next}"><input type="hidden" name="back" value="{back}">
<span class="sp-dot{dot}"></span><span>{presence}</span><button class="btn text small" type="submit">{presence_btn}</button></form>
</aside>
<section class="sp-thread-pane">{thread}</section>
{side}
</div>
<datalist id="sp-label-list">{label_list}</datalist>
<script type="application/json" id="sp-canned">{canned_json}</script>
<script src="{ASSETS}/support-inbox.js?v={hash}" defer></script>"#,
            head = crate::tools::tool_head_back("support", BASE, None, &format!(r#"<a class="btn text" href="{CANNED}">{} Canned replies</a>"#, svg("bolt"))),
            tabs = tabs("inbox", actor.role.is_admin(), counts.unread),
            banner = flash_banner(&q),
            cid = conversation.as_ref().map(|c| esc(&c.id)).unwrap_or_default(),
            query = esc(&f.query()),
            me_name = esc(&name_of(&actor)),
            sound = if s.sound { "1" } else { "0" },
            search_ic = svg("search"),
            qv = esc(&f.q),
            status = f.status,
            owner = f.owner,
            qhidden = if f.q.is_empty() { String::new() } else { format!(r#"<input type="hidden" name="q" value="{}">"#, esc(&f.q)) },
            f_open = folder(&f, "open", "Open", Some(counts.open)),
            f_pending = folder(&f, "pending", "Pending", Some(counts.pending)),
            f_resolved = folder(&f, "resolved", "Resolved", None),
            f_all = folder(&f, "all", "All", None),
            label_list = labels.iter().take(50).map(|(l, _)| format!(r#"<option value="{}">"#, esc(l))).collect::<String>(),
            away_next = if away { "0" } else { "1" },
            back = esc(&format!("{}{}", conversation.as_ref().map(|c| format!("{INBOX}{}/", c.id)).unwrap_or_else(|| INBOX.to_string()), f.query())),
            dot = if away { "" } else { " on" },
            presence = if away { "You're away" } else { "You're available" },
            presence_btn = if away { "Go online" } else { "Set away" },
        ),
        true,
    )
    .into_response()
}

async fn thread_html(
    state: &AppState,
    c: &repo::Conversation,
    msgs: &[repo::Message],
    actor: &Actor,
    f: &Filters,
) -> String {
    let name = c.display_name();
    let back = f.query();
    let agents = repo::agents(&state.db).await;
    let assign_opts: String = std::iter::once(r#"<option value="">Unassigned</option>"#.to_string())
        .chain(agents.iter().map(|(id, n)| {
            format!(
                r#"<option value="{id}"{s}>{n}{me}</option>"#,
                id = esc(id),
                n = esc(n),
                s = if *id == c.assignee_id { " selected" } else { "" },
                me = if *id == actor.user.id { " (me)" } else { "" }
            )
        }))
        .collect();
    let status_btns = match c.status.as_str() {
        "resolved" => format!(
            r#"<button class="btn tonal small" name="status" value="open" type="submit">{} Reopen</button>"#,
            svg("repeat")
        ),
        "pending" => format!(
            r#"<button class="btn tonal small" name="status" value="open" type="submit">Open</button><button class="btn small" name="status" value="resolved" type="submit">{} Resolve</button>"#,
            svg("check")
        ),
        _ => format!(
            r#"<button class="btn text small" name="status" value="pending" type="submit" title="Waiting on the visitor">Pending</button><button class="btn small" name="status" value="resolved" type="submit">{} Resolve</button>"#,
            svg("check")
        ),
    };
    let typing = vuuut_core::dates::from_db_string(&c.visitor_typing_at)
        .is_some_and(|t| (chrono::Utc::now() - t).num_seconds() < 6);
    let msgs_html: String = msgs.iter().map(|m| message_html(m, &name)).collect();
    let (chip, label) = status_chip(&c.status);
    let blocked = if c.is_blocked() {
        r#"<div class="sp-blocked">This visitor is blocked — they can no longer send messages.</div>"#
    } else {
        ""
    };
    format!(
        r#"<header class="sp-thread-head"><a class="icon-btn sp-back" href="{INBOX}{back}" title="Back to the list">{back_ic}</a><span class="sp-av tint-{tint}">{ini}</span>
<div class="sp-thread-title"><b>{name}</b><span class="muted">#{number} · <span class="chip {chip}" data-sp-status>{label}</span> · started {started}</span></div>
<form class="sp-thread-actions" method="post" action="{INBOX}{id}/assign/"><input type="hidden" name="back" value="{back_e}"><label class="sp-assign" title="Assign">{person}<select name="user" aria-label="Assigned to" onchange="this.form.submit()">{assign_opts}</select></label><noscript><button class="btn text small">Assign</button></noscript></form>
<form class="sp-thread-actions" method="post" action="{INBOX}{id}/status/"><input type="hidden" name="back" value="{back_e}">{status_btns}</form></header>
<div class="sp-messages" data-sp-messages>{msgs_html}<div class="sp-typing" data-sp-typing{typing_hidden}><i></i><i></i><i></i><span>{first} is typing…</span></div></div>
{blocked}
<form class="sp-composer" method="post" action="{INBOX}{id}/reply/" data-sp-composer><input type="hidden" name="back" value="{back_e}">
<div class="sp-mode" role="tablist"><label><input type="radio" name="kind" value="reply" checked><span>Reply</span></label><label><input type="radio" name="kind" value="note"><span>{lock} Private note</span></label>
<span class="sp-hint muted">Enter to send · Shift+Enter for a new line · / for canned replies</span></div>
<div class="sp-canned-pop" data-sp-canned hidden></div>
<textarea name="body" rows="3" maxlength="2000" placeholder="Reply to {name_e}…" required data-sp-input></textarea>
<div class="sp-composer-foot"><button class="btn text small" type="button" data-sp-canned-btn>{bolt} Canned</button><span class="sp-send-wrap">
<label class="sp-resolve-too"><input type="checkbox" name="resolve" value="1"> and resolve</label><button class="btn" type="submit">{send} Send</button></span></div></form>"#,
        back = esc(&back),
        back_e = esc(&format!("{INBOX}{}/{back}", c.id)),
        back_ic = svg("chevron"),
        tint = tint_for(c.number),
        ini = esc(&c.initials()),
        name = esc(&name),
        number = c.number,
        started = esc(&ago(&c.created_at)),
        id = esc(&c.id),
        person = svg("person"),
        typing_hidden = if typing { "" } else { " hidden" },
        first = esc(name.split_whitespace().next().unwrap_or("Visitor")),
        lock = svg("lock"),
        name_e = esc(&name),
        bolt = svg("bolt"),
        send = svg("send"),
    )
}

async fn side_html(state: &AppState, c: &repo::Conversation, actor: &Actor, f: &Filters) -> String {
    let back = esc(&format!("{INBOX}{}/{}", c.id, f.query()));
    let history = repo::for_visitor(&state.db, &c.visitor_id).await;
    let history_html: String = history
        .iter()
        .filter(|h| h.id != c.id)
        .take(8)
        .map(|h| {
            let (chip, label) = status_chip(&h.status);
            format!(r#"<a class="sp-hist" href="{INBOX}{id}/"><span>#{n} · {when}</span><span class="chip {chip}">{label}</span><span class="sp-hist-p">{p}</span></a>"#, id = esc(&h.id), n = h.number, when = esc(&ago(&h.created_at)), p = esc(&h.last_preview))
        })
        .collect();
    let member = if c.member_id.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="sp-fact">{} <a href="/vuuut/members/{}/">Site member</a></div>"#,
            svg("person"),
            esc(&c.member_id)
        )
    };
    let site = state.site_url().trim_end_matches('/').to_string();
    let page = if c.page_url.starts_with('/') {
        format!(
            r#"<a href="{site}{p}" target="_blank" rel="noopener">{p}</a>"#,
            site = esc(&site),
            p = esc(&c.page_url)
        )
    } else {
        "—".into()
    };
    let last_page = if c.last_page.starts_with('/') && c.last_page != c.page_url {
        format!(
            r#"<div class="sp-fact">{} Now on <a href="{site}{p}" target="_blank" rel="noopener">{p}</a></div>"#,
            svg("eye"),
            site = esc(&site),
            p = esc(&c.last_page)
        )
    } else {
        String::new()
    };
    let online = vuuut_core::dates::from_db_string(&c.last_seen_at)
        .is_some_and(|t| (chrono::Utc::now() - t).num_seconds() < 120);
    let rating = match c.rating {
        r if r > 0 => format!(
            r#"<div class="sp-fact">👍 Rated good{}</div>"#,
            if c.rating_comment.is_empty() { String::new() } else { format!(": “{}”", esc(&c.rating_comment)) }
        ),
        r if r < 0 => format!(
            r#"<div class="sp-fact">👎 Rated bad{}</div>"#,
            if c.rating_comment.is_empty() { String::new() } else { format!(": “{}”", esc(&c.rating_comment)) }
        ),
        _ => String::new(),
    };
    let admin = actor.role.is_admin();
    format!(
        r#"<aside class="sp-side-pane">
<div class="sp-side-card sp-contact"><span class="sp-av big tint-{tint}">{ini}</span><b>{name}</b>{email}<span class="sp-online{on}">{online_label}</span></div>
<details class="sp-side-card" open><summary>Details</summary>
{member}<div class="sp-fact">{globe} Started on {page}</div>{last_page}
{referrer}<div class="sp-fact">{device} {browser}</div><div class="sp-fact">{clock} First reply {first}</div>{rating}
</details>
<details class="sp-side-card"><summary>Contact</summary>
<form method="post" action="{INBOX}{id}/visitor/" class="sp-side-form"><input type="hidden" name="back" value="{back}">
<label class="field"><input name="name" value="{name_v}" maxlength="80" placeholder=" "><span>Name</span></label>
<label class="field"><input name="email" type="email" value="{email_v}" maxlength="191" placeholder=" "><span>Email</span></label>
<button class="btn tonal small" type="submit">Save contact</button></form></details>
<details class="sp-side-card" open><summary>Labels</summary>
<form method="post" action="{INBOX}{id}/labels/" class="sp-side-form"><input type="hidden" name="back" value="{back}">
<label class="field"><input name="labels" value="{labels}" maxlength="200" placeholder=" " list="sp-label-list"><span>Comma separated</span></label>
<button class="btn tonal small" type="submit">Save labels</button></form></details>
{history}
<details class="sp-side-card"><summary>Actions</summary><div class="sp-side-actions">
<form method="post" action="{INBOX}{id}/block/"><input type="hidden" name="back" value="{back}"><input type="hidden" name="blocked" value="{block_next}"><button class="btn text small" type="submit">{block_ic} {block_label}</button></form>
{delete}</div></details>
</aside>"#,
        tint = tint_for(c.number),
        ini = esc(&c.initials()),
        name = esc(&c.display_name()),
        email = if c.email.is_empty() {
            r#"<span class="muted">No email address</span>"#.to_string()
        } else {
            format!(r#"<a href="mailto:{e}">{e}</a>"#, e = esc(&c.email))
        },
        on = if online { " on" } else { "" },
        online_label =
            if online { "On the site now".to_string() } else { format!("Last seen {}", esc(&ago(&c.last_seen_at))) },
        globe = svg("globe"),
        referrer = if c.referrer.is_empty() {
            String::new()
        } else {
            format!(
                r#"<div class="sp-fact">{} From {}</div>"#,
                svg("link"),
                esc(&c.referrer.chars().take(80).collect::<String>())
            )
        },
        device = svg("monitor"),
        browser = esc(&rules::browser_label(&c.user_agent)),
        clock = svg("history"),
        first = c
            .first_response_seconds()
            .map(|s| format!("after {}", rules::duration_label(s)))
            .unwrap_or_else(|| "— not yet".into()),
        id = esc(&c.id),
        name_v = esc(&c.name),
        email_v = esc(&c.email),
        labels = esc(&c.labels.replace(',', ", ")),
        history = if history_html.is_empty() {
            String::new()
        } else {
            format!(
                r#"<details class="sp-side-card" open><summary>Earlier conversations</summary>{history_html}</details>"#
            )
        },
        block_next = if c.is_blocked() { "0" } else { "1" },
        block_ic = svg("block"),
        block_label = if c.is_blocked() { "Unblock visitor" } else { "Block visitor" },
        delete = if admin {
            format!(
                r#"<form method="post" action="{INBOX}{id}/delete/" onsubmit="return confirm('Delete this conversation and all its messages?')"><button class="btn text small danger" type="submit">{} Delete conversation</button></form>"#,
                svg("delete"),
                id = esc(&c.id)
            )
        } else {
            String::new()
        },
    )
}

// ---------------------------------------------------------------------------
// writes
// ---------------------------------------------------------------------------

/// What the visitor and the log call an agent.
pub(crate) fn name_of(a: &Actor) -> String {
    a.user
        .name
        .clone()
        .filter(|n| !n.trim().is_empty())
        .or_else(|| a.user.email.clone())
        .unwrap_or_else(|| "Support".into())
}

/// Where to go after a write: the `back` field if it is an inbox address.
fn back_to(form: &HashMap<String, String>, id: &str) -> String {
    form.get("back")
        .filter(|b| b.starts_with(INBOX) && !b.contains("//") && !b.contains('\n'))
        .cloned()
        .unwrap_or_else(|| format!("{INBOX}{id}/"))
}

fn wants_json(headers: &HeaderMap) -> bool {
    headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.starts_with("application/json"))
}

async fn load(
    state: &AppState,
    headers: &HeaderMap,
    id: &str,
    role: Role,
) -> Result<(Actor, repo::Conversation), Response> {
    let actor = guard(state, headers, role, true).await?;
    if !valid_id(id) {
        return Err(flash_to(INBOX, "error", "That conversation no longer exists."));
    }
    match repo::find(&state.db, id).await {
        Some(c) => Ok((actor, c)),
        None => Err(flash_to(INBOX, "error", "That conversation no longer exists.")),
    }
}

pub(crate) async fn reply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let (actor, c) = match load(&state, &headers, &id, Role::Editor).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let back = back_to(&form, &c.id);
    let json = wants_json(&headers);
    let Some(body) = rules::message(form.get("body").map(String::as_str).unwrap_or("")) else {
        return if json {
            (StatusCode::BAD_REQUEST, axum::Json(serde_json::json!({ "error": "Write a reply first." })))
                .into_response()
        } else {
            flash_to(&back, "error", "Write a reply first.")
        };
    };
    let note = form.get("kind").is_some_and(|k| k == "note");
    let me = name_of(&actor);
    let author = if note {
        repo::Author::Note { user_id: &actor.user.id, name: &me }
    } else {
        repo::Author::Agent { user_id: &actor.user.id, name: &me }
    };
    if let Err(e) = repo::add_message(&state.db, &c.id, author, &body).await {
        tracing::error!("support: saving a reply failed: {}", e.message());
        return if json {
            (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(serde_json::json!({ "error": "Sending failed." })))
                .into_response()
        } else {
            flash_to(&back, "error", "Sending failed. Check the logs.")
        };
    }
    if let Some(cid) = form.get("canned").filter(|c| valid_id(c)) {
        repo::canned_used(&state.db, cid).await;
    }
    // Replying to an unassigned conversation takes it.
    if !note && c.assignee_id.is_empty() {
        let _ = repo::assign(&state.db, &c.id, Some(&actor.user.id)).await;
    }
    if form.get("resolve").is_some_and(|r| r == "1") {
        let _ = repo::set_status(&state.db, &c.id, "resolved").await;
        let _ = repo::add_message(
            &state.db,
            &c.id,
            repo::Author::System,
            &format!("{} resolved the conversation", name_of(&actor)),
        )
        .await;
    }
    repo::heartbeat(&state.db, &actor.user.id, None).await;
    if json {
        return axum::Json(serde_json::json!({ "ok": true })).into_response();
    }
    Redirect::to(&back).into_response()
}

pub(crate) async fn set_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let (actor, c) = match load(&state, &headers, &id, Role::Editor).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let back = back_to(&form, &c.id);
    let Some(status) = rules::status_key(form.get("status").map(String::as_str).unwrap_or("")) else {
        return flash_to(&back, "error", "Unknown status.");
    };
    if status == c.status {
        return Redirect::to(&back).into_response();
    }
    if let Err(e) = repo::set_status(&state.db, &c.id, status).await {
        tracing::error!("support: status change failed: {}", e.message());
        return flash_to(&back, "error", "Saving failed.");
    }
    let line = match status {
        "resolved" => format!("{} resolved the conversation", name_of(&actor)),
        "pending" => format!("{} marked it pending", name_of(&actor)),
        _ => format!("{} reopened the conversation", name_of(&actor)),
    };
    let _ = repo::add_message(&state.db, &c.id, repo::Author::System, &line).await;
    Redirect::to(&back).into_response()
}

pub(crate) async fn assign(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let (actor, c) = match load(&state, &headers, &id, Role::Editor).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let back = back_to(&form, &c.id);
    let wanted = form.get("user").map(String::as_str).unwrap_or("");
    let agents = repo::agents(&state.db).await;
    let target = if wanted.is_empty() {
        None
    } else {
        match agents.iter().find(|(id, _)| id == wanted) {
            Some(a) => Some(a.clone()),
            None => return flash_to(&back, "error", "Choose somebody on the staff."),
        }
    };
    if target.as_ref().map(|t| t.0.as_str()).unwrap_or("") == c.assignee_id {
        return Redirect::to(&back).into_response();
    }
    if let Err(e) = repo::assign(&state.db, &c.id, target.as_ref().map(|t| t.0.as_str())).await {
        tracing::error!("support: assigning failed: {}", e.message());
        return flash_to(&back, "error", "Saving failed.");
    }
    let line = match &target {
        Some((id, _)) if *id == actor.user.id => format!("{} took the conversation", name_of(&actor)),
        Some((_, name)) => format!("{} assigned it to {name}", name_of(&actor)),
        None => format!("{} unassigned it", name_of(&actor)),
    };
    let _ = repo::add_message(&state.db, &c.id, repo::Author::System, &line).await;
    Redirect::to(&back).into_response()
}

pub(crate) async fn set_labels(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let (_, c) = match load(&state, &headers, &id, Role::Editor).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let back = back_to(&form, &c.id);
    let labels = rules::labels(form.get("labels").map(String::as_str).unwrap_or(""));
    match repo::set_labels(&state.db, &c.id, &labels).await {
        Ok(()) => flash_to(&back, "ok", "Labels saved."),
        Err(_) => flash_to(&back, "error", "Saving failed."),
    }
}

pub(crate) async fn set_visitor(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let (_, c) = match load(&state, &headers, &id, Role::Editor).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let back = back_to(&form, &c.id);
    let v = match rules::VisitorInput::from(
        form.get("name").map(String::as_str).unwrap_or(""),
        form.get("email").map(String::as_str).unwrap_or(""),
        rules::PreChat::None,
    ) {
        Ok(v) => v,
        Err(e) => return flash_to(&back, "error", e),
    };
    match repo::set_visitor_details(&state.db, &c.visitor_id, &v.name, &v.email).await {
        Ok(()) => flash_to(&back, "ok", "Contact saved."),
        Err(_) => flash_to(&back, "error", "Saving failed."),
    }
}

pub(crate) async fn block(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let (actor, c) = match load(&state, &headers, &id, Role::Editor).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let back = back_to(&form, &c.id);
    let on = form.get("blocked").is_some_and(|b| b == "1");
    if repo::set_blocked(&state.db, &c.visitor_id, on).await.is_err() {
        return flash_to(&back, "error", "Saving failed.");
    }
    if on {
        let _ = repo::set_status(&state.db, &c.id, "resolved").await;
    }
    let _ = repo::add_message(
        &state.db,
        &c.id,
        repo::Author::System,
        &format!("{} {} the visitor", name_of(&actor), if on { "blocked" } else { "unblocked" }),
    )
    .await;
    flash_to(
        &back,
        "ok",
        if on {
            "Visitor blocked. They can no longer send messages from this browser or address."
        } else {
            "Visitor unblocked."
        },
    )
}

pub(crate) async fn delete(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let (_, c) = match load(&state, &headers, &id, Role::Administrator).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    match repo::delete(&state.db, &c.id).await {
        Ok(()) => flash_to(INBOX, "ok", &format!("Conversation #{} deleted.", c.number)),
        Err(_) => flash_to(INBOX, "error", "Deleting failed."),
    }
}

pub(crate) async fn presence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let away = form.get("away").is_some_and(|a| a == "1");
    repo::heartbeat(&state.db, &actor.user.id, Some(away)).await;
    if wants_json(&headers) {
        return axum::Json(serde_json::json!({ "ok": true, "away": away })).into_response();
    }
    let back =
        form.get("back").filter(|b| b.starts_with(INBOX) && !b.contains("//")).cloned().unwrap_or_else(|| INBOX.into());
    Redirect::to(&back).into_response()
}

pub(crate) async fn agent_typing(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    if valid_id(&id) {
        repo::agent_typing(&state.db, &id, &name_of(&actor)).await;
    }
    StatusCode::NO_CONTENT.into_response()
}

// ---------------------------------------------------------------------------
// live
// ---------------------------------------------------------------------------

/// What the inbox script polls: new messages in the open conversation, the
/// list as it now stands, and whether the visitor is typing. Also the
/// agent's heartbeat — an open inbox is what makes the team "online".
pub(crate) async fn live(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, axum::Json(serde_json::json!({ "error": "signed out" }))).into_response()
        }
    };
    repo::heartbeat(&state.db, &actor.user.id, None).await;
    let f = Filters::from(&q);
    let cid = q.get("c").filter(|c| valid_id(c));
    let mut out = serde_json::json!({});
    let mut active = None;
    if let Some(c) = match cid {
        Some(id) => repo::find(&state.db, id).await,
        None => None,
    } {
        let after = q.get("after").and_then(|a| a.parse::<i64>().ok()).unwrap_or(0).max(0);
        let msgs = repo::messages(&state.db, &c.id, after, true).await;
        if !msgs.is_empty() && q.get("focus").is_some_and(|f| f == "1") {
            repo::mark_read(&state.db, &c.id).await;
        }
        let name = c.display_name();
        let typing = vuuut_core::dates::from_db_string(&c.visitor_typing_at)
            .is_some_and(|t| (chrono::Utc::now() - t).num_seconds() < 6);
        let (chip, label) = status_chip(&c.status);
        out["conversation"] = serde_json::json!({
            "id": c.id,
            "after": msgs.last().map(|m| m.seq).unwrap_or(after),
            "html": msgs.iter().map(|m| message_html(m, &name)).collect::<String>(),
            "visitor_new": msgs.iter().filter(|m| m.author == "visitor").count(),
            "typing": typing,
            "status": c.status,
            "status_html": format!(r#"<span class="chip {chip}" data-sp-status>{label}</span>"#),
        });
        active = Some(c.id.clone());
    }
    let counts = repo::counts(&state.db, &actor.user.id).await;
    out["list"] = serde_json::json!(list_html(&state, &f, &actor.user.id, active.as_deref()).await);
    out["unread"] = serde_json::json!(counts.unread);
    out["open"] = serde_json::json!(counts.open);
    let mut r = axum::Json(out).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, axum::http::HeaderValue::from_static("no-store"));
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_are_reduced_to_known_values() {
        let q: HashMap<String, String> =
            [("status", "deleted\"><script>"), ("owner", "x"), ("label", "Bug Report, x"), ("q", "  hi ")]
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect();
        let f = Filters::from(&q);
        assert_eq!((f.status, f.owner, f.label.as_str(), f.q.as_str()), ("open", "all", "bug-report", "hi"));
        assert_eq!(f.query(), "?q=hi&label=bug-report");
    }

    #[test]
    fn a_hostile_visitor_is_escaped_everywhere() {
        let c = repo::Conversation {
            id: "abc".into(),
            number: 3,
            name: "<img src=x onerror=alert(1)>".into(),
            last_preview: "<script>x</script>".into(),
            labels: "a".into(),
            status: "open".into(),
            ..Default::default()
        };
        let row = list_row(&c, None, "");
        assert!(!row.contains("<img src=x") && !row.contains("<script>"));
        let m = repo::Message {
            seq: 1,
            author: "visitor".into(),
            body: "<b>hi</b>".into(),
            created_at: "2026-12-01 10:00:00".into(),
            ..Default::default()
        };
        let html = message_html(&m, "<i>x</i>");
        assert!(!html.contains("<b>hi") && !html.contains("<i>x"));
        let n = repo::Message {
            seq: 2,
            author: "note".into(),
            author_name: "Ann".into(),
            body: "secret".into(),
            created_at: "2026-12-01 10:00:00".into(),
            ..Default::default()
        };
        assert!(message_html(&n, "").contains("Private note"));
    }

    #[test]
    fn back_links_stay_in_the_inbox() {
        let f = |b: &str| -> HashMap<String, String> { [("back".to_string(), b.to_string())].into_iter().collect() };
        assert_eq!(back_to(&f("https://evil.example/"), "x"), "/vuuut/support/inbox/x/");
        assert_eq!(back_to(&f("/vuuut/support/inbox//evil"), "x"), "/vuuut/support/inbox/x/");
        assert_eq!(back_to(&f("/vuuut/support/inbox/y/?status=all"), "x"), "/vuuut/support/inbox/y/?status=all");
    }
}

//! "Load the sample": documentation, a helpdesk and updates for Orchard, a
//! made-up project planner, with some views, answers and searches, so every
//! screen can be seen working. The pages are Markdown read by the importer.

use super::*;
use vuuut_db::repos::docs::Feedback;

type File = (&'static str, &'static str);

const GUIDE: &[File] = &[
    ("10-start/_index.md", "---\ntitle: Getting started\ndescription: From signing up to a plan your team can follow.\n---\n"),
    ("10-start/10-what-orchard-is.md", "---\ntitle: What Orchard is\nsummary: Projects, tasks and the calendar, and how they fit together.\n---\nOrchard keeps the plan for your work in one place. There are three things to know.\n\n## Projects\n\nA project is a piece of work with an end: a launch, a move, a report. Everything else sits inside one.\n\n## Tasks\n\nA task is one thing one person does. It has an owner and, usually, a date.\n\n## The calendar\n\nThe calendar shows every task with a date, from every project you can open. You do not fill it in; it follows the tasks.\n\nNext, [make your first project](20-your-first-project.md)."),
    ("10-start/20-your-first-project.md", "---\ntitle: Your first project\nsummary: Make a project, add three tasks and give them owners.\nfeatured: true\nkeywords: begin, tutorial, quick start\n---\nThis takes about five minutes.\n\n## Make the project\n\n1. Press **New project** in the left-hand menu.\n2. Give it a name a colleague would recognise.\n3. Choose who can open it. You can change this later.\n\n## Add tasks\n\nPress `N` anywhere in the project and type. `Enter` saves the task and starts the next one.\n\n| Key | What it does |\n| --- | --- |\n| `N` | New task |\n| `D` | Give the task a date |\n| `A` | Give the task an owner |\n\n## See it on the calendar\n\nOpen **Calendar**. The tasks you gave a date are already there. Drag one to another day and its date changes in the project too."),
    ("10-start/30-invite-your-team.md", "---\ntitle: Invite your team\nsummary: Send invitations, and choose what people can change.\nkeywords: add users, members, colleagues\n---\nOpen **Team** and paste as many addresses as you like, one on each line.\n\n## What each role can do\n\n- **Owners** pay the bill and can delete the workspace.\n- **Editors** make and change projects.\n- **Guests** see only the projects they are added to, and are free.\n\nAn invitation works for seven days. You can send it again from the same screen."),
    ("20-planning/_index.md", "---\ntitle: Planning work\ndescription: Dates, repeating tasks and work that waits for other work.\n---\n"),
    ("20-planning/10-dates-and-reminders.md", "---\ntitle: Dates and reminders\nsummary: Due dates, start dates, and when Orchard writes to you.\n---\n## Due dates\n\nA due date is the last day a task can be finished. Tasks past it turn red and move to the top of **My work**.\n\n## Reminders\n\nOrchard sends one email in the morning with what is due that day. Turn it off, or change the hour, in **Settings → Notifications**."),
    ("20-planning/20-repeating-tasks.md", "---\ntitle: Repeating tasks\nsummary: Tasks that come back every week, month or year.\nkeywords: recurring\n---\nOpen the date of a task and choose **Repeat**.\n\nThe next one appears when you finish the last, so a missed week never leaves you with five copies.\n\n## Skip one\n\nChoose **Skip this one** in the task's menu. The rest keep their days."),
    ("20-planning/30-tasks-that-wait.md", "---\ntitle: Tasks that wait for others\nsummary: Link tasks so nobody starts too early.\nkeywords: dependencies, blocked\n---\nIn a task, choose **Waits for** and pick the task that has to be finished first.\n\nUntil then it is grey, and it is left out of the morning email. When the first task's date moves, Orchard offers to move the second by as many days."),
    ("30-connect/_index.md", "---\ntitle: Connecting other tools\ndescription: Your calendar, and the API.\n---\n"),
    ("30-connect/10-calendar-feed.md", "---\ntitle: See tasks in your own calendar\nsummary: A private address that Google, Apple and Outlook calendars follow.\nkeywords: ical, ics, google calendar, outlook\n---\nOpen **Calendar → Share** and copy the address. Add it to your calendar program as a subscription.\n\n> Anyone with the address can see your tasks. Press **Make a new address** if it gets out.\n\nMost programs look for changes every few hours, so a new task may take a while to show."),
    ("30-connect/20-api.md", "---\ntitle: The API\nsummary: Read and write projects and tasks from your own code.\nkeywords: rest, json, developers\n---\nMake a key in **Settings → API**, and send it with each request.\n\n```bash\ncurl https://api.orchard.example/v1/projects \\\n  -H \"Authorization: Bearer YOUR_KEY\"\n```\n\n## Limits\n\nYou can make 120 requests a minute. After that the answer is `429`, with a `Retry-After` header that says how long to wait."),
];

const HELP: &[File] = &[
    ("10-account/_index.md", "---\ntitle: Your account\ndescription: Signing in, email and leaving.\n---\n"),
    ("10-account/10-forgotten-password.md", "---\ntitle: I forgot my password\nsummary: Ask for a new one from the sign-in page.\nkeywords: reset, login\n---\nChoose **Forgotten?** under the password box and type your address. The link in the email works for one hour.\n\nNothing arrived? Look in the spam folder, and check that you typed the address you signed up with."),
    ("10-account/20-change-email.md", "---\ntitle: How do I change my email address?\nsummary: In Settings, then confirm it from the new inbox.\n---\nOpen **Settings → Profile**, type the new address and save. We send a link to the new address; the old one keeps working until you follow it."),
    ("10-account/30-delete-account.md", "---\ntitle: How do I delete my account?\nsummary: Settings → Profile → Delete. Export first.\nkeywords: close, cancel, leave\n---\nFirst give your projects to somebody else, or export them.\n\nThen open **Settings → Profile** and choose **Delete my account**. We keep a copy for 30 days in case you change your mind, and then it is gone."),
    ("20-billing/_index.md", "---\ntitle: Paying\ndescription: Plans, invoices and refunds.\n---\n"),
    ("20-billing/10-invoices.md", "---\ntitle: Where are my invoices?\nsummary: Every invoice is in Settings, under Plan.\nkeywords: receipt, vat\n---\nThe owner of the workspace finds them in **Settings → Plan → Invoices**. To put a company name and a VAT number on them, fill in **Billing details** on the same screen. It applies to the next invoice, not to earlier ones."),
    ("20-billing/20-who-counts.md", "---\ntitle: Who do we pay for?\nsummary: Owners and editors. Guests are free.\nkeywords: seats, price, users\n---\nYou pay for owners and editors. Guests are always free.\n\nWhen you add someone in the middle of a month, you pay for the days that are left."),
    ("30-trouble/_index.md", "---\ntitle: Something is wrong\ndescription: Problems people meet most.\n---\n"),
    ("30-trouble/10-no-emails.md", "---\ntitle: Why don't I get the morning email?\nsummary: You have nothing due, or it is turned off.\nkeywords: notifications, reminders\n---\nWe send it only on days when something is due.\n\nIf something was due, check that **Settings → Notifications** is on and has the right time zone. A colleague's spam folder often has the answer too."),
    ("30-trouble/20-cannot-open-project.md", "---\ntitle: Why can't I open a project?\nsummary: You have not been added to it yet.\nkeywords: access, permission, denied\n---\nGuests see only the projects they are added to. Ask the person who sent you the link to open **Share** in the project and add you."),
];

/// Days ago, then the file.
const UPDATES: &[(i64, File)] = &[
    (6, ("calendar-weeks.md", "title: The calendar has a week view\nsummary: See the next seven days with room to read them.\nversion: \"3.2\"\nlabels: new, fixed\n---\nThe calendar can now show one week at a time. Press `W` for the week and `M` for the month.\n\n- Tasks show their project and owner without opening them.\n- Dragging a task past Sunday turns the page.\n\nWe also fixed the wrong day being marked as today for people east of Tokyo.")),
    (24, ("faster-search.md", "title: Search is faster and forgives typing mistakes\nsummary: Results as you type, across every project.\nversion: \"3.1\"\nlabels: improved\n---\nSearch answers as you type, and finds “recieve” when you meant “receive”. It looks in comments now as well as in tasks.")),
    (41, ("sign-in-safety.md", "title: A second step when you sign in\nsummary: Protect your account with a code from your phone.\nlabels: new, security\n---\nTurn it on in **Settings → Safety**. Owners can ask everybody in a workspace to use it.")),
    (67, ("guests-free.md", "title: Guests are free\nsummary: Add clients and freelancers without paying for a seat.\nversion: \"3.0\"\nlabels: new\n---\nA guest sees the projects you add them to and nothing else. If you were paying for people who only look, change their role to guest and the next invoice follows.")),
    (95, ("smaller-things.md", "title: Smaller things\nsummary: Eleven fixes, and one button that is gone.\nversion: 2.9\nlabels: improved, fixed, removed\n---\n- Pasting a list makes one task for each line.\n- Long project names no longer hide the menu.\n- The old **Archive all** button is gone. Select the tasks and archive them instead.")),
];

pub(crate) async fn sample_load(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    match seed_sample_docs(&state.db, &state.settings).await {
        Ok(0) => flash_to(BASE, "error", "Every kind already has pages, so the sample was not added."),
        Ok(n) => {
            fire_site_changed(&state);
            flash_to(BASE, "ok", &format!("Loaded {n} sample pages, and turned the app on."))
        }
        Err(e) => {
            tracing::error!("docs: loading the sample failed: {}", e.message());
            flash_to(BASE, "error", "The sample could not be loaded.")
        }
    }
}

/// The sample, into a space of each kind that has nothing in it. Returns how
/// many pages were made. (`vuuut seed-docs`, Demo content, and the button.)
pub async fn seed_sample_docs(db: &vuuut_db::Db, settings: &vuuut_db::SettingsCache) -> vuuut_core::Result<usize> {
    let today = chrono::Utc::now();
    let own = |f: &[File]| -> Vec<(String, String)> { f.iter().map(|(p, t)| (p.to_string(), t.to_string())).collect() };
    let updates = UPDATES
        .iter()
        .map(|(ago, (path, text))| {
            let when = (today - chrono::Duration::days(*ago)).format("%Y-%m-%d");
            (path.to_string(), format!("---\npublished: \"{when}\"\n{text}"))
        })
        .collect();
    let mut made = 0;
    for (kind, intro, files) in [
        ("guide", "How to plan work with Orchard, from the first project to the API.", own(GUIDE)),
        ("help", "Short answers to what people ask us most.", own(HELP)),
        ("updates", "What is new in Orchard, and what we fixed.", updates),
    ] {
        let there = repo::spaces(db).await;
        let mut space = None;
        let mut taken = false;
        for s in there.iter().filter(|s| s.kind == kind) {
            match repo::articles(db, Some(&s.id)).await.is_empty() {
                true => space = space.or(Some(s.clone())),
                false => taken = true,
            }
        }
        if taken {
            continue;
        }
        let space = match space {
            Some(s) => s,
            None => {
                let mut s = rules::first_space(kind);
                s.intro = intro.into();
                if kind != "updates" {
                    s.contact_text = "Still stuck? Tell us what you tried and we will answer within a day.".into();
                    s.contact_label = "Write to us".into();
                    s.contact_url = "mailto:help@example.com".into();
                }
                let base = s.path.clone();
                let mut n = 2;
                while there.iter().any(|x| x.path == s.path) {
                    s.path = format!("{base}-{n}");
                    n += 1;
                }
                s.id = repo::save_space(db, &s).await?;
                s
            }
        };
        let import = rules::read_import(&files, |slug| space.link(&format!("{slug}/")))
            .map_err(vuuut_core::VuuutError::BadRequest)?;
        made += vuuut_api::docs::import(db, &space, &import, false).await?.added;
        if kind != "updates" {
            readers(db, &space).await?;
        }
    }
    if made > 0 {
        settings.set(db, rules::SETTING_ENABLED, &serde_json::json!(true)).await?;
    }
    Ok(made)
}

/// Some readers: views and answers that differ from page to page, two
/// messages and a few searches.
async fn readers(db: &vuuut_db::Db, space: &Space) -> vuuut_core::Result<()> {
    let list = repo::articles(db, Some(&space.id)).await;
    for (i, a) in list.iter().enumerate() {
        let n = i as i64;
        let (views, yes, no) = (640 / (n + 1) + 23, 14 - n % 9, (n * 5) % 7);
        sqlx::query("UPDATE docs_articles SET views = ?, helpful = ?, unhelpful = ? WHERE id = ?")
            .bind(views)
            .bind(yes)
            .bind(no)
            .bind(&a.id)
            .execute(db)
            .await
            .map_err(|e| vuuut_core::VuuutError::Db(e.to_string()))?;
    }
    let (slug, helpful, comment, email) = if space.is_guide() {
        (
            "calendar-feed",
            0,
            "It works in Google Calendar, but how often does Outlook look for changes?",
            "reader@example.com",
        )
    } else {
        ("who-counts", 1, "Clear, thank you. A line about yearly plans would help.", "")
    };
    if let Some(a) = list.iter().find(|a| a.slug == slug) {
        let f = Feedback {
            article_id: a.id.clone(),
            helpful,
            comment: comment.into(),
            email: email.into(),
            ..Default::default()
        };
        repo::add_feedback(db, &f).await?;
    }
    let searches: &[(&str, i64)] = if space.is_guide() {
        &[("calendar", 3), ("import from trello", 0), ("repeat", 2), ("import from trello", 0), ("gantt", 0)]
    } else {
        &[("invoice", 2), ("yearly discount", 0), ("password", 1), ("invoice", 2)]
    };
    for (words, found) in searches {
        repo::log_search(db, &space.id, words, *found).await;
    }
    Ok(())
}

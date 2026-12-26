//! Vuuut boot sequence.
//!
//! config → db + migrate + seed → settings cache → routes.yaml → redirects
//! → theme activation → build app → listen.
mod admin_address;
mod bundled_theme;
mod cli;
mod serve;

use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing_subscriber::EnvFilter;
use vuuut_api::AppState;
use vuuut_db::repos;

#[tokio::main]
async fn main() {
    // The commands that only read or write files print plainly and exit;
    // installing a log subscriber first would dress their output up as server
    // logs.
    let command = cli::parse();
    match &command {
        cli::Command::Help => return cli::print_help(),
        cli::Command::Version => return cli::print_version(),
        cli::Command::Setup(args) => {
            if let Err(e) = cli::setup(args) {
                eprintln!("\nsetup failed: {e}\n");
                std::process::exit(1);
            }
            return;
        }
        cli::Command::Systemd(args) => {
            if let Err(e) = cli::systemd(args) {
                eprintln!("{e}");
                std::process::exit(1);
            }
            return;
        }
        cli::Command::ThemeCatalog => {
            println!("{}", vuuut_admin_ui::theme_catalog_json());
            return;
        }
        cli::Command::Doctor
        | cli::Command::UseTheme(_)
        | cli::Command::SeedDemo
        | cli::Command::SeedDirectory
        | cli::Command::SeedLms
        | cli::Command::SeedLanguages
        | cli::Command::SeedBooking
        | cli::Command::SeedEvents
        | cli::Command::SeedCommunity
        | cli::Command::SeedForums
        | cli::Command::SeedJobs
        | cli::Command::SeedIms(_)
        | cli::Command::SeedAffiliates
        | cli::Command::SeedSupport
        | cli::Command::SeedProperties
        | cli::Command::SeedPodcast
        | cli::Command::SeedPortfolio(_)
        | cli::Command::SeedThemeDemo(_)
        | cli::Command::ImportContent(_)
        | cli::Command::ImportDocs(_)
        | cli::Command::SeedDocs
        | cli::Command::Start => {}
    }

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    if matches!(command, cli::Command::Doctor) {
        println!("\nChecking this install\n");
        std::process::exit(match cli::doctor().await {
            true => 0,
            false => 1,
        });
    }

    let started = std::time::Instant::now();

    // 1. config
    let config = Arc::new(vuuut_core::Config::load(None).expect("config"));
    tracing::info!("Vuuut booting (env: {})", config.env);

    // The base path from `config.url` decides both where the app mounts and
    // how every URL it writes is prefixed. Publish it before anything that
    // renders or serializes can run.
    let subdir = vuuut_core::url::init(&config.subdir()).expect("base path");
    if !subdir.is_empty() {
        tracing::info!("installed under base path {subdir} ({})", config.canonical_url());
    }

    // Resolve how to listen before doing any work: a contradiction between
    // `url` and `ssl` should fail in the first second with the fix in the
    // message, not after migrating a database.
    let plan = match config.serve_plan() {
        Ok(plan) => plan,
        Err(e) => {
            tracing::error!("{}", e.message());
            std::process::exit(1);
        }
    };

    // ensure content dirs
    for dir in [
        config.content_path(),
        config.themes_dir(),
        config.data_dir(),
        config.images_dir(),
        config.files_dir(),
        config.media_dir(),
        config.content_path().join("public"),
        config.content_path().join("logs"),
    ] {
        let _ = tokio::fs::create_dir_all(&dir).await;
    }
    match bundled_theme::install_if_none(&config.themes_dir()) {
        Ok(true) => tracing::info!(
            "no theme installed: wrote the bundled {} theme to {}",
            bundled_theme::NAME,
            config.themes_dir().display()
        ),
        Ok(false) => {}
        Err(e) => tracing::warn!("could not write the bundled {} theme: {e}", bundled_theme::NAME),
    }

    // 2. database + migrations
    //
    // SQLite or MySQL, decided by the `database` block; see
    // `vuuut_core::Config::db_target`.
    let target = config.db_target().expect("database configuration");
    let db = vuuut_db::pool::open(&target).await.expect("database");
    // Redacted: on MySQL this url carries the password, and this line goes to
    // a log the site's own administrators can read.
    tracing::info!("database ready: {}", target.redacted());

    // 3. seed on first boot
    if vuuut_db::seed::seed_if_empty(&db).await.expect("seed") {
        tracing::info!("seeded initial data (roles, settings, fixture posts)");
        if config.host_settings.as_object().is_some_and(|h| !h.is_empty()) {
            vuuut_db::seed::hosted_defaults(&db).await.expect("settings of a hosted site");
        }
    }
    vuuut_db::seed::populate_missing_settings(&db).await.expect("settings defaults");
    vuuut_db::seed::ensure_builtin_integrations(&db).await.expect("builtin integrations");
    vuuut_db::seed::ensure_default_automations(&db).await.expect("default automations");

    // Brute-force records outlive their own window; clearing the expired ones
    // at boot keeps the table from growing for the lifetime of the install.
    vuuut_api::brute::sweep(&db).await;

    // Content written before Ghost 5 is stored as Mobiledoc, which nothing
    // renders any more. Converting it once here means a legacy post nobody
    // edits is still readable and editable.
    match vuuut_render::mobiledoc::backfill_legacy_posts(&db).await {
        Ok(0) => {}
        Ok(converted) => tracing::info!("converted {converted} legacy Mobiledoc post(s) to Lexical"),
        Err(e) => tracing::warn!("Mobiledoc conversion skipped: {e}"),
    }

    // `vuuut seed-demo` fills the site with demo content and exits, rather
    // than starting the server
    if matches!(command, cli::Command::SeedDemo) {
        match vuuut_db::demo_seed::seed_demo(&db).await {
            Ok(s) => {
                tracing::info!(
                    "demo content seeded: {} posts ({} featured, {} replaced) across {} tags",
                    s.posts,
                    s.featured,
                    s.replaced,
                    s.tags
                );
            }
            Err(e) => {
                tracing::error!("demo seeding failed: {}", e.message());
                std::process::exit(1);
            }
        }
        return;
    }

    // `vuuut import-content demo.json [--with-settings]`: load a Ghost export
    // (a theme's demo content) through Universal import's own path, then
    // exit. Site settings in the file (menus, title) are skipped unless
    // --with-settings is given, so a demo never rewrites a site's menus.
    if let cli::Command::ImportDocs(args) = &command {
        std::process::exit(match cli::import_docs(&db, args).await {
            Ok(line) => {
                println!("{line}");
                0
            }
            Err(e) => {
                eprintln!("{e}");
                1
            }
        });
    }

    if let cli::Command::ImportContent(args) = &command {
        let Some(path) = args.get("file") else {
            eprintln!("usage: vuuut import-content <export.json> [--with-settings]");
            std::process::exit(2);
        };
        let raw = std::fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("cannot read {path}: {e}");
            std::process::exit(1)
        });
        let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap_or_else(|e| {
            eprintln!("{path} is not JSON: {e}");
            std::process::exit(1)
        });
        let mut data = parsed.pointer("/db/0/data").cloned().unwrap_or(parsed);
        if !args.flag("with-settings") {
            if let Some(m) = data.as_object_mut() {
                m.remove("settings");
            }
        }
        let owner = match vuuut_db::repos::users::find_owner(&db).await {
            Ok(Some(u)) => u.id,
            _ => {
                eprintln!("this site has no owner yet; finish setup first");
                std::process::exit(1);
            }
        };
        let posts = data["posts"].as_array().map(|p| p.len()).unwrap_or(0);
        let prepared = vuuut_api::publishing::prepare_content_import(&data);
        match vuuut_db::transfer::import(&db, &prepared, &owner).await {
            Ok(()) => tracing::info!("imported {posts} posts and pages from {path}; restart the server to see them"),
            Err(e) => {
                tracing::error!("import failed: {}", e.message());
                std::process::exit(1);
            }
        }
        return;
    }

    // `vuuut use-theme --theme NAME`: what the site wears at its next start.
    if let cli::Command::UseTheme(theme) = &command {
        let plain = !theme.is_empty() && theme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
        if !plain || !config.themes_dir().join(theme).join("package.json").exists() {
            tracing::error!("theme {theme:?} is not installed");
            std::process::exit(1);
        }
        let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
        if let Err(e) = settings.set(&db, "active_theme", &serde_json::json!(theme)).await {
            tracing::error!("could not switch the theme: {}", e.message());
            std::process::exit(1);
        }
        tracing::info!("the site now uses {theme}");
        return;
    }

    // `vuuut seed-theme-demo --theme NAME`: an installed theme's demo/
    // folder, as a removable dummy batch.
    if let cli::Command::SeedThemeDemo(theme) = &command {
        let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
        match vuuut_admin_ui::demos::seed_theme_demo(&db, &settings, &config.themes_dir(), theme).await {
            Ok(done) => {
                tracing::info!("theme demo seeded: {}", vuuut_core::demos::join_and(&done.made));
                for problem in &done.problems {
                    tracing::warn!("theme demo: {problem}");
                }
            }
            Err(e) => {
                tracing::error!("theme demo failed: {}", e.message());
                std::process::exit(1);
            }
        }
        return;
    }

    // The tool sample loaders below write straight into the tools' tables.
    // Whatever they add is recorded as one demo batch, so Demos → Remove
    // takes it away again like a sample installed from the screen.
    let tool_seed = matches!(
        command,
        cli::Command::SeedPodcast
            | cli::Command::SeedPortfolio(_)
            | cli::Command::SeedSupport
            | cli::Command::SeedAffiliates
            | cli::Command::SeedJobs
            | cli::Command::SeedDocs
            | cli::Command::SeedIms(_)
            | cli::Command::SeedProperties
            | cli::Command::SeedForums
            | cli::Command::SeedCommunity
            | cli::Command::SeedEvents
            | cli::Command::SeedBooking
            | cli::Command::SeedLms
            | cli::Command::SeedLanguages
            | cli::Command::SeedDirectory
    );
    let seed_before = if tool_seed { vuuut_db::repos::demos::tool_rows_before(&db).await.ok() } else { None };
    'seed: {
        // `vuuut seed-podcast`: the sample show for Tools → Podcast.
        if matches!(command, cli::Command::SeedPodcast) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::podcast::seed_sample_podcast(&db, &settings).await {
                Ok(n) => tracing::info!("sample podcast seeded: {n} episodes"),
                Err(e) => {
                    tracing::error!("podcast seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // `vuuut seed-portfolio [--studio]`: a sample for Tools → Portfolio.
        if let cli::Command::SeedPortfolio(studio) = command {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::portfolio::seed_sample_portfolio(&db, &settings, studio).await {
                Ok(n) => tracing::info!("sample portfolio seeded: {n} projects"),
                Err(e) => {
                    tracing::error!("portfolio seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // `vuuut seed-support`: a sample inbox for Tools → Live Chat.
        if matches!(command, cli::Command::SeedSupport) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::support::seed_sample_support(&db, &settings).await {
                Ok(l) => tracing::info!(
                    "sample support seeded: {} conversations, {} canned replies, {} articles",
                    l.conversations,
                    l.canned,
                    l.articles
                ),
                Err(e) => {
                    tracing::error!("support seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // `vuuut seed-affiliates`: the sample programme for Tools → Affiliates.
        if matches!(command, cli::Command::SeedAffiliates) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::affiliates::seed_sample_affiliates(&db, &settings).await {
                Ok(l) => tracing::info!("sample affiliates seeded: {} affiliates, {} links", l.affiliates, l.links),
                Err(e) => {
                    tracing::error!("affiliate seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // `vuuut seed-jobs`: the sample board for Tools → Jobs.
        if matches!(command, cli::Command::SeedJobs) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::jobs::seed_sample_jobs(&db, &settings).await {
                Ok(l) => tracing::info!("sample jobs seeded: {} jobs, {} companies", l.jobs, l.companies),
                Err(e) => {
                    tracing::error!("job seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // `vuuut seed-docs`: the sample for Apps → Docs & Updates.
        if matches!(command, cli::Command::SeedDocs) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::docs::seed_sample_docs(&db, &settings).await {
                Ok(n) => tracing::info!("sample documentation seeded: {n} pages"),
                Err(e) => {
                    tracing::error!("documentation seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // `vuuut seed-ims`: a sample institute for Apps → Institute Management System.
        if let cli::Command::SeedIms(kind) = &command {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            let kind = vuuut_core::ims::Kind::from_key(kind);
            match vuuut_admin_ui::ims::seed_sample_institute(&db, &settings, kind).await {
                Ok(l) if l.students == 0 => tracing::info!("the institute already has programs; nothing was seeded"),
                Ok(l) => tracing::info!(
                    "sample {} seeded: {} programs, {} staff, {} students",
                    kind.label().to_lowercase(),
                    l.programs,
                    l.staff,
                    l.students
                ),
                Err(e) => {
                    tracing::error!("institute seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // `vuuut seed-properties`: the sample agency for Tools → Properties.
        if matches!(command, cli::Command::SeedProperties) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::properties::seed_sample_properties(&db, &settings).await {
                Ok(l) => tracing::info!("sample properties seeded: {} listings, {} agents", l.properties, l.agents),
                Err(e) => {
                    tracing::error!("property seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // `vuuut seed-forums`: the sample board for Tools → Forums.
        if matches!(command, cli::Command::SeedForums) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::forums::seed_sample_forums(&db, &settings).await {
                Ok(made) => tracing::info!("sample forums seeded: {made} topics"),
                Err(e) => {
                    tracing::error!("forum seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // `vuuut seed-community`: the sample community for Tools → Community.
        if matches!(command, cli::Command::SeedCommunity) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::community::seed_sample_community(&db, &settings).await {
                Ok(made) => tracing::info!("sample community seeded: {made} members"),
                Err(e) => {
                    tracing::error!("community seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // `vuuut seed-events`: the sample programme for Tools → Events.
        if matches!(command, cli::Command::SeedEvents) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::events::seed_sample_events(&db, &settings).await {
                Ok(made) => tracing::info!("sample events seeded: {made} events"),
                Err(e) => {
                    tracing::error!("events seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // `vuuut seed-booking`: the sample business for Tools → Booking.
        if matches!(command, cli::Command::SeedBooking) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::booking::seed_sample_business(&db, &settings).await {
                Ok(made) => tracing::info!("sample business seeded: {made} services"),
                Err(e) => {
                    tracing::error!("booking seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        // Seed the selected LMS demo, then exit.
        if matches!(command, cli::Command::SeedLms | cli::Command::SeedLanguages) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            let result = if matches!(command, cli::Command::SeedLanguages) {
                vuuut_admin_ui::lms::seed_language_academy(&db, &settings).await
            } else {
                vuuut_admin_ui::lms::seed_sample_academy(&db, &settings, None).await
            };
            match result {
                Ok(made) => tracing::info!("sample academy seeded: {made} courses"),
                Err(e) => {
                    tracing::error!("academy seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }

        if matches!(command, cli::Command::SeedDirectory) {
            let settings = vuuut_db::SettingsCache::load(&db).await.expect("settings");
            match vuuut_admin_ui::demos::seed_directory_demo(&db, &settings).await {
                Ok(made) => tracing::info!("directory demo seeded: {made}"),
                Err(e) => {
                    tracing::error!("directory seeding failed: {}", e.message());
                    std::process::exit(1);
                }
            }
            break 'seed;
        }
    }
    if tool_seed {
        if let Some(before) = seed_before {
            let owner: Option<String> = sqlx::query_scalar(
                "SELECT u.id FROM users u JOIN roles_users ru ON ru.user_id = u.id JOIN roles r ON r.id = ru.role_id WHERE r.name = 'Owner' LIMIT 1",
            )
            .fetch_optional(&db)
            .await
            .ok()
            .flatten();
            let label = format!("cli:{}", std::env::args().nth(1).unwrap_or_default());
            match vuuut_db::repos::demos::create_batch(
                &db,
                &label,
                "Sample loaded from the command line",
                owner.as_deref().unwrap_or(""),
            )
            .await
            {
                Ok(batch) => match vuuut_db::repos::demos::record_tool_rows(&db, &batch, &before).await {
                    Ok(n) => {
                        tracing::info!("recorded {n} sample records as a demo batch (Demos → Remove takes them away)")
                    }
                    Err(e) => tracing::warn!("sample not recorded as a demo batch: {e}"),
                },
                Err(e) => tracing::warn!("sample not recorded as a demo batch: {e}"),
            }
        }
        return;
    }

    vuuut_core::staging::from_host(&config.host_settings);
    if let Some(of) = vuuut_core::staging::of() {
        tracing::info!("this is a staging copy of {of}: nothing is sent and nobody is charged");
    }

    // 4. settings cache
    let settings = Arc::new(
        vuuut_db::SettingsCache::load(&db)
            .await
            .expect("settings")
            .with_mail_config(&config.mail)
            .with_managed_mail(&config.host_settings),
    );

    // Apply the Security module's session policy to what is already in the
    // table: expire anything past its maximum age or idle limit, and drop
    // sessions whose user no longer exists. This has to come after the
    // settings cache, because the policy is two of its rows.
    //
    // It runs at boot rather than on a timer deliberately. The policy is
    // enforced on every request by
    // `vuuut_db::repos::sessions::get_user_within`, which refuses an expired
    // session *and* deletes it — so the correctness of the limit does not
    // depend on this call happening at all. What this does is clear rows
    // nobody will ever ask about again, which is housekeeping and does not
    // need to be timely. A periodic task would be a second, slower answer to
    // a question the guard already answers immediately.
    {
        let policy = vuuut_core::security::session_max_age_secs(&serde_json::json!({
            "security_session_days": settings.get("security_session_days"),
        }));
        let idle = vuuut_core::security::session_idle_secs(&serde_json::json!({
            "security_session_idle_minutes": settings.get("security_session_idle_minutes"),
        }));
        vuuut_db::repos::security::sweep(&db, policy, idle).await;
    }

    // Firewall rules whose expiry has passed. Reads already filter them, so
    // this only keeps the table from growing with rules nobody will ever see
    // again.
    match vuuut_db::repos::firewall::sweep_expired(&db).await {
        Ok(0) => {}
        Ok(n) => tracing::info!("firewall: removed {n} expired rule(s)"),
        Err(e) => tracing::warn!("firewall: could not sweep expired rules: {}", e.message()),
    }

    // 5. routes.yaml
    let routes_path = config.content_path().join("routes.yaml");
    let routes_yaml = match tokio::fs::read_to_string(&routes_path).await {
        Ok(y) => y,
        Err(_) => {
            tokio::fs::write(&routes_path, vuuut_routing::DEFAULT_ROUTES_YAML).await.ok();
            vuuut_routing::DEFAULT_ROUTES_YAML.to_string()
        }
    };
    let route_settings = vuuut_routing::routes_yaml::parse_routes_yaml(&routes_yaml).unwrap_or_else(|e| {
        tracing::error!("routes.yaml invalid ({e}); using defaults");
        vuuut_routing::routes_yaml::parse_routes_yaml(vuuut_routing::DEFAULT_ROUTES_YAML).unwrap()
    });
    let router_tree = Arc::new(vuuut_routing::RouterTree::build(&route_settings).expect("routes"));

    // 6. redirects.yaml
    let redirects =
        vuuut_routing::redirects::load_from(&config.content_path().join("redirects.yaml")).await.unwrap_or_default();

    // 7. theme activation — the configured theme first, then any other
    // installed one, so a theme that fails to compile cannot leave the site
    // (and the admin UI you'd fix it from) unbootable
    let active_name = settings.get_str("active_theme").unwrap_or_else(|| bundled_theme::NAME.into());
    let themes = vuuut_render::list_themes(&config.themes_dir());
    let mut candidates: Vec<_> = themes.iter().filter(|(name, _)| *name == active_name).collect();
    candidates.extend(themes.iter().filter(|(name, _)| *name != active_name));

    if candidates.is_empty() {
        tracing::error!("no themes found in {}", config.themes_dir().display());
        std::process::exit(1);
    }
    let site_origin =
        settings.get_str("site_url").unwrap_or_else(|| config.url.clone()).trim_end_matches('/').to_string();

    let mut activated = None;
    for (name, dir) in candidates {
        match vuuut_api::themes::build_theme_state(db.clone(), router_tree.clone(), site_origin.clone(), dir, &settings)
            .await
        {
            Ok(theme) => {
                activated = Some((name.clone(), theme));
                break;
            }
            Err(e) => tracing::error!("theme '{name}' failed to load: {}", e.message()),
        }
    }
    let Some((theme_name, theme)) = activated else {
        tracing::error!("no usable theme in {}", config.themes_dir().display());
        std::process::exit(1);
    };

    // Built before the state literal, which takes ownership of `db`.
    let firewall_cache = match vuuut_db::repos::firewall::RuleCache::load(&db).await {
        Ok(cache) => cache,
        Err(e) => {
            tracing::error!("firewall: could not load the rules, starting with none: {}", e.message());
            vuuut_db::repos::firewall::RuleCache::empty()
        }
    };
    let state = AppState {
        db,
        config: config.clone(),
        settings: settings.clone(),
        theme: Arc::new(RwLock::new(Arc::new(theme))),
        router: Arc::new(RwLock::new(router_tree)),
        redirects: Arc::new(RwLock::new(Arc::new(redirects))),
        setup_done: Arc::new(AtomicBool::new(false)),
        frontend_key: Arc::new(RwLock::new(None)),
        limits: Arc::new(vuuut_db::limits::Limits::load(&config.host_settings)),
        // Loaded here rather than lazily on the first request: the firewall
        // is consulted before anything else, and a first request that had to
        // wait on a query to find out whether it was allowed would be the one
        // request most likely to be arriving in a flood. A load that fails
        // gives an **empty** firewall, which lets everybody through — the
        // same choice `check` makes for an address it cannot parse, and for
        // the same reason: a database hiccup must not take the site off the
        // internet.
        firewall: firewall_cache,
    };
    state.refresh_setup_flag().await;
    vuuut_admin_ui::builder::refresh_vbuilder_layouts(&state).await;
    // the configured theme may be gone — record whichever one we fell back to
    if theme_name != active_name {
        let _ = settings.set(&state.db, "active_theme", &serde_json::json!(theme_name)).await;
    }
    tracing::info!("theme '{}' activated", theme_name);

    // log the content API key for immediate API testing
    if let Ok(Some(key)) = repos::integrations::internal_content_key(&state.db).await {
        tracing::info!("Content API key (vuuut-core-content): {key}");
    }

    vuuut_admin_ui::demo_site::prepare(&state).await;

    // 8. start the publisher for scheduled posts, then build the app mounted
    // under the base path. The publisher runs for the life of the process:
    // a post scheduled for Friday has nobody making a request at the moment
    // it is due, so nothing in the request path can publish it.
    vuuut_admin_ui::schedule::spawn(state.clone());
    // The automations engine. Like the publisher above it runs for the life
    // of the process: a member waiting three days for the next email in a
    // chain has nobody making a request when it comes due.
    vuuut_api::automations::engine::spawn(state.clone());
    // Tools → Booking: release unpaid holds, send reminders.
    vuuut_api::booking::spawn(state.clone());
    vuuut_api::events::spawn(state.clone());
    // Tools → Properties: IDX feed syncs and saved-search alerts.
    vuuut_api::property_feeds::spawn(state.clone());
    vuuut_api::jobs::spawn(state.clone());
    vuuut_api::support::spawn(state.clone());
    vuuut_api::crm::spawn(state.clone());
    vuuut_api::members::spawn_gift_delivery(state.clone());
    vuuut_api::newsletters::analytics::spawn(state.clone());
    // Ships operational rows to the analytics warehouse, if one is
    // configured. A self-hosted site has none and this does nothing.
    vuuut_api::tinybird_sync::spawn(state.clone());
    vuuut_api::click::spawn(state.clone());
    vuuut_api::explore::spawn(state.clone());
    vuuut_api::announcements::spawn(state.clone());
    // Automatic backups, on the schedule set in Settings → Backups.
    vuuut_api::backups::spawn(state.clone());
    vuuut_api::federation::spawn(state.clone());
    let admin_url = state.admin_url();
    let app = mount(build_app(state.clone()), subdir, state);

    // 9. listen
    tracing::info!(
        "Vuuut ready in {:.2}s — {} (admin at {}/)",
        started.elapsed().as_secs_f64(),
        config.canonical_url(),
        admin_url,
    );
    if let Err(e) = serve::run(&plan, app, &config.canonical_url()).await {
        tracing::error!("server stopped: {e}");
        std::process::exit(1);
    }
}

/// Mount the whole app under `subdir` by stripping the base path off incoming
/// requests, so every route inside the app stays declared at the root.
///
/// The app ends up reachable at the base path *and* at the server root. That
/// is deliberate: a reverse proxy fronting a subdirectory install may either
/// forward the prefix through —
///
/// ```nginx
/// location /blog/ { proxy_pass http://127.0.0.1:1971; }       # keeps /blog/
/// ```
///
/// — or strip it before forwarding:
///
/// ```nginx
/// location /blog/ { proxy_pass http://127.0.0.1:1971/; }      # strips /blog/
/// ```
///
/// Both are things people write, and which one you get turns on a single
/// trailing slash. Accepting either means the install works without the
/// operator having to know which convention their proxy follows — and the URLs
/// the app *writes* always carry the base path, so links stay correct either
/// way.
///
/// Rewriting the request *before* routing is what makes this work: the strip
/// has to happen ahead of route matching, so it is a layer wrapped around the
/// router rather than `Router::layer` (which only wraps the matched handler,
/// by which point the path has already been matched against the unstripped
/// URI). Nesting would not do either — the site router owns a `/{*path}`
/// catch-all, and a nested router alongside that catch-all leaves the base
/// path's own routes shadowed.
///
/// With no base path configured the layer passes every request through
/// untouched.
fn mount(
    app: axum::Router,
    subdir: &'static str,
    state: AppState,
) -> impl tower::Service<
    axum::extract::Request,
    Response = axum::response::Response,
    Error = std::convert::Infallible,
    Future = impl Send,
> + Clone
       + Send
       + 'static {
    use axum::extract::Request;
    use axum::http::uri::{PathAndQuery, Uri};
    use axum::response::IntoResponse;
    use tower::Layer;

    axum::middleware::from_fn_with_state(
        state,
        move |axum::extract::State(state): axum::extract::State<AppState>,
              mut req: Request,
              next: axum::middleware::Next| async move {
            one_cookie_header(req.headers_mut());
            if !subdir.is_empty() {
                let path = req.uri().path();

                // `/blog` → `/blog/`: without the trailing slash a browser
                // resolves the page's relative links against the parent directory
                if path == subdir {
                    return axum::response::Redirect::permanent(&format!("{subdir}/")).into_response();
                }

                if let Some(rest) = path.strip_prefix(subdir).filter(|r| r.starts_with('/')) {
                    let mut parts = req.uri().clone().into_parts();
                    let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
                    if let Ok(pq) = format!("{rest}{query}").parse::<PathAndQuery>() {
                        parts.path_and_query = Some(pq);
                        if let Ok(uri) = Uri::from_parts(parts) {
                            *req.uri_mut() = uri;
                        }
                    }
                }
            }
            admin_address::route(&state, req, next).await
        },
    )
    .layer(app)
}

/// HTTP/2 lets a browser send each cookie as a header of its own, and asks
/// that they be joined before anything written for HTTP/1 reads them (RFC 9113
/// §8.2.3). Half of this app reads the first `Cookie` header and half reads
/// them all; joined, the page cache, the login checks and the pages agree on
/// who is asking.
fn one_cookie_header(headers: &mut axum::http::HeaderMap) {
    use axum::http::header::COOKIE;
    if headers.get_all(COOKIE).iter().nth(1).is_none() {
        return;
    }
    let joined = headers.get_all(COOKIE).iter().map(|v| v.as_bytes()).collect::<Vec<_>>().join(&b"; "[..]);
    headers.remove(COOKIE);
    if let Ok(value) = axum::http::HeaderValue::from_bytes(&joined) {
        headers.insert(COOKIE, value);
    }
}

fn build_app(state: AppState) -> axum::Router {
    let site = vuuut_front::site_router(state.clone());

    // /vuuut/api/content/* (+ legacy /vN/ prefixes tolerated like Ghost)
    let api = axum::Router::new()
        .nest("/content", vuuut_api::content::content_router(state.clone()))
        .nest(
            "/admin",
            vuuut_api::admin::admin_router()
                .merge(vuuut_api::admin::comments::admin_comments_router())
                .merge(vuuut_api::automations::automations_router())
                // Retrying an email means rendering and sending it again, which
                // lives in the admin crate; the rest of the emails family is in
                // `vuuut-api`. Merged here so the whole family shares a prefix.
                .merge(vuuut_admin_ui::email_retry_router())
                // Import, export, themes and the settings files: the operations
                // the admin already performs, as the REST a client can reach.
                .merge(vuuut_admin_ui::rest::router())
                .merge(
                    axum::Router::new()
                        .nest("/images", vuuut_api::images::images_router())
                        .nest("/media", vuuut_api::images::media_router())
                        .nest("/files", vuuut_api::images::files_router())
                        // the editor's bookmark and embed cards resolve URLs here
                        .merge(vuuut_api::oembed::oembed_router()),
                ),
        )
        // An integration key that names no staff user resolves to the owner,
        // so the role hierarchy cannot distinguish it from one. Ghost gives
        // integrations a permission matrix of their own; this applies it.
        .layer(axum::middleware::from_fn_with_state(state.clone(), vuuut_api::integration_permissions::enforce))
        .layer(axum::middleware::from_fn_with_state(state.clone(), vuuut_api::firewall::api_guard))
        .with_state(state.clone());

    // The invisible iframe the comments widget talks to when a moderator is
    // signed in. It lives under /vuuut because that is where the admin
    // session cookie is scoped — the whole point is that it can reach the
    // Admin API with credentials, which a script on the site origin cannot.
    let auth_frame = axum::Router::new()
        .route("/auth-frame/", axum::routing::get(vuuut_api::admin::comments::auth_frame))
        .route("/auth-frame", axum::routing::get(vuuut_api::admin::comments::auth_frame))
        .route("/auth-frame/admin-auth.min.js", axum::routing::get(vuuut_api::admin::comments::auth_frame_script))
        .with_state(state.clone());

    // Older Ghost SDKs use versioned URLs instead of Accept-Version.
    let mut compatible_api = api.clone();
    for prefix in ["/v2", "/v3", "/v4", "/v5", "/v6"] {
        compatible_api = compatible_api.nest(prefix, api.clone());
    }
    let backend = axum::Router::new().nest("/api", compatible_api).merge(auth_frame);

    // built-in admin UI at /vuuut
    let admin_ui = vuuut_admin_ui::admin_ui_router(state.clone()).with_state(state.clone());

    // /members/* — Portal's backend. Merged (not nested) at the site root,
    // since Portal builds these URLs from the site origin and carries the
    // /members prefix itself.
    // Endpoints a stranger or another site has to be able to reach: the
    // webmention receiver, the recommendations file other Ghost sites read,
    // the public half of the signing key, and a member's entitlement token.
    let open_endpoints = vuuut_api::mentions::public_router()
        .merge(vuuut_api::identity::public_router())
        .merge(vuuut_api::automations::tracking::public_router())
        .layer(axum::middleware::from_fn_with_state(state.clone(), vuuut_api::firewall::members_guard))
        .with_state(state.clone());

    let members = vuuut_api::members::members_router()
        // `/members/api/comments/*` — where the CDN-hosted comments widget
        // is hardcoded to look, so it is merged at the site root alongside
        // the rest of the members API rather than nested.
        .merge(vuuut_api::comments::comments_router())
        .merge(vuuut_api::payments::router())
        // A write that rides a member's login must come from this site.
        .layer(axum::middleware::from_fn_with_state(state.clone(), vuuut_api::members::member_same_origin_guard))
        .layer(axum::middleware::from_fn_with_state(state.clone(), vuuut_api::firewall::members_guard))
        .with_state(state.clone());

    // `nest` binds the admin UI's own `/` route at `/vuuut` but not at
    // `/vuuut/`, so the canonical admin URL would otherwise fall through to
    // the site's `/{*path}` catch-all and bounce back to itself.
    let admin_root = vuuut_admin_ui::admin_root_router().with_state(state.clone());

    // Every state-changing request that rides a staff login must come from
    // this site's own pages: the session cookie is SameSite=Lax, which other
    // tenants on a shared parent domain can still send.
    let admin_backend = backend
        .merge(admin_ui)
        // Where a sign-in link from a hosting panel lands.
        .merge(vuuut_api::platform::login_router().with_state(state.clone()))
        .layer(axum::middleware::from_fn_with_state(state.clone(), vuuut_admin_ui::demo_site::guard))
        .layer(axum::middleware::from_fn_with_state(state.clone(), vuuut_api::admin::same_origin_guard));
    // Answers only to a hosting platform holding this site's secret.
    let platform = vuuut_api::platform::router().with_state(state.clone());
    site.nest("/vuuut", admin_backend)
        .merge(admin_root)
        .merge(members)
        .merge(open_endpoints)
        .merge(platform)
        .layer(axum::middleware::from_fn_with_state(state.clone(), vuuut_admin_ui::demo_site::public_guard))
}

#[cfg(test)]
mod cookie_tests {
    use axum::http::{header::COOKIE, HeaderMap};

    #[test]
    fn cookies_sent_apart_are_read_together() {
        let mut headers = HeaderMap::new();
        headers.append(COOKIE, "a=1".parse().unwrap());
        super::one_cookie_header(&mut headers);
        assert_eq!(headers.get(COOKIE).unwrap(), "a=1");
        headers.append(COOKIE, "vuuut-members-ssr=x".parse().unwrap());
        super::one_cookie_header(&mut headers);
        assert_eq!(headers.get_all(COOKIE).iter().count(), 1);
        assert_eq!(headers.get(COOKIE).unwrap(), "a=1; vuuut-members-ssr=x");
    }
}

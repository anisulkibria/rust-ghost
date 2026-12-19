-- The sqlite migrations 0001-0105, as they were before the phase 3 squash
-- (docs/table-consolidation.md). vuuut_db::pool replays the ones an older
-- database lacks, then moves its ledger to the squashed files.
-- Each migration follows a marker line giving its version, name and exact
-- length in bytes. Do not edit: the bytes are what sqlx checksums.

-- legacy: 0001 init 21657
-- Ghost-rust initial schema.
-- Column names/types mirror Ghost's server/data/schema/schema.js so that a
-- real Ghost SQLite database can be imported via INSERT INTO ... SELECT.
-- PKs are app-generated 24-hex ObjectIds; booleans are 0/1; dates are
-- TEXT 'YYYY-MM-DD HH:mm:ss' UTC.

CREATE TABLE IF NOT EXISTS posts (
    id TEXT PRIMARY KEY NOT NULL,
    uuid TEXT(36),
    title TEXT,
    slug TEXT NOT NULL,
    mobiledoc TEXT,
    lexical TEXT,
    html TEXT,
    comment_id TEXT(50),
    plaintext TEXT,
    feature_image TEXT(2000),
    featured INTEGER NOT NULL DEFAULT 0,
    type TEXT(50) NOT NULL DEFAULT 'post',
    status TEXT(50) NOT NULL DEFAULT 'draft',
    locale TEXT(6),
    visibility TEXT(50) NOT NULL DEFAULT 'public',
    email_recipient_filter TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT,
    published_at TEXT,
    published_by TEXT(24),
    custom_excerpt TEXT(2000),
    auto_excerpt TEXT(500),
    reading_time INTEGER UNSIGNED,
    codeinjection_head TEXT,
    codeinjection_foot TEXT,
    custom_template TEXT(100),
    canonical_url TEXT(2000),
    newsletter_id TEXT(24) REFERENCES newsletters(id),
    show_title_and_feature_image INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX IF NOT EXISTS posts_uuid_idx ON posts (uuid);
CREATE INDEX IF NOT EXISTS posts_published_at_idx ON posts (published_at);
CREATE INDEX IF NOT EXISTS posts_updated_at_idx ON posts (updated_at);
CREATE INDEX IF NOT EXISTS posts_type_status_idx ON posts (type, status, updated_at);
CREATE UNIQUE INDEX IF NOT EXISTS posts_slug_type_unique ON posts (slug, type);

CREATE TABLE IF NOT EXISTS posts_meta (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL UNIQUE REFERENCES posts(id) ON DELETE CASCADE,
    og_image TEXT(2000),
    og_title TEXT(300),
    og_description TEXT(500),
    twitter_image TEXT(2000),
    twitter_title TEXT(300),
    twitter_description TEXT(500),
    meta_title TEXT(300),
    meta_description TEXT(500),
    email_subject TEXT(300),
    email_only INTEGER NOT NULL DEFAULT 0,
    email_preview TEXT(300),
    frontmatter TEXT,
    feature_image_alt TEXT(2000),
    feature_image_caption TEXT
);

CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(191) NOT NULL,
    slug TEXT(191) NOT NULL UNIQUE,
    password TEXT(60) NOT NULL,
    email TEXT(191) NOT NULL UNIQUE,
    profile_image TEXT(2000),
    cover_image TEXT(2000),
    bio TEXT(2000),
    website TEXT(2000),
    location TEXT(150),
    facebook TEXT(2000),
    twitter TEXT(2000),
    threads TEXT(191),
    bluesky TEXT(191),
    mastodon TEXT(191),
    tiktok TEXT(191),
    youtube TEXT(191),
    instagram TEXT(191),
    linkedin TEXT(191),
    accessibility TEXT,
    status TEXT(50) NOT NULL DEFAULT 'active',
    locale TEXT(6),
    visibility TEXT(50) NOT NULL DEFAULT 'public',
    meta_title TEXT(300),
    meta_description TEXT(500),
    tour TEXT,
    last_seen TEXT,
    comment_notifications INTEGER NOT NULL DEFAULT 1,
    free_member_signup_notification INTEGER NOT NULL DEFAULT 1,
    paid_subscription_started_notification INTEGER NOT NULL DEFAULT 1,
    paid_subscription_canceled_notification INTEGER NOT NULL DEFAULT 0,
    mention_notifications INTEGER NOT NULL DEFAULT 1,
    recommendation_notifications INTEGER NOT NULL DEFAULT 1,
    milestone_notifications INTEGER NOT NULL DEFAULT 1,
    donation_notifications INTEGER NOT NULL DEFAULT 1,
    gift_subscription_notifications INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS tags (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(191) NOT NULL,
    slug TEXT(191) NOT NULL UNIQUE,
    description TEXT(500),
    feature_image TEXT(2000),
    parent_id TEXT(24),
    visibility TEXT(50) NOT NULL DEFAULT 'public',
    og_image TEXT(2000),
    og_title TEXT(300),
    og_description TEXT(500),
    twitter_image TEXT(2000),
    twitter_title TEXT(300),
    twitter_description TEXT(500),
    meta_title TEXT(300),
    meta_description TEXT(500),
    codeinjection_head TEXT,
    codeinjection_foot TEXT,
    canonical_url TEXT(2000),
    accent_color TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS posts_tags (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    tag_id TEXT(24) NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS posts_tags_post_id_tag_id_idx ON posts_tags (post_id, tag_id);

CREATE TABLE IF NOT EXISTS posts_authors (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    author_id TEXT(24) NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS posts_authors_post_id_author_id_idx ON posts_authors (post_id, author_id);

CREATE TABLE IF NOT EXISTS roles (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(50) NOT NULL UNIQUE,
    description TEXT(2000),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS roles_users (
    id TEXT PRIMARY KEY NOT NULL,
    role_id TEXT(24) NOT NULL,
    user_id TEXT(24) NOT NULL
);

CREATE TABLE IF NOT EXISTS permissions (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(50) NOT NULL UNIQUE,
    object_type TEXT(50) NOT NULL,
    action_type TEXT(50) NOT NULL,
    object_id TEXT(24),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS permissions_users (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT(24) NOT NULL,
    permission_id TEXT(24) NOT NULL
);

CREATE TABLE IF NOT EXISTS permissions_roles (
    id TEXT PRIMARY KEY NOT NULL,
    role_id TEXT(24) NOT NULL,
    permission_id TEXT(24) NOT NULL
);

CREATE TABLE IF NOT EXISTS settings (
    id TEXT PRIMARY KEY NOT NULL,
    `group` TEXT(50) NOT NULL DEFAULT 'core',
    key TEXT(50) NOT NULL UNIQUE,
    value TEXT,
    type TEXT(50) NOT NULL DEFAULT 'string',
    flags TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS sessions (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT(32) NOT NULL UNIQUE,
    user_id TEXT(24) NOT NULL,
    session_data TEXT(2000) NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS integrations (
    id TEXT PRIMARY KEY NOT NULL,
    type TEXT(50) NOT NULL DEFAULT 'custom',
    name TEXT(191) NOT NULL,
    slug TEXT(191) NOT NULL UNIQUE,
    icon_image TEXT(2000),
    description TEXT(2000),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS webhooks (
    id TEXT PRIMARY KEY NOT NULL,
    event TEXT(50) NOT NULL,
    target_url TEXT(2000) NOT NULL,
    name TEXT(191),
    secret TEXT(191),
    api_version TEXT(50) NOT NULL DEFAULT 'v2',
    integration_id TEXT(24) NOT NULL REFERENCES integrations(id) ON DELETE CASCADE,
    last_triggered_at TEXT,
    last_triggered_status TEXT(50),
    last_triggered_error TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS api_keys (
    id TEXT PRIMARY KEY NOT NULL,
    type TEXT(50) NOT NULL,
    secret TEXT(191) NOT NULL UNIQUE,
    role_id TEXT(24),
    integration_id TEXT(24) REFERENCES integrations(id) ON DELETE CASCADE,
    user_id TEXT(24),
    last_seen_at TEXT,
    last_seen_version TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS actions (
    id TEXT PRIMARY KEY NOT NULL,
    resource_id TEXT(24),
    resource_type TEXT(50) NOT NULL,
    actor_id TEXT(24) NOT NULL,
    actor_type TEXT(50) NOT NULL,
    event TEXT(50) NOT NULL,
    context TEXT,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS actions_resource_idx ON actions (resource_type, resource_id);

CREATE TABLE IF NOT EXISTS invites (
    id TEXT PRIMARY KEY NOT NULL,
    role_id TEXT(24) NOT NULL,
    token TEXT(191) NOT NULL UNIQUE,
    expires BIGINT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS brute (
    key TEXT(191) PRIMARY KEY NOT NULL,
    firstRequest BIGINT,
    lastRequest BIGINT,
    lifetime BIGINT,
    count INTEGER
);

CREATE TABLE IF NOT EXISTS tokens (
    id TEXT PRIMARY KEY NOT NULL,
    token TEXT(64) NOT NULL,
    uuid TEXT(36) UNIQUE,
    data TEXT(2000),
    created_at TEXT NOT NULL,
    updated_at TEXT,
    first_used_at TEXT,
    used_count INTEGER UNSIGNED NOT NULL DEFAULT 0,
    otc_used_count INTEGER UNSIGNED NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS tokens_token_idx ON tokens (token);

CREATE TABLE IF NOT EXISTS snippets (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(191) NOT NULL UNIQUE,
    mobiledoc TEXT NOT NULL,
    lexical TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS custom_theme_settings (
    id TEXT PRIMARY KEY NOT NULL,
    theme TEXT(191) NOT NULL,
    key TEXT(191) NOT NULL,
    value TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS custom_theme_settings_theme_key_unique ON custom_theme_settings (theme, key);

-- ---------------------------------------------------------------------------
-- Deferred-phase tables (members/newsletters/emails/comments/offers/tiers).
-- Schema-only so future phases and Ghost DB imports have somewhere to land.
-- ---------------------------------------------------------------------------

CREATE TABLE IF NOT EXISTS members (
    id TEXT PRIMARY KEY NOT NULL,
    uuid TEXT(36) UNIQUE,
    transient_id TEXT(191) NOT NULL UNIQUE,
    email TEXT(191) NOT NULL UNIQUE,
    status TEXT(50) NOT NULL DEFAULT 'free',
    name TEXT(191),
    expertise TEXT(50),
    note TEXT(2000),
    geolocation TEXT(2000),
    enable_comment_notifications INTEGER NOT NULL DEFAULT 1,
    enable_updates_and_announcements INTEGER,
    email_count INTEGER UNSIGNED NOT NULL DEFAULT 0,
    email_opened_count INTEGER UNSIGNED NOT NULL DEFAULT 0,
    email_open_rate INTEGER UNSIGNED,
    email_disabled INTEGER NOT NULL DEFAULT 0,
    last_seen_at TEXT,
    last_commented_at TEXT,
    commenting TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE INDEX IF NOT EXISTS members_created_at_idx ON members (created_at, id);
CREATE INDEX IF NOT EXISTS members_email_disabled_idx ON members (email_disabled);

CREATE TABLE IF NOT EXISTS products (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(191) NOT NULL,
    slug TEXT(191) NOT NULL UNIQUE,
    active INTEGER NOT NULL DEFAULT 1,
    welcome_page_url TEXT(2000),
    visibility TEXT(50) NOT NULL DEFAULT 'none',
    trial_days INTEGER UNSIGNED NOT NULL DEFAULT 0,
    description TEXT(191),
    type TEXT(50) NOT NULL DEFAULT 'paid',
    currency TEXT(50),
    monthly_price INTEGER UNSIGNED,
    yearly_price INTEGER UNSIGNED,
    monthly_price_id TEXT(24),
    yearly_price_id TEXT(24),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS members_products (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    product_id TEXT(24) NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0,
    expiry_at TEXT
);

CREATE TABLE IF NOT EXISTS posts_products (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    product_id TEXT(24) NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS benefits (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(191) NOT NULL,
    slug TEXT(191) NOT NULL UNIQUE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS products_benefits (
    id TEXT PRIMARY KEY NOT NULL,
    product_id TEXT(24) NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    benefit_id TEXT(24) NOT NULL REFERENCES benefits(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS offers (
    id TEXT PRIMARY KEY NOT NULL,
    active INTEGER NOT NULL DEFAULT 0,
    name TEXT(191) NOT NULL UNIQUE,
    code TEXT(191) NOT NULL UNIQUE,
    product_id TEXT(24) NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    stripe_coupon_id TEXT(255) UNIQUE,
    interval TEXT(50),
    currency TEXT(50),
    discount_type TEXT(50),
    discount_amount INTEGER,
    duration TEXT(50),
    duration_in_months INTEGER,
    portal_title TEXT(191),
    portal_description TEXT(2000),
    redemption_type TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS newsletters (
    id TEXT PRIMARY KEY NOT NULL,
    uuid TEXT(36),
    name TEXT(191) NOT NULL UNIQUE,
    description TEXT(2000),
    feedback_enabled INTEGER NOT NULL DEFAULT 0,
    slug TEXT(191) NOT NULL UNIQUE,
    sender_name TEXT(191),
    sender_email TEXT(191),
    sender_reply_to TEXT(191) NOT NULL DEFAULT 'newsletter',
    status TEXT(50) NOT NULL DEFAULT 'active',
    visibility TEXT(50) NOT NULL DEFAULT 'members',
    subscribe_on_signup INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0,
    header_image TEXT(2000),
    show_header_icon INTEGER NOT NULL DEFAULT 1,
    show_header_title INTEGER NOT NULL DEFAULT 1,
    show_excerpt INTEGER NOT NULL DEFAULT 0,
    show_feature_image INTEGER NOT NULL DEFAULT 1,
    footer_content TEXT,
    show_badge INTEGER NOT NULL DEFAULT 1,
    show_header_name INTEGER NOT NULL DEFAULT 1,
    show_post_title_section INTEGER NOT NULL DEFAULT 1,
    show_comment_cta INTEGER NOT NULL DEFAULT 1,
    show_subscription_details INTEGER NOT NULL DEFAULT 0,
    show_latest_posts INTEGER NOT NULL DEFAULT 0,
    show_share_button INTEGER NOT NULL DEFAULT 0,
    background_color TEXT(50) NOT NULL DEFAULT 'light',
    post_title_color TEXT(50),
    header_background_color TEXT(50) NOT NULL DEFAULT 'transparent',
    section_title_color TEXT(50),
    divider_color TEXT(50),
    button_color TEXT(50) DEFAULT 'accent',
    link_color TEXT(50) DEFAULT 'accent',
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS members_newsletters (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    newsletter_id TEXT(24) NOT NULL REFERENCES newsletters(id) ON DELETE CASCADE,
    status TEXT(50) NOT NULL DEFAULT 'confirmed'
);

CREATE TABLE IF NOT EXISTS emails (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL UNIQUE,
    status TEXT(50) NOT NULL DEFAULT 'pending',
    recipient_filter TEXT,
    error TEXT(2000),
    error_data TEXT,
    email_count INTEGER UNSIGNED NOT NULL DEFAULT 0,
    delivered_count INTEGER UNSIGNED NOT NULL DEFAULT 0,
    opened_count INTEGER UNSIGNED NOT NULL DEFAULT 0,
    failed_count INTEGER UNSIGNED NOT NULL DEFAULT 0,
    subject TEXT(300),
    `from` TEXT(2000),
    reply_to TEXT(2000),
    html TEXT,
    plaintext TEXT,
    source TEXT,
    track_opens INTEGER NOT NULL DEFAULT 0,
    track_clicks INTEGER NOT NULL DEFAULT 0,
    feedback_enabled INTEGER NOT NULL DEFAULT 0,
    submitted_at TEXT,
    newsletter_id TEXT(24) REFERENCES newsletters(id),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS email_batches (
    id TEXT PRIMARY KEY NOT NULL,
    email_id TEXT(24) NOT NULL REFERENCES emails(id) ON DELETE CASCADE,
    provider_id TEXT(191),
    status TEXT(50) NOT NULL DEFAULT 'submitted',
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS email_recipients (
    id TEXT PRIMARY KEY NOT NULL,
    email_id TEXT(24) NOT NULL REFERENCES emails(id) ON DELETE CASCADE,
    member_id TEXT(24),
    batch_id TEXT(24),
    status TEXT(50) NOT NULL DEFAULT 'pending',
    delivered_at TEXT,
    opened_at TEXT,
    failed_at TEXT,
    error_code INTEGER,
    error TEXT(2000),
    email_address TEXT(191),
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE INDEX IF NOT EXISTS email_recipients_email_member_idx ON email_recipients (email_id, member_id);

CREATE TABLE IF NOT EXISTS email_recipient_failures (
    id TEXT PRIMARY KEY NOT NULL,
    email_id TEXT(24) NOT NULL REFERENCES emails(id) ON DELETE CASCADE,
    email_recipient_id TEXT(24),
    member_id TEXT(24),
    message TEXT(2000),
    failed_at TEXT
);

CREATE TABLE IF NOT EXISTS comments (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    member_id TEXT(24) REFERENCES members(id) ON DELETE SET NULL,
    parent_id TEXT(24) REFERENCES comments(id) ON DELETE CASCADE,
    in_reply_to_id TEXT(24) REFERENCES comments(id) ON DELETE SET NULL,
    status TEXT(50) NOT NULL DEFAULT 'published',
    html TEXT,
    edited_at TEXT,
    pinned_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS comments_post_id_idx ON comments (post_id, status);

CREATE TABLE IF NOT EXISTS comment_likes (
    id TEXT PRIMARY KEY NOT NULL,
    comment_id TEXT(24) NOT NULL REFERENCES comments(id) ON DELETE CASCADE,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS comment_likes_unique ON comment_likes (comment_id, member_id);

CREATE TABLE IF NOT EXISTS comment_reports (
    id TEXT PRIMARY KEY NOT NULL,
    comment_id TEXT(24) NOT NULL REFERENCES comments(id) ON DELETE CASCADE,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS comment_reports_unique ON comment_reports (comment_id, member_id);

CREATE TABLE IF NOT EXISTS labels (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(191) NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS labels_name_unique ON labels (name);

CREATE TABLE IF NOT EXISTS members_labels (
    id TEXT PRIMARY KEY NOT NULL,
    label_id TEXT(24) NOT NULL REFERENCES labels(id) ON DELETE CASCADE,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX IF NOT EXISTS members_labels_unique ON members_labels (member_id, label_id);

CREATE TABLE IF NOT EXISTS mobiledoc_revisions (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL,
    mobiledoc TEXT,
    created_at_ts BIGINT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS mobiledoc_revisions_post_idx ON mobiledoc_revisions (post_id);

CREATE TABLE IF NOT EXISTS post_revisions (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL,
    lexical TEXT,
    created_at_ts BIGINT NOT NULL,
    created_at TEXT NOT NULL,
    author_id TEXT(24) REFERENCES users(id),
    reason TEXT(50),
    feature_image TEXT(2000),
    feature_image_caption TEXT
);
CREATE INDEX IF NOT EXISTS post_revisions_post_idx ON post_revisions (post_id);

CREATE TABLE IF NOT EXISTS milestones (
    id TEXT PRIMARY KEY NOT NULL,
    type TEXT(50) NOT NULL,
    value TEXT(191) NOT NULL,
    unit TEXT(50) NOT NULL,
    reached_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS recommendations (
    id TEXT PRIMARY KEY NOT NULL,
    url TEXT(2000) NOT NULL,
    title TEXT(191) NOT NULL,
    description TEXT(2000),
    one_click_subscribe INTEGER NOT NULL DEFAULT 0,
    featured INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS recommendation_click_events (
    id TEXT PRIMARY KEY NOT NULL,
    recommendation_id TEXT(24) NOT NULL REFERENCES recommendations(id) ON DELETE CASCADE,
    member_id TEXT(24),
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS recommendation_subscribe_events (
    id TEXT PRIMARY KEY NOT NULL,
    recommendation_id TEXT(24) NOT NULL REFERENCES recommendations(id) ON DELETE CASCADE,
    member_id TEXT(24),
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS members_created_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL,
    source TEXT(50) NOT NULL DEFAULT 'admin',
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS members_created_events_idx ON members_created_events (member_id, source);

CREATE TABLE IF NOT EXISTS members_stripe_customers (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    customer_id TEXT(191) NOT NULL UNIQUE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS subscriptions (
    id TEXT PRIMARY KEY NOT NULL,
    customer_id TEXT(191) NOT NULL,
    subscription_id TEXT(191) NOT NULL UNIQUE,
    status TEXT(50),
    cancel_at_period_end INTEGER,
    current_period_end TEXT,
    start_date TEXT,
    default_payment_card_last4 TEXT(4),
    stripe_price_id TEXT(255),
    plan_id TEXT(24) REFERENCES products(id),
    plan_interval TEXT(50),
    plan_currency TEXT(50),
    plan_nickname TEXT(50),
    plan_amount INTEGER,
    mrr REAL,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS stripe_products (
    id TEXT PRIMARY KEY NOT NULL,
    stripe_product_id TEXT(255) NOT NULL UNIQUE,
    product_id TEXT(24) NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE IF NOT EXISTS stripe_prices (
    id TEXT PRIMARY KEY NOT NULL,
    stripe_price_id TEXT(255) NOT NULL UNIQUE,
    stripe_product_id TEXT(255) NOT NULL,
    active INTEGER NOT NULL DEFAULT 1,
    nickname TEXT(50),
    amount INTEGER,
    currency TEXT(50),
    interval TEXT(50),
    type TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

-- legacy: 0002 analytics 3015
-- Web analytics: page views, their attribution columns, and the Tinybird sync log.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- page_views  (was 0003_page_views.sql)
-- ============================================================================

-- Lightweight page-view analytics (this port's take on Ghost's web analytics).
-- One row per HTML page view; `viewer` is the anonymous cookie id used to
-- approximate unique visitors. Gated on the `web_analytics` setting.
CREATE TABLE IF NOT EXISTS page_views (
    id TEXT PRIMARY KEY NOT NULL,
    path TEXT(2000) NOT NULL,
    viewer TEXT(64) NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS page_views_created_at_idx ON page_views (created_at);
CREATE INDEX IF NOT EXISTS page_views_viewer_idx ON page_views (viewer);

-- ============================================================================
-- page_view_attribution  (was 0011_page_view_attribution.sql)
-- ============================================================================

-- Page views gain the two dimensions Ghost's native analytics breaks traffic
-- down by: where the visit came from, and which audience it belongs to.
--
-- `referrer` holds the referring host, already reduced to a source
-- ("google.com", "t.co") rather than a full URL — the admin never needs the
-- path, and keeping it out means no query strings land in the table.
-- NULL means the visit arrived with no referrer, which reads as Direct.
--
-- `audience` is 'public', 'free' or 'paid' as of the moment of the view, so a
-- member upgrading later does not rewrite their own history.
ALTER TABLE page_views ADD COLUMN referrer TEXT(191);
ALTER TABLE page_views ADD COLUMN audience TEXT(20) NOT NULL DEFAULT 'public';

CREATE INDEX IF NOT EXISTS page_views_referrer_idx ON page_views (referrer);

-- ============================================================================
-- tinybird_syncs  (was 0033_tinybird_syncs.sql)
-- ============================================================================

-- Where the Tinybird sync got to, per table.
--
-- The sync is incremental and resumable: each run picks up from the last row
-- it confirmed delivered rather than re-reading the table. The cursor is a
-- pair because `updated_at` alone is not unique — two rows written in the
-- same second would make the watermark either skip one or resend it forever,
-- so the row id breaks the tie.
--
-- Matches Ghost's `tinybird_syncs` (`core/server/data/schema/schema.js`) so a
-- database moved between the two carries its position with it.
CREATE TABLE IF NOT EXISTS tinybird_syncs (
    id TEXT PRIMARY KEY NOT NULL,
    table_name TEXT(191) NOT NULL UNIQUE,
    last_synced_updated_at TEXT NOT NULL,
    last_synced_id TEXT(24) NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

-- legacy: 0003 publishing 10818
-- Site and publishing: the editor's markdown source, staff invites, the site name,
-- publishing workflows, gift links, recommendations, exports and integration roles.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- editor_markdown  (was 0002_editor_markdown.sql)
-- ============================================================================

-- Markdown source for posts authored in the built-in editor (round-trip).
-- Ghost itself stores editor state in mobiledoc/lexical; ghost-rust's admin
-- editor is markdown-first so it keeps the source here. Extra columns don't
-- affect INSERT INTO ... SELECT imports from a real Ghost database.
ALTER TABLE posts ADD COLUMN markdown TEXT;

-- ============================================================================
-- invites_email_status  (was 0006_invites_email_status.sql)
-- ============================================================================

-- Staff invites need an email and a status.
--
-- The initial schema carried only `role_id`, `token` and `expires`, which is
-- enough to *redeem* an invite but not to show one: Settings → Staff lists
-- pending invitations by address, and resending one has to know where to send
-- it. Ghost's own `invites` table has both columns (status is
-- 'pending' | 'sent'), so this brings the table in line.
--
-- SQLite's ALTER TABLE ADD COLUMN cannot add a UNIQUE column, so uniqueness
-- on email is enforced by a separate index — which is what we want anyway:
-- one outstanding invite per address.
ALTER TABLE invites ADD COLUMN email TEXT(191) NOT NULL DEFAULT '';
ALTER TABLE invites ADD COLUMN status TEXT(50) NOT NULL DEFAULT 'pending';

CREATE UNIQUE INDEX IF NOT EXISTS invites_email_unique ON invites (email);

-- ============================================================================
-- site_name  (was 0018_site_name.sql)
-- ============================================================================

-- Keep the short publication name separate from its title. A blank name
-- falls back to the current title in themes and the admin UI.
INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'site', 'name', '', 'string', datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM settings WHERE key = 'name');

-- ============================================================================
-- publishing_workflows  (was 0019_publishing_workflows.sql)
-- ============================================================================

-- Persistent workflows shared by the admin UI, public endpoints and APIs.
ALTER TABLE post_revisions ADD COLUMN snapshot TEXT;
CREATE TABLE email_suppressions (
    email TEXT PRIMARY KEY COLLATE NOCASE,
    reason TEXT NOT NULL,
    provider TEXT NOT NULL DEFAULT 'local',
    created_at TEXT NOT NULL
);
CREATE TABLE email_delivery_events (
    id TEXT PRIMARY KEY,
    event_type TEXT NOT NULL,
    email TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE TABLE newsletter_links (
    id TEXT PRIMARY KEY,
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    from_url TEXT NOT NULL,
    to_url TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE(post_id, from_url)
);
CREATE TABLE newsletter_clicks (
    id TEXT PRIMARY KEY,
    link_id TEXT NOT NULL REFERENCES newsletter_links(id) ON DELETE CASCADE,
    member_uuid TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX newsletter_clicks_link ON newsletter_clicks(link_id, created_at);
CREATE TABLE saved_views (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    resource TEXT NOT NULL,
    name TEXT NOT NULL,
    filter TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE(user_id, resource, name)
);
CREATE TABLE article_gift_links (
    id TEXT PRIMARY KEY,
    post_id TEXT NOT NULL UNIQUE REFERENCES posts(id) ON DELETE CASCADE,
    token_hash TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL
);
CREATE TABLE staff_password_resets (
    token_hash TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE TABLE scheduled_gift_deliveries (
    token TEXT PRIMARY KEY,
    deliver_at TEXT NOT NULL,
    sent_at TEXT,
    attempts INTEGER NOT NULL DEFAULT 0,
    last_error TEXT
);
ALTER TABLE labels ADD COLUMN slug TEXT;
UPDATE labels SET slug=lower(replace(name,' ','-')) WHERE slug IS NULL;
CREATE TRIGGER labels_slug_on_insert AFTER INSERT ON labels WHEN NEW.slug IS NULL
BEGIN UPDATE labels SET slug=lower(replace(NEW.name,' ','-')) WHERE id=NEW.id; END;
ALTER TABLE page_views ADD COLUMN device TEXT NOT NULL DEFAULT 'unknown';
ALTER TABLE page_views ADD COLUMN browser TEXT NOT NULL DEFAULT 'unknown';
CREATE INDEX page_views_realtime ON page_views(created_at,viewer);
ALTER TABLE scheduled_gift_deliveries ADD COLUMN last_attempt_at TEXT;
ALTER TABLE posts ADD COLUMN newsletter_audience_filter TEXT;
ALTER TABLE posts ADD COLUMN newsletter_include_preview INTEGER NOT NULL DEFAULT 0;
ALTER TABLE members_products ADD COLUMN subscription_id TEXT;
CREATE INDEX members_products_subscription ON members_products(subscription_id);
-- Existing recurring grants can be attributed where their price mapping is known.
UPDATE members_products SET subscription_id=(
    SELECT s.subscription_id FROM subscriptions s
    JOIN members_stripe_customers c ON c.customer_id=s.customer_id
    JOIN products p ON p.id=members_products.product_id
    WHERE c.member_id=members_products.member_id AND s.status IN ('active','trialing')
      AND (p.monthly_price_id=s.stripe_price_id OR p.yearly_price_id=s.stripe_price_id)
    ORDER BY s.created_at DESC LIMIT 1
) WHERE expiry_at IS NULL;
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at)
VALUES (lower(hex(randomblob(12))),'email','mailgun_webhook_signing_key','','string',datetime('now'),datetime('now'));

-- ============================================================================
-- article_gift_history  (was 0030_article_gift_history.sql)
-- ============================================================================

-- The live association is separate from historical tokens, as in Ghost 6.73.
-- Legacy hashed links remain valid until their post's next reset/revocation.
CREATE TABLE gift_links (
    token TEXT NOT NULL PRIMARY KEY,
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE INDEX gift_links_post_id ON gift_links(post_id);
CREATE TABLE post_gift_links (
    post_id TEXT NOT NULL UNIQUE REFERENCES posts(id) ON DELETE CASCADE,
    gift_link_token TEXT NOT NULL PRIMARY KEY REFERENCES gift_links(token) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

-- ============================================================================
-- recommendation_metadata  (was 0031_recommendation_metadata.sql)
-- ============================================================================

-- Recommendation display metadata.
--
-- `POST /recommendations/check` already reads a candidate publication's
-- favicon, social image and excerpt out of its HTML, but there was nowhere to
-- keep them, so every saved recommendation rendered as a bare title and link.
-- Ghost stores all three on the row (`core/server/data/schema/schema.js`,
-- `recommendations`) and its theme helper and Portal list both read them.
ALTER TABLE recommendations ADD COLUMN excerpt TEXT(2000);
ALTER TABLE recommendations ADD COLUMN featured_image TEXT(2000);
ALTER TABLE recommendations ADD COLUMN favicon TEXT(2000);

-- ============================================================================
-- export_requests  (was 0032_export_requests.sql)
-- ============================================================================

-- Asynchronous site exports.
--
-- `POST /exports` answers 202 and builds the archive afterwards, because a
-- full export with media in it can take minutes and run to gigabytes — long
-- past any sensible request timeout, and far too large to hold in memory
-- while a browser waits. The row is how a caller finds the finished file, and
-- how the requester is told where to collect it.
CREATE TABLE IF NOT EXISTS export_requests (
    id TEXT PRIMARY KEY NOT NULL,
    -- The component map as submitted, e.g. {"content":true,"media":false}.
    components TEXT NOT NULL,
    requested_by TEXT(24) REFERENCES users(id) ON DELETE SET NULL,
    -- pending | running | finished | failed
    status TEXT(50) NOT NULL DEFAULT 'pending',
    -- Name of the archive under content/exports/, once there is one.
    filename TEXT(191),
    size_bytes BIGINT,
    error TEXT(2000),
    created_at TEXT NOT NULL,
    started_at TEXT,
    finished_at TEXT
);

CREATE INDEX IF NOT EXISTS export_requests_status_index ON export_requests (status);
CREATE INDEX IF NOT EXISTS export_requests_requested_by_index ON export_requests (requested_by);

-- ============================================================================
-- internal_integration_roles  (was 0034_internal_integration_roles.sql)
-- ============================================================================

-- Least privilege for the two internal integrations.
--
-- Both were seeded with the broad "Admin Integration" role, which grants
-- almost everything: posts, members, settings, themes, users, webhooks. The
-- scheduler needs to publish a post. The backup needs to read and export.
-- Neither needs the rest, and both keys are readable from the database and
-- visible on the integrations screen — so the difference is the blast radius
-- if one gets out.
--
-- These are Ghost's own roles for these integrations
-- (`services/permissions/permissions-data.js`). Matched here so a key that
-- leaks can do only what its integration was ever for.
--
-- Scoped by integration slug, so a custom integration an operator
-- deliberately gave the admin role keeps it.
UPDATE api_keys
SET role_id = (SELECT id FROM roles WHERE name = 'Scheduler Integration'),
    updated_at = datetime('now')
WHERE type = 'admin'
  AND integration_id IN (SELECT id FROM integrations WHERE slug = 'ghost-scheduler')
  AND EXISTS (SELECT 1 FROM roles WHERE name = 'Scheduler Integration');

UPDATE api_keys
SET role_id = (SELECT id FROM roles WHERE name = 'DB Backup Integration'),
    updated_at = datetime('now')
WHERE type = 'admin'
  AND integration_id IN (SELECT id FROM integrations WHERE slug = 'ghost-backup')
  AND EXISTS (SELECT 1 FROM roles WHERE name = 'DB Backup Integration');

-- legacy: 0004 email 13116
-- Email: transport settings, newsletter design, open tracking, batching, SES and
-- the send-volume ledger.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- mail_settings  (was 0004_mail_settings.sql)
-- ============================================================================

-- Mail configuration, held in settings rather than a config file.
--
-- Ghost keeps the transactional transport in `config.<env>.json` under `mail`
-- and the bulk provider under `bulkEmail`, so changing either means editing a
-- file and restarting. This port edits both from Settings → Email and
-- Settings → Bulk email, which means they have to be rows.
--
-- `SettingsCache::set` is an UPDATE, not an upsert — an unknown key is a
-- hard error — so every key the UI writes must exist up front, including the
-- ones whose default is empty.
--
-- `mailgun_*` already exist from the initial schema; only the new keys are
-- inserted here. Credential rows are plain strings and are masked by the
-- Admin API, absent from the theme/Content API allowlist, and never rendered
-- back into the settings form.
INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), g, k, v, 'string', datetime('now'), datetime('now')
FROM (
    SELECT 'email' AS g, 'mail_transport'          AS k, ''    AS v UNION ALL
    SELECT 'email',       'mail_smtp_host',               ''         UNION ALL
    SELECT 'email',       'mail_smtp_port',               '587'      UNION ALL
    SELECT 'email',       'mail_smtp_security',           'starttls' UNION ALL
    SELECT 'email',       'mail_smtp_user',               ''         UNION ALL
    SELECT 'email',       'mail_smtp_pass',               ''         UNION ALL
    SELECT 'email',       'mail_from_address',            ''         UNION ALL
    SELECT 'email',       'mail_from_name',               ''         UNION ALL
    SELECT 'email',       'mail_reply_to',                ''         UNION ALL
    SELECT 'bulk_email',  'bulk_email_from_address',      ''
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.key = defaults.k);

-- ============================================================================
-- mail_transport_direct  (was 0005_mail_transport_direct.sql)
-- ============================================================================

-- Default the transactional transport to Direct, matching Ghost.
--
-- Ghost's mailer reads `config.get('mail').transport || 'direct'`, so a site
-- with no mail block sends via nodemailer's direct transport: an MX lookup
-- on the recipient's domain, then SMTP straight to their mail server with no
-- relay and no credentials. This port now does the same, so the stored
-- setting should say so rather than being blank.
--
-- Only blank rows are touched — a site that has already chosen SMTP keeps it.
UPDATE settings
SET value = 'Direct', updated_at = datetime('now')
WHERE key = 'mail_transport' AND (value IS NULL OR trim(value) = '');

-- ============================================================================
-- newsletter_design  (was 0007_newsletter_design.sql)
-- ============================================================================

-- Newsletter design settings.
--
-- 0001 created `newsletters` with the columns Ghost had at the time. Ghost 6
-- added typography and shape settings on top, and the email template reads
-- all of them, so the table needs the rest of the set. Names, types and
-- defaults are copied from `core/server/data/schema/schema.js` so a real
-- Ghost database still imports cleanly.
--
-- SQLite's ALTER TABLE ADD COLUMN is cheap and does not rewrite the table.
-- There is no IF NOT EXISTS for it, which is fine: sqlx records the migration
-- and never reruns it.

-- Typography. `title_*` covers the post title and headings; `body_*` the
-- post body.
ALTER TABLE newsletters ADD COLUMN title_font_category TEXT(191) NOT NULL DEFAULT 'sans_serif';
ALTER TABLE newsletters ADD COLUMN title_alignment TEXT(191) NOT NULL DEFAULT 'center';
ALTER TABLE newsletters ADD COLUMN title_font_weight TEXT(50) NOT NULL DEFAULT 'bold';
ALTER TABLE newsletters ADD COLUMN body_font_category TEXT(191) NOT NULL DEFAULT 'sans_serif';

-- Links and buttons. `link_color`/`button_color` already exist and hold
-- either the sentinel 'accent' or a '#rrggbb' value; these add the styling
-- that goes with them.
ALTER TABLE newsletters ADD COLUMN link_style TEXT(50) NOT NULL DEFAULT 'underline';
ALTER TABLE newsletters ADD COLUMN button_style TEXT(50) NOT NULL DEFAULT 'fill';
ALTER TABLE newsletters ADD COLUMN button_corners TEXT(50) NOT NULL DEFAULT 'rounded';

-- Image corners: 'square' or 'rounded'.
ALTER TABLE newsletters ADD COLUMN image_corners TEXT(50) NOT NULL DEFAULT 'square';

-- ============================================================================
-- newsletter_named_after_site  (was 0008_newsletter_named_after_site.sql)
-- ============================================================================

-- Name the default newsletter after the site.
--
-- Ghost's fixture calls it "Default Newsletter" and ships with
-- `show_header_name` off, so upstream nobody ever reads that name. This port
-- shows it in the email header, where "Default Newsletter" under the site
-- title is plainly a leftover from a fixture file — a subscriber should see
-- the publication they subscribed to.
--
-- From here on the name is derived from the site title (see
-- `repos::newsletters::default_name`, and `SettingsCache::set`, which keeps
-- the two in step when the title changes). This brings existing installs in
-- line; a newsletter anyone has already named is matched by neither
-- condition and keeps its name.

UPDATE newsletters
SET name = TRIM(COALESCE((SELECT value FROM settings WHERE key = 'title'), '')) || ' Newsletter',
    updated_at = STRFTIME('%Y-%m-%d %H:%M:%S', 'now')
WHERE name = 'Default Newsletter'
  -- An empty or missing title would leave the name as " Newsletter", which
  -- is worse than the fixture name it replaces.
  AND TRIM(COALESCE((SELECT value FROM settings WHERE key = 'title'), '')) <> '';

-- ============================================================================
-- email_open_tracking  (was 0024_email_open_tracking.sql)
-- ============================================================================

-- Per-recipient newsletter delivery records.
--
-- `email_recipients` has been in the schema since the first migration but
-- nothing ever wrote to it, so the open rate and delivered counts the
-- Analytics → Newsletters tab reads out of it were always zero. Sending now
-- writes a row per recipient, and these columns are what the open pixel and
-- the Mailgun webhook match that row on.
--
-- `member_uuid` is stored rather than joined for, as Ghost stores it: the
-- pixel is identified by uuid, and the record should survive the member being
-- deleted. `mailgun_message_id` is Ghost's name for the provider's id for the
-- message; Ghost keeps it on `email_batches` because it sends in batches of a
-- thousand, while this port sends one request per recipient, so the id
-- belongs to the recipient row here.
ALTER TABLE email_recipients ADD COLUMN member_uuid TEXT(36);
ALTER TABLE email_recipients ADD COLUMN mailgun_message_id TEXT(191);

CREATE INDEX IF NOT EXISTS email_recipients_uuid_idx ON email_recipients (email_id, member_uuid);
CREATE INDEX IF NOT EXISTS email_recipients_provider_idx ON email_recipients (mailgun_message_id);

-- ============================================================================
-- email_batching  (was 0025_email_batching.sql)
-- ============================================================================

-- Batched newsletter sending, and the records that make a send inspectable.
--
-- `email_batches` and `email_recipient_failures` have been in the schema
-- since the first migration with nothing reading or writing them, because
-- sending was one synchronous Mailgun request per recipient. These columns
-- are the ones Ghost's own batch sending keeps, so a send can be reported on
-- and the recipients it missed can be retried.
--
-- Not added: `emails.csd_email_count`. It counts messages sent through a
-- custom sending domain while that domain is being warmed up, which belongs
-- to a domain-warming service this port does not have.

-- A send progresses pending → submitting → submitted/failed, and the counts
-- say how many recipients were considered at each step: `candidate_count`
-- before access and suppression rules, `preflight_email_count` after them,
-- `preparation_excluded_count` the difference.
ALTER TABLE emails ADD COLUMN uuid TEXT(36);
ALTER TABLE emails ADD COLUMN source_type TEXT(50);
ALTER TABLE emails ADD COLUMN candidate_count INTEGER UNSIGNED;
ALTER TABLE emails ADD COLUMN preflight_email_count INTEGER UNSIGNED;
ALTER TABLE emails ADD COLUMN preparation_excluded_count INTEGER UNSIGNED;
ALTER TABLE emails ADD COLUMN prepared_at TEXT;

-- One row per provider request. `member_segment` records which body variant
-- the batch carried, since a paywalled post goes out as more than one.
ALTER TABLE email_batches ADD COLUMN member_segment TEXT(2000);
ALTER TABLE email_batches ADD COLUMN recipient_count INTEGER UNSIGNED NOT NULL DEFAULT 0;
ALTER TABLE email_batches ADD COLUMN submitted_count INTEGER UNSIGNED NOT NULL DEFAULT 0;
ALTER TABLE email_batches ADD COLUMN error_status_code INTEGER;
ALTER TABLE email_batches ADD COLUMN error_message TEXT(2000);

-- Why a particular recipient did not get the email. `severity` is Mailgun's
-- `permanent`/`temporary`: a temporary failure is worth retrying, a
-- permanent one is not.
ALTER TABLE email_recipient_failures ADD COLUMN batch_id TEXT(24);
ALTER TABLE email_recipient_failures ADD COLUMN code INTEGER;
ALTER TABLE email_recipient_failures ADD COLUMN enhanced_code TEXT(50);
ALTER TABLE email_recipient_failures ADD COLUMN severity TEXT(50);
ALTER TABLE email_recipient_failures ADD COLUMN event_id TEXT(191);

CREATE INDEX IF NOT EXISTS email_batches_email_idx ON email_batches (email_id);
CREATE INDEX IF NOT EXISTS email_recipient_failures_email_idx ON email_recipient_failures (email_id);
CREATE UNIQUE INDEX IF NOT EXISTS email_recipient_failures_event_idx ON email_recipient_failures (event_id);
CREATE INDEX IF NOT EXISTS email_recipients_batch_idx ON email_recipients (batch_id);

-- ============================================================================
-- ses_mail  (was 0035_ses_mail.sql)
-- ============================================================================

-- SES SMTP configuration and explicit newsletter provider selection.
INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), g, k, v, 'string', datetime('now'), datetime('now')
FROM (
    SELECT 'email' AS g, 'ses_region' AS k, '' AS v UNION ALL
    SELECT 'email', 'ses_smtp_user', '' UNION ALL
    SELECT 'email', 'ses_smtp_pass', '' UNION ALL
    SELECT 'email', 'ses_max_send_rate', '1' UNION ALL
    SELECT 'bulk_email', 'newsletter_transport', 'auto'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.key = defaults.k);

-- ============================================================================
-- email_volume  (was 0036_email_volume.sql)
-- ============================================================================

-- Actual provider submissions, shared by transactional and newsletter mail.
CREATE TABLE mail_send_events (
    id TEXT PRIMARY KEY,
    period_start TEXT NOT NULL,
    kind TEXT NOT NULL,
    provider TEXT NOT NULL,
    recipient_count BIGINT NOT NULL,
    status TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX mail_send_events_created ON mail_send_events(created_at);
CREATE INDEX mail_send_events_period ON mail_send_events(period_start, status);
CREATE TABLE mail_send_periods (
    period_start TEXT PRIMARY KEY,
    sent BIGINT NOT NULL DEFAULT 0,
    reserved BIGINT NOT NULL DEFAULT 0
);
-- Preserve known newsletter submissions; historical transactional mail was not logged.
INSERT INTO mail_send_events (id,period_start,kind,provider,recipient_count,status,created_at)
SELECT 'legacy-' || id, '', 'newsletter', 'legacy', delivered_count, 'sent', strftime('%Y-%m-%dT%H:%M:%SZ', created_at)
FROM emails WHERE delivered_count > 0 AND created_at IS NOT NULL;

-- ============================================================================
-- ses_endpoint  (was 0037_ses_endpoint.sql)
-- ============================================================================

-- Mail Manager SMTP endpoint; blank keeps regional SES SMTP behavior.
INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'email', 'ses_smtp_endpoint', '', 'string', datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM settings WHERE key = 'ses_smtp_endpoint');

-- legacy: 0005 members 13702
-- Members: offer redemptions, metafields, post feedback, and the member event
-- tables with their attribution.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- offer_redemptions  (was 0012_offer_redemptions.sql)
-- ============================================================================

-- Which offer a member signed up through.
--
-- Ghost keeps redemptions in their own table so one member can redeem several
-- offers over time. A member here can only arrive through the one offer that
-- was on their first paid checkout, which is what the Offers screen counts, so
-- the link lives on the member row.
ALTER TABLE members ADD COLUMN offer_id TEXT(24) REFERENCES offers(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS members_offer_id_index ON members (offer_id);

-- ============================================================================
-- member_metafields  (was 0013_member_metafields.sql)
-- ============================================================================

-- Member metafields: the custom fields a publisher defines on their members.
--
-- Ghost 6.72's schema, kept whole (core/server/data/schema/schema.js). The
-- feature was called "custom fields" until 6.63 renamed the tables; these are
-- the post-rename names.

-- The definitions. One row per field a site has declared.
CREATE TABLE IF NOT EXISTS members_metafields (
    id TEXT(24) PRIMARY KEY NOT NULL,
    -- The stable handle. Values reference this rather than the id, so a field
    -- can be renamed without rewriting every value.
    key TEXT(191) NOT NULL UNIQUE,
    name TEXT(191) NOT NULL UNIQUE,
    -- short_text | long_text | address
    type TEXT(50) NOT NULL,
    -- active | archived
    status TEXT(50) NOT NULL DEFAULT 'active',
    -- none | read | write — what the member themselves may do with it
    member_access TEXT(50) NOT NULL DEFAULT 'none',
    -- The publisher's order. Only the relative order carries meaning: creates
    -- append past the highest rank and deletes leave gaps, so reads tie-break
    -- on created_at.
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

-- One row per leaf: a scalar field stores its value under the empty path, a
-- record stores one row per part the member filled in.
CREATE TABLE IF NOT EXISTS members_metafield_values (
    id TEXT(24) PRIMARY KEY NOT NULL,
    -- The field's key, not its id: a value is addressed by key everywhere it
    -- matters, so the row carries it directly and reads skip a join.
    metafield_key TEXT(191) NOT NULL REFERENCES members_metafields(key) ON DELETE CASCADE,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    -- Which part of the value this row carries; '' for a scalar.
    path TEXT(191) NOT NULL DEFAULT '',
    -- A part a member has not filled in has no row at all.
    value_text TEXT,
    -- Who wrote what is here now. Shaped like `actions`: a type and an id, and
    -- no foreign key, because provenance has to outlive its cause.
    written_by_type TEXT(50) NOT NULL,
    written_by_id TEXT(24),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE UNIQUE INDEX IF NOT EXISTS members_metafield_values_leaf_unique
    ON members_metafield_values (member_id, metafield_key, path);
-- What a segment filter looks up: every member holding a value for a given
-- part of a given field.
CREATE INDEX IF NOT EXISTS members_metafield_values_key_path_index
    ON members_metafield_values (metafield_key, path);

-- Where an external source's data lands. Several ports may route into one
-- field, so the key is indexed rather than unique.
CREATE TABLE IF NOT EXISTS members_metafield_bindings (
    id TEXT(24) PRIMARY KEY NOT NULL,
    port TEXT(191) NOT NULL UNIQUE,
    metafield_key TEXT(191) NOT NULL REFERENCES members_metafields(key) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE INDEX IF NOT EXISTS members_metafield_bindings_key_index
    ON members_metafield_bindings (metafield_key);

-- A member's activity feed entry for a change to their fields.
CREATE TABLE IF NOT EXISTS members_metafield_change_events (
    id TEXT(24) PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    written_by_type TEXT(50) NOT NULL,
    written_by_id TEXT(24),
    -- Where the change was made (admin, portal, import…). Separate from who
    -- made it: a member can supply values somewhere other than their account.
    source TEXT(50) NOT NULL,
    -- The fields changed, as JSON carrying each field's namespace, key and the
    -- name it had at the time — copied rather than joined, so an entry still
    -- reads after a field is renamed or deleted.
    metafields TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS members_metafield_change_events_member_id_index
    ON members_metafield_change_events (member_id);

-- ============================================================================
-- members_feedback  (was 0015_members_feedback.sql)
-- ============================================================================

-- Audience feedback. The "More like this / Less like this" buttons a
-- newsletter carries when its `feedback_enabled` switch is on link to
-- `#/feedback/{post}/{score}`, and Portal posts the click to
-- `/members/api/feedback`. Without somewhere to put it the link opened a modal
-- that could only fail, so the toggle in Settings → Membership promised
-- something the site could not keep.
--
-- Ghost's `members_feedback`, same columns. One row per member per post: a
-- reader changing their mind replaces their score rather than adding a second
-- one, which is what the unique index enforces.
CREATE TABLE IF NOT EXISTS members_feedback (
    id TEXT PRIMARY KEY NOT NULL,
    score INTEGER UNSIGNED NOT NULL DEFAULT 0,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    post_id TEXT(24) NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE UNIQUE INDEX IF NOT EXISTS members_feedback_member_post_idx
    ON members_feedback (member_id, post_id);

-- ============================================================================
-- member_events_and_attribution  (was 0026_member_events_and_attribution.sql)
-- ============================================================================

-- Member event history, signup attribution, and a location for a page view.
--
-- Of Ghost's eleven member event tables this schema had one,
-- `members_created_events`, and that one recorded only a bare `source`. So
-- the member detail page had no activity feed to show, the `/members/events`
-- feed had almost nothing to merge, and "which post brought this member in"
-- could not be answered at all.
--
-- The columns are Ghost's, so the same questions can be asked of the same
-- names. `attribution_*` is the resource a signup is credited to — a post, a
-- tag, the homepage — while `referrer_*` and `utm_*` are where the visitor
-- came from before that.

ALTER TABLE members_created_events ADD COLUMN attribution_id TEXT(24);
ALTER TABLE members_created_events ADD COLUMN attribution_type TEXT(50);
ALTER TABLE members_created_events ADD COLUMN attribution_url TEXT(2000);
ALTER TABLE members_created_events ADD COLUMN referrer_source TEXT(191);
ALTER TABLE members_created_events ADD COLUMN referrer_medium TEXT(191);
ALTER TABLE members_created_events ADD COLUMN referrer_url TEXT(2000);
ALTER TABLE members_created_events ADD COLUMN utm_source TEXT(191);
ALTER TABLE members_created_events ADD COLUMN utm_medium TEXT(191);
ALTER TABLE members_created_events ADD COLUMN utm_campaign TEXT(191);
ALTER TABLE members_created_events ADD COLUMN utm_term TEXT(191);
ALTER TABLE members_created_events ADD COLUMN utm_content TEXT(191);
CREATE INDEX IF NOT EXISTS members_created_events_attribution_idx
    ON members_created_events (attribution_type, attribution_id);

CREATE TABLE IF NOT EXISTS members_login_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS members_login_events_member_idx ON members_login_events (member_id, created_at);

-- Free → paid and back. `from_status` is null for the first one, which is the
-- signup itself.
CREATE TABLE IF NOT EXISTS members_status_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    from_status TEXT(50),
    to_status TEXT(50) NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS members_status_events_member_idx ON members_status_events (member_id, created_at);

CREATE TABLE IF NOT EXISTS members_email_change_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    from_email TEXT(191),
    to_email TEXT(191) NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS members_email_change_events_member_idx ON members_email_change_events (member_id, created_at);

-- Subscribing and unsubscribing from one newsletter. `subscribed` is which
-- way it went, so an unsubscribe is an event rather than an absence.
CREATE TABLE IF NOT EXISTS members_subscribe_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    newsletter_id TEXT(24),
    subscribed INTEGER NOT NULL DEFAULT 1,
    source TEXT(50),
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS members_subscribe_events_member_idx ON members_subscribe_events (member_id, created_at);

-- A paid subscription starting, carrying the same attribution as a signup:
-- the question "which post sold this subscription" is the same shape as
-- "which post brought this member in".
CREATE TABLE IF NOT EXISTS members_subscription_created_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    subscription_id TEXT(24),
    attribution_id TEXT(24),
    attribution_type TEXT(50),
    attribution_url TEXT(2000),
    referrer_source TEXT(191),
    referrer_medium TEXT(191),
    referrer_url TEXT(2000),
    utm_source TEXT(191),
    utm_medium TEXT(191),
    utm_campaign TEXT(191),
    utm_term TEXT(191),
    utm_content TEXT(191),
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS members_subscription_created_events_member_idx
    ON members_subscription_created_events (member_id, created_at);
CREATE INDEX IF NOT EXISTS members_subscription_created_events_attribution_idx
    ON members_subscription_created_events (attribution_type, attribution_id);

-- A paid subscription changing: started, updated, canceled, expired.
-- `mrr_delta` is what the change did to monthly recurring revenue, which is
-- what makes an MRR series addable rather than recomputable.
CREATE TABLE IF NOT EXISTS members_paid_subscription_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    type TEXT(50) NOT NULL,
    subscription_id TEXT(24),
    from_plan TEXT(191),
    to_plan TEXT(191),
    from_status TEXT(50),
    to_status TEXT(50),
    currency TEXT(3),
    source TEXT(50),
    mrr_delta INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS members_paid_subscription_events_member_idx
    ON members_paid_subscription_events (member_id, created_at);
CREATE INDEX IF NOT EXISTS members_paid_subscription_events_created_idx
    ON members_paid_subscription_events (created_at);

CREATE TABLE IF NOT EXISTS members_payment_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    amount INTEGER NOT NULL DEFAULT 0,
    currency TEXT(3),
    source TEXT(50),
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS members_payment_events_member_idx ON members_payment_events (member_id, created_at);

-- A tier being added to or removed from a member.
CREATE TABLE IF NOT EXISTS members_product_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    product_id TEXT(24),
    action TEXT(50) NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS members_product_events_member_idx ON members_product_events (member_id, created_at);

CREATE TABLE IF NOT EXISTS members_cancel_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    subscription_id TEXT(24),
    from_plan TEXT(191),
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS members_cancel_events_member_idx ON members_cancel_events (member_id, created_at);

-- Where a page view came from, beyond the referring host already stored:
-- the source and medium it resolves to, the campaign tags on the URL, and
-- the country, which the analytics page has no dimension for without it.
ALTER TABLE page_views ADD COLUMN referrer_source TEXT(191);
ALTER TABLE page_views ADD COLUMN referrer_medium TEXT(191);
ALTER TABLE page_views ADD COLUMN utm_source TEXT(191);
ALTER TABLE page_views ADD COLUMN utm_medium TEXT(191);
ALTER TABLE page_views ADD COLUMN utm_campaign TEXT(191);
ALTER TABLE page_views ADD COLUMN country TEXT(2);
CREATE INDEX IF NOT EXISTS page_views_country_idx ON page_views (country);
CREATE INDEX IF NOT EXISTS page_views_path_idx ON page_views (path, created_at);

-- legacy: 0006 payments 6112
-- Payments: donation and Stripe checkout settings, the paid-members switch, and
-- machine payments.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- donation_price_settings  (was 0014_donation_price_settings.sql)
-- ============================================================================

-- The Stripe price a tip lands on. Ghost caches its donation price in the
-- `stripe_prices` table; this port has no such table, so the ids live in
-- settings where SettingsCache can read them without a query.
--
-- `SettingsCache::set` is an UPDATE, not an upsert — an unknown key is a
-- hard error — so every key the checkout writes must exist up front.
INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), g, k, v, 'string', datetime('now'), datetime('now')
FROM (
    SELECT 'members' AS g, 'donations_product_id' AS k, '' AS v UNION ALL
    SELECT 'members',       'donations_price_id',         ''
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.key = defaults.k);

-- ============================================================================
-- paid_members_enabled_setting  (was 0016_paid_members_enabled_setting.sql)
-- ============================================================================

-- `paid_members_enabled` had no row to update.
--
-- Connecting Stripe writes this flag, and `SettingsCache::set` is an UPDATE
-- that errors on an unknown key — so the write silently never landed and the
-- flag stayed false on every install. Portal reads it to decide whether paid
-- membership exists at all, which made `#/portal/signup/monthly`,
-- `#/portal/signup/<tier>/<cadence>`, `#/portal/account/plans`,
-- `#/portal/gift` and `#/portal/support` all refuse to open even with Stripe
-- connected and tiers priced.
--
-- Seeded from the connection that is already there, rather than false: a site
-- that connected Stripe before this migration should not have to reconnect.
INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'members', 'paid_members_enabled',
       CASE WHEN EXISTS (
           SELECT 1 FROM settings
           WHERE key IN ('stripe_secret_key', 'stripe_connect_secret_key')
             AND value IS NOT NULL AND trim(value) <> ''
       ) THEN 'true' ELSE 'false' END,
       'boolean', datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM settings WHERE key = 'paid_members_enabled');

-- ============================================================================
-- stripe_checkout_setup_error  (was 0017_stripe_checkout_setup_error.sql)
-- ============================================================================

-- Checkout keeps an owner-facing setup diagnostic while Portal receives a
-- message it knows how to translate. SettingsCache only updates known keys.
INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'members', 'stripe_checkout_setup_error', '', 'string', datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM settings WHERE key = 'stripe_checkout_setup_error');

-- ============================================================================
-- machine_payments  (was 0021_machine_payments.sql)
-- ============================================================================

CREATE TABLE machine_payment_attempts (
    credential_hash TEXT PRIMARY KEY,
    post_id TEXT NOT NULL,
    resource TEXT NOT NULL,
    protocol TEXT NOT NULL,
    method TEXT NOT NULL,
    amount INTEGER NOT NULL,
    currency TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    reference TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE(protocol,reference)
);
CREATE INDEX machine_payment_attempts_time ON machine_payment_attempts(created_at);
CREATE TABLE machine_payment_replay_store (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'machine_payments','machine_payments_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'machine_payments','machine_payments_amount','100','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'machine_payments','machine_payments_currency','USD','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'machine_payments','machine_payments_secret','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'machine_payments','machine_payments_stripe_profile_id','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'machine_payments','machine_payments_deposit_address','{}','object',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'machine_payments','machine_payments_x402_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'machine_payments','machine_payments_x402_network','eip155:8453','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'machine_payments','machine_payments_x402_facilitator','https://facilitator.xpay.sh','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'machine_payments','machine_payments_tempo_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'machine_payments','machine_payments_tempo_testnet','false','boolean',datetime('now'),datetime('now'));

-- ============================================================================
-- checkout_design  (was 0023_checkout_design.sql)
-- ============================================================================

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at)
VALUES (lower(hex(randomblob(12))),'stripe','stripe_checkout_config','{"design":{"customize":false}}','object',datetime('now'),datetime('now'));

-- legacy: 0007 social 9139
-- Conversation and the social web: comments, mentions, signing keys and federation.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- comments  (was 0009_comments.sql)
-- ============================================================================

-- Comments: the indexes the thread queries lean on.
--
-- The `comments` / `comment_likes` / `comment_reports` tables were created in
-- 0001 as schema-only placeholders, with just the `(post_id, status)` index
-- Ghost has. Reading a thread also walks the table by `parent_id` (replies),
-- by `in_reply_to_id` (the direct-reply count) and by `member_id` (the
-- moderation screen's per-member view), and each of those is a full scan
-- without an index — on a busy post that is the whole comments table per
-- rendered page.
CREATE INDEX IF NOT EXISTS comments_parent_id_idx ON comments (parent_id, status);
CREATE INDEX IF NOT EXISTS comments_in_reply_to_id_idx ON comments (in_reply_to_id, status);
CREATE INDEX IF NOT EXISTS comments_member_id_idx ON comments (member_id, status);
CREATE INDEX IF NOT EXISTS comments_created_at_idx ON comments (created_at, id);

-- The unique indexes from 0001 cover `(comment_id, member_id)` lookups, but
-- not the `comment_id`-only counts that every listed comment needs.
CREATE INDEX IF NOT EXISTS comment_likes_comment_id_idx ON comment_likes (comment_id);
CREATE INDEX IF NOT EXISTS comment_reports_comment_id_idx ON comment_reports (comment_id);

-- ============================================================================
-- mentions_identity_and_dislikes  (was 0027_mentions_identity_and_dislikes.sql)
-- ============================================================================

-- Webmentions, signing keys, and the other half of a comment reaction.
--
-- Three unrelated gaps that happen to need schema:
--
-- * `mentions` — Ghost's webmention store. Another site links to a post, tells
--   this one about it, and the mention is kept with enough of the source page
--   to show who it was. The same table is where incoming recommendations come
--   from: a recommendation is a mention whose source is another Ghost site's
--   `/.well-known/recommendations.json`.
-- * `signing_keys` — the keypair behind `/ghost/api/admin/identities` and
--   `/.well-known/jwks.json`, so another service can verify a token this site
--   issued. Kept apart from `federation_keys`, which is the publication's
--   ActivityPub identity and should not be reused for a different purpose.
-- * `comment_likes.score` — a reaction is +1 or -1. The table has held only
--   likes, so a dislike had nowhere to go.

CREATE TABLE IF NOT EXISTS mentions (
    id TEXT PRIMARY KEY NOT NULL,
    source TEXT(2000) NOT NULL,
    source_title TEXT(2000),
    source_site_title TEXT(2000),
    source_excerpt TEXT(2000),
    source_author TEXT(2000),
    source_featured_image TEXT(2000),
    source_favicon TEXT(2000),
    target TEXT(2000) NOT NULL,
    resource_id TEXT(24),
    resource_type TEXT(50),
    payload TEXT,
    -- A mention the source page no longer makes. Kept rather than removed so
    -- a flapping source does not come back as a new mention each time.
    deleted INTEGER NOT NULL DEFAULT 0,
    -- Whether the source page was fetched and really does link here. An
    -- unverified mention is somebody claiming a link that is not there.
    verified INTEGER NOT NULL DEFAULT 0,
    revalidation_failure_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);
-- One mention per source/target pair: a source that sends the same webmention
-- twice is updating the one it already sent.
CREATE UNIQUE INDEX IF NOT EXISTS mentions_source_target_idx ON mentions (source, target);
CREATE INDEX IF NOT EXISTS mentions_resource_idx ON mentions (resource_type, resource_id);
CREATE INDEX IF NOT EXISTS mentions_created_idx ON mentions (created_at);

-- Webmentions this site has sent, so a republish does not re-notify every
-- link in the post and a failed send can be retried.
CREATE TABLE IF NOT EXISTS mention_sends (
    id TEXT PRIMARY KEY NOT NULL,
    source TEXT(2000) NOT NULL,
    target TEXT(2000) NOT NULL,
    endpoint TEXT(2000),
    status TEXT(50) NOT NULL DEFAULT 'pending',
    error TEXT(2000),
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS mention_sends_pair_idx ON mention_sends (source, target);

CREATE TABLE IF NOT EXISTS signing_keys (
    id TEXT PRIMARY KEY NOT NULL,
    private_pem TEXT NOT NULL,
    public_pem TEXT NOT NULL,
    created_at TEXT NOT NULL
);

-- +1 for a like, -1 for a dislike. Existing rows are likes, which is what
-- the default says.
ALTER TABLE comment_likes ADD COLUMN score INTEGER NOT NULL DEFAULT 1;

-- ============================================================================
-- native_federation  (was 0020_native_federation.sql)
-- ============================================================================

CREATE TABLE federation_keys (
    id TEXT PRIMARY KEY,
    private_pem TEXT NOT NULL,
    public_pem TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE TABLE federation_followers (
    actor TEXT PRIMARY KEY,
    inbox TEXT NOT NULL,
    follow_id TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE TABLE federation_following (
    actor TEXT PRIMARY KEY,
    inbox TEXT NOT NULL,
    follow_id TEXT NOT NULL,
    accepted INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);
CREATE TABLE federation_activities (
    id TEXT PRIMARY KEY,
    activity_type TEXT NOT NULL,
    object_id TEXT,
    body TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE TABLE federation_received (
    id TEXT PRIMARY KEY,
    actor TEXT NOT NULL,
    activity_type TEXT NOT NULL,
    body TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE TABLE federation_objects (
    id TEXT PRIMARY KEY,
    actor TEXT NOT NULL,
    object_type TEXT NOT NULL,
    content TEXT NOT NULL,
    url TEXT NOT NULL,
    in_reply_to TEXT,
    published_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    local INTEGER NOT NULL DEFAULT 0,
    deleted INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX federation_reader ON federation_objects(published_at);
CREATE TABLE federation_deliveries (
    id TEXT PRIMARY KEY,
    activity_id TEXT NOT NULL REFERENCES federation_activities(id),
    inbox TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    next_attempt_at TEXT NOT NULL,
    delivered_at TEXT,
    last_error TEXT,
    UNIQUE(activity_id,inbox)
);
INSERT OR IGNORE INTO settings (id,key,value,type,`group`,created_at,updated_at)
VALUES ('native-social-enabled','social_web_enabled','false','boolean','social_web',datetime('now'),datetime('now'));
ALTER TABLE federation_activities ADD COLUMN undone INTEGER NOT NULL DEFAULT 0;
ALTER TABLE federation_received ADD COLUMN read_at TEXT;
CREATE TABLE federation_blocks (
    actor TEXT PRIMARY KEY,
    created_at TEXT NOT NULL
);
ALTER TABLE federation_received ADD COLUMN undone INTEGER NOT NULL DEFAULT 0;

-- ============================================================================
-- federation_profiles  (was 0029_federation_profiles.sql)
-- ============================================================================

-- Remote actor profiles, cached.
--
-- Everything the social web screens show about somebody — their handle, their
-- display name, their avatar — lives on their own server, behind a fetch. The
-- admin cannot make that fetch while rendering a list of fifty accounts, so
-- what it has been showing instead is the raw actor URL. This is where a
-- profile is kept once it has been fetched, so a handle can be rendered from
-- the database at list speed.
--
-- `fetched_at` is what makes a row refreshable rather than permanent: a
-- display name and an avatar change, and a cache with no age cannot tell a
-- current profile from a three-year-old one.
CREATE TABLE federation_actors (
 actor TEXT PRIMARY KEY,
 handle TEXT NOT NULL,
 name TEXT,
 avatar TEXT,
 summary TEXT,
 url TEXT,
 followers INTEGER,
 following INTEGER,
 posts INTEGER,
 fetched_at TEXT NOT NULL
);

-- Likes and reposts arriving for a local note.
--
-- The inbox already authenticates and stores these as raw activities, but a
-- note's like count cannot be a JSON scan over every activity ever received.
-- One row per (actor, object, kind), so a double Like from a retrying server
-- counts once and an Undo can delete exactly one thing.
CREATE TABLE federation_interactions (
 id TEXT PRIMARY KEY,
 actor TEXT NOT NULL,
 object TEXT NOT NULL,
 kind TEXT NOT NULL,
 activity TEXT NOT NULL,
 created_at TEXT NOT NULL
);
CREATE UNIQUE INDEX federation_interactions_unique ON federation_interactions(actor, object, kind);
CREATE INDEX federation_interactions_object ON federation_interactions(object, kind);

-- Replies are looked up by what they answer, which is the one query a thread
-- view makes.
CREATE INDEX federation_objects_replies ON federation_objects(in_reply_to);

-- legacy: 0008 automations 8586
-- Automations: the workflow tables, their email designs, and open and click tracking.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- automations  (was 0010_automations.sql)
-- ============================================================================

-- Automations: a chain of wait/send-email steps a member walks after signup.
--
-- Column names, types and nullability follow Ghost 6.72's
-- `core/server/data/schema/schema.js` so a Ghost export lands here unchanged.
-- Two shapes in that schema are worth knowing before reading the rest:
--
-- * **Actions are versioned.** `automation_actions` is the stable identity of
--   a node; `automation_action_revisions` holds its contents at a point in
--   time. Editing an automation writes a new revision rather than updating
--   the old one, and a run in flight keeps pointing at the revision it
--   started with — so changing an email tomorrow does not rewrite what was
--   sent today. Deleting a node is a soft delete for the same reason.
--
-- * **The chain is stored as a graph.** `automation_action_edges` holds
--   source→target pairs rather than a sort order. Ghost only accepts a single
--   linear path today, but the storage is already shaped for branches, and
--   matching it means a future Ghost automation imports without a rewrite.

CREATE TABLE IF NOT EXISTS automations (
    id TEXT PRIMARY KEY NOT NULL,
    status TEXT(50) NOT NULL DEFAULT 'inactive',
    name TEXT(191) NOT NULL,
    description TEXT(2000) NOT NULL DEFAULT '',
    -- Ghost's built-in welcome emails claim reserved slugs; a user-made
    -- automation has none, hence nullable rather than derived from the name.
    slug TEXT(191) UNIQUE,
    trigger_tier_scope TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE INDEX IF NOT EXISTS automations_status_idx ON automations (status);

-- Which paid tiers start a `selected_paid` automation.
CREATE TABLE IF NOT EXISTS automation_trigger_tiers (
    automation_id TEXT(24) NOT NULL REFERENCES automations(id) ON DELETE CASCADE,
    product_id TEXT(24) NOT NULL REFERENCES products(id)
);
CREATE UNIQUE INDEX IF NOT EXISTS automation_trigger_tiers_unique
    ON automation_trigger_tiers (automation_id, product_id);

CREATE TABLE IF NOT EXISTS automation_actions (
    id TEXT PRIMARY KEY NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    -- Soft delete: a finished run still references the revisions of a node
    -- the author has since removed from the chain.
    deleted_at TEXT,
    automation_id TEXT(24) NOT NULL REFERENCES automations(id),
    type TEXT(50) NOT NULL
);
CREATE INDEX IF NOT EXISTS automation_actions_automation_idx
    ON automation_actions (automation_id, deleted_at);

CREATE TABLE IF NOT EXISTS automation_action_revisions (
    id TEXT PRIMARY KEY NOT NULL,
    created_at TEXT NOT NULL,
    action_id TEXT(24) NOT NULL REFERENCES automation_actions(id),
    wait_hours INTEGER UNSIGNED,
    email_subject TEXT(300),
    email_lexical TEXT,
    -- Ghost points this at its `email_design_settings` table. This port keeps
    -- email design on `newsletters`, so the column is carried for import
    -- fidelity and left null; the sender resolves design from the newsletter.
    email_design_setting_id TEXT(24),
    email_sent_count INTEGER UNSIGNED,
    email_opened_count INTEGER UNSIGNED,
    email_clicked_count INTEGER UNSIGNED
);
-- Ghost's uniqueness constraint. It is also what makes "the latest revision"
-- well defined: two revisions of one action cannot share a timestamp.
CREATE UNIQUE INDEX IF NOT EXISTS automation_action_revisions_unique
    ON automation_action_revisions (created_at, action_id);
CREATE INDEX IF NOT EXISTS automation_action_revisions_action_idx
    ON automation_action_revisions (action_id, created_at);

CREATE TABLE IF NOT EXISTS automation_action_edges (
    source_action_id TEXT(24) NOT NULL REFERENCES automation_actions(id),
    target_action_id TEXT(24) NOT NULL REFERENCES automation_actions(id),
    PRIMARY KEY (source_action_id, target_action_id)
);
CREATE INDEX IF NOT EXISTS automation_action_edges_target_idx
    ON automation_action_edges (target_action_id);

-- One member's journey through one automation.
CREATE TABLE IF NOT EXISTS automation_runs (
    id TEXT PRIMARY KEY NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    automation_id TEXT(24) NOT NULL REFERENCES automations(id),
    -- Null once the member is deleted; the run stays as history.
    member_id TEXT(24) REFERENCES members(id) ON DELETE SET NULL,
    -- The address at entry. Historical record only — a send always re-reads
    -- the member's current address.
    member_email TEXT(191) NOT NULL
);
CREATE INDEX IF NOT EXISTS automation_runs_automation_idx ON automation_runs (automation_id, created_at);
CREATE INDEX IF NOT EXISTS automation_runs_member_idx ON automation_runs (member_id);
CREATE INDEX IF NOT EXISTS automation_runs_updated_idx ON automation_runs (updated_at);

CREATE TABLE IF NOT EXISTS automation_run_steps (
    id TEXT PRIMARY KEY NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    automation_run_id TEXT(24) NOT NULL REFERENCES automation_runs(id),
    automation_action_revision_id TEXT(24) NOT NULL REFERENCES automation_action_revisions(id),
    ready_at TEXT NOT NULL,
    step_attempts INTEGER UNSIGNED NOT NULL DEFAULT 0,
    started_at TEXT,
    finished_at TEXT,
    -- pending | finished | failed | automation disabled
    --         | member changed status | member unsubscribed
    status TEXT(50) NOT NULL DEFAULT 'pending',
    -- Claimed by one worker for the duration of an attempt. A lock older than
    -- the timeout is treated as abandoned.
    locked_by TEXT(191),
    locked_at TEXT
);
CREATE INDEX IF NOT EXISTS automation_run_steps_ready_idx
    ON automation_run_steps (status, ready_at, created_at, id);
CREATE INDEX IF NOT EXISTS automation_run_steps_run_idx
    ON automation_run_steps (automation_run_id, created_at);
CREATE INDEX IF NOT EXISTS automation_run_steps_updated_idx
    ON automation_run_steps (updated_at);

-- One row per automation email actually sent, which is where the per-action
-- sent/opened/clicked counts come from.
CREATE TABLE IF NOT EXISTS automated_email_recipients (
    id TEXT PRIMARY KEY NOT NULL,
    automated_email_id TEXT(24),
    automation_action_revision_id TEXT(24) REFERENCES automation_action_revisions(id),
    automation_run_step_id TEXT(24) REFERENCES automation_run_steps(id),
    member_id TEXT(24) NOT NULL,
    member_uuid TEXT(36) NOT NULL,
    member_email TEXT(191) NOT NULL,
    member_name TEXT(191),
    mailgun_message_id TEXT(1000),
    delivered_at TEXT,
    opened_at TEXT,
    clicked_at TEXT,
    track_opens INTEGER NOT NULL DEFAULT 0,
    track_clicks INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE INDEX IF NOT EXISTS automated_email_recipients_member_idx
    ON automated_email_recipients (member_id);
CREATE INDEX IF NOT EXISTS automated_email_recipients_revision_idx
    ON automated_email_recipients (automation_action_revision_id);

-- ============================================================================
-- automation_email_designs  (was 0022_automation_email_designs.sql)
-- ============================================================================

CREATE TABLE email_design_settings (
    id TEXT PRIMARY KEY,
    settings TEXT NOT NULL,
    created_at TEXT NOT NULL
);

-- ============================================================================
-- parity_workflows  (was the automation tracking part of 0028_parity_workflows.sql)
-- ============================================================================

CREATE TABLE automation_tracking (
 token TEXT PRIMARY KEY,
 revision_id TEXT NOT NULL REFERENCES automation_action_revisions(id),
 member_uuid TEXT NOT NULL,
 send_id TEXT NOT NULL DEFAULT '',
 opened_at TEXT,
 clicked_at TEXT,
 UNIQUE(revision_id,member_uuid,send_id)
);
CREATE TABLE automation_links (
 id TEXT PRIMARY KEY,
 revision_id TEXT NOT NULL REFERENCES automation_action_revisions(id),
 url TEXT NOT NULL,
 UNIQUE(revision_id,url)
);
CREATE TABLE automation_link_clicks (
 link_id TEXT NOT NULL REFERENCES automation_links(id),
 token TEXT NOT NULL REFERENCES automation_tracking(token),
 created_at TEXT NOT NULL,
 PRIMARY KEY(link_id,token)
);

-- legacy: 0009 apps 2155
-- Apps and background work: app installations and their manifest history,
-- email analytics jobs, gift reminders, email verification, and the last two
-- page-view UTM columns.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- parity_workflows  (was the apps and jobs part of 0028_parity_workflows.sql)
-- ============================================================================

CREATE TABLE gift_reminders (
 token TEXT PRIMARY KEY,
 due_at TEXT NOT NULL,
 sent_at TEXT,
 claimed_at TEXT,
 attempts INTEGER NOT NULL DEFAULT 0,
 last_error TEXT
);
CREATE TABLE email_verifications (
 token_hash TEXT PRIMARY KEY,
 resource_type TEXT NOT NULL,
 resource_id TEXT NOT NULL,
 field TEXT NOT NULL,
 value TEXT NOT NULL,
 expires_at TEXT NOT NULL
);
CREATE TABLE app_installations (
 id TEXT PRIMARY KEY,
 manifest TEXT NOT NULL,
 status TEXT NOT NULL DEFAULT 'active',
 created_at TEXT NOT NULL,
 updated_at TEXT NOT NULL
);
CREATE TABLE analytics_jobs (
 id TEXT PRIMARY KEY,
 email_id TEXT NOT NULL REFERENCES emails(id) ON DELETE CASCADE,
 begin_at TEXT NOT NULL,
 end_at TEXT NOT NULL,
 status TEXT NOT NULL DEFAULT 'pending',
 cursor TEXT,
 error TEXT,
 updated_at TEXT NOT NULL
);
ALTER TABLE page_views ADD COLUMN utm_term TEXT;
ALTER TABLE page_views ADD COLUMN utm_content TEXT;
ALTER TABLE app_installations ADD COLUMN app_id TEXT;
ALTER TABLE app_installations ADD COLUMN manifest_url TEXT;
ALTER TABLE app_installations ADD COLUMN digest TEXT;
ALTER TABLE app_installations ADD COLUMN revision INTEGER NOT NULL DEFAULT 0;
CREATE UNIQUE INDEX app_installations_app ON app_installations(app_id) WHERE status!='uninstalled';
CREATE TABLE app_manifest_history (
 id TEXT PRIMARY KEY,
 installation_id TEXT NOT NULL REFERENCES app_installations(id),
 manifest_url TEXT NOT NULL,
 manifest TEXT NOT NULL,
 digest TEXT NOT NULL,
 source TEXT NOT NULL,
 created_at TEXT NOT NULL
);
ALTER TABLE analytics_jobs ADD COLUMN attempts INTEGER NOT NULL DEFAULT 0;

-- legacy: 0010 click 7701
-- The Click connector: its connection row, outbox and the triggers that feed it.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- click_connector  (was 0038_click_connector.sql)
-- ============================================================================

-- Private connector state is deliberately outside settings and public APIs.
CREATE TABLE click_connection (
 id INTEGER PRIMARY KEY,
 config TEXT NOT NULL,
 capture INTEGER NOT NULL DEFAULT 0
);
INSERT INTO click_connection(id,config) VALUES(1,'null');
CREATE TABLE click_outbox (
 id VARCHAR(191) PRIMARY KEY,
 kind VARCHAR(50) NOT NULL,
 amount_minor BIGINT,
 currency VARCHAR(3),
 occurred_at VARCHAR(40) NOT NULL,
 state VARCHAR(20) NOT NULL DEFAULT 'pending',
 attempts INTEGER NOT NULL DEFAULT 0,
 available_at VARCHAR(40) NOT NULL,
 last_error VARCHAR(100)
);
CREATE INDEX click_outbox_due ON click_outbox(state,available_at);
CREATE TRIGGER click_member_created AFTER INSERT ON members
WHEN (1=1) AND (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES('member:' || NEW.id,'member_signup',NULL,NULL,COALESCE(NEW.created_at,datetime('now')),datetime('now'));
END;
CREATE TRIGGER click_subscription_created AFTER INSERT ON subscriptions
WHEN (NEW.status IN ('active','trialing')) AND (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES('subscription:' || NEW.id || ':start','subscription_started',NULL,NULL,COALESCE(NEW.created_at,datetime('now')),datetime('now'));
END;
CREATE TRIGGER click_subscription_active AFTER UPDATE ON subscriptions
WHEN (NEW.status IN ('active','trialing') AND COALESCE(OLD.status,'') NOT IN ('active','trialing')) AND (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES('subscription:' || lower(hex(randomblob(16))),'subscription_started',NULL,NULL,COALESCE(NEW.updated_at,datetime('now')),datetime('now'));
END;
CREATE TRIGGER click_subscription_cancelled AFTER UPDATE ON subscriptions
WHEN (NEW.status='canceled' AND COALESCE(OLD.status,'')<>'canceled') AND (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES('cancel:' || lower(hex(randomblob(16))),'subscription_cancelled',NULL,NULL,COALESCE(NEW.updated_at,datetime('now')),datetime('now'));
END;
CREATE TRIGGER click_payment AFTER INSERT ON members_payment_events
WHEN (NEW.amount>0) AND (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES('payment:' || NEW.id,'payment',NEW.amount,upper(NEW.currency),COALESCE(NEW.created_at,datetime('now')),datetime('now'));
END;
CREATE TRIGGER click_refund AFTER INSERT ON members_payment_events
WHEN (NEW.amount<0) AND (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES('refund:' || NEW.id,'refund',-NEW.amount,upper(NEW.currency),COALESCE(NEW.created_at,datetime('now')),datetime('now'));
END;
CREATE TRIGGER click_newsletter_sent AFTER INSERT ON email_recipients
WHEN (NEW.status='sent') AND (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES('sent:' || NEW.id,'newsletter_sent',NULL,NULL,COALESCE(NEW.created_at,datetime('now')),datetime('now'));
END;
CREATE TRIGGER click_newsletter_open AFTER UPDATE ON email_recipients
WHEN (NEW.opened_at IS NOT NULL AND OLD.opened_at IS NULL) AND (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES('open:' || NEW.id,'newsletter_open',NULL,NULL,COALESCE(NEW.opened_at,datetime('now')),datetime('now'));
END;
CREATE TRIGGER click_newsletter_click AFTER INSERT ON newsletter_clicks
WHEN (1=1) AND (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at)
 VALUES('click:' || NEW.link_id || ':' || NEW.member_uuid,'newsletter_click',NULL,NULL,COALESCE(NEW.created_at,datetime('now')),datetime('now'));
END;

-- ============================================================================
-- click_target  (was 0039_click_target.sql)
-- ============================================================================

-- A restored managed site may have a fresh analytics mapping. Never replay
-- pending records from its old website into the new mapping.
ALTER TABLE click_connection ADD COLUMN target_website VARCHAR(36) NOT NULL DEFAULT '';

-- ============================================================================
-- click_newsletters  (was 0040_click_newsletters.sql)
-- ============================================================================

-- Edition-bound newsletter facts; legacy facts remain explicitly unassigned.
ALTER TABLE newsletter_clicks ADD COLUMN email_id VARCHAR(24);
ALTER TABLE click_outbox ADD COLUMN edition_id VARCHAR(24) NOT NULL DEFAULT '';
ALTER TABLE click_outbox ADD COLUMN recipient_id VARCHAR(36) NOT NULL DEFAULT '';
DROP TRIGGER click_newsletter_sent;
DROP TRIGGER click_newsletter_open;
DROP TRIGGER click_newsletter_click;
CREATE TRIGGER click_newsletter_sent AFTER INSERT ON email_recipients
WHEN (NEW.status='sent') AND (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at,edition_id,recipient_id)
 VALUES('sent:' || NEW.id,'newsletter_sent',NULL,NULL,COALESCE(NEW.created_at,datetime('now')),datetime('now'),NEW.email_id,COALESCE(NEW.member_uuid,NEW.id));
END;
CREATE TRIGGER click_newsletter_open AFTER UPDATE ON email_recipients
WHEN (NEW.opened_at IS NOT NULL AND OLD.opened_at IS NULL) AND (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,amount_minor,currency,occurred_at,available_at,edition_id,recipient_id)
 VALUES('open:' || NEW.id,'newsletter_open',NULL,NULL,COALESCE(NEW.opened_at,datetime('now')),datetime('now'),NEW.email_id,COALESCE(NEW.member_uuid,NEW.id));
END;
CREATE TRIGGER click_newsletter_click AFTER INSERT ON newsletter_clicks
WHEN (SELECT capture FROM click_connection WHERE id=1)=1
BEGIN
 INSERT OR IGNORE INTO click_outbox(id,kind,occurred_at,available_at,edition_id,recipient_id)
 VALUES('click:' || CASE WHEN NEW.email_id IS NULL THEN '' ELSE NEW.email_id || ':' END || NEW.link_id || ':' || NEW.member_uuid,'newsletter_click',COALESCE(NEW.created_at,datetime('now')),datetime('now'),(SELECT CASE WHEN COUNT(DISTINCT r.email_id)=1 THEN MIN(r.email_id) ELSE '' END FROM email_recipients r JOIN emails e ON e.id=r.email_id JOIN newsletter_links l ON l.post_id=e.post_id WHERE l.id=NEW.link_id AND r.member_uuid=NEW.member_uuid AND r.status='sent' AND (NEW.email_id IS NULL OR e.id=NEW.email_id)),(SELECT CASE WHEN COUNT(DISTINCT r.email_id)=1 THEN MIN(r.member_uuid) ELSE '' END FROM email_recipients r JOIN emails e ON e.id=r.email_id JOIN newsletter_links l ON l.post_id=e.post_id WHERE l.id=NEW.link_id AND r.member_uuid=NEW.member_uuid AND r.status='sent' AND (NEW.email_id IS NULL OR e.id=NEW.email_id)));
END;

-- legacy: 0011 forms 3197
-- The Forms module.
--
-- Consolidated from earlier migrations. Each section below is one of them (or the
-- named part of one), unchanged and in the order it was first applied.

-- ============================================================================
-- forms  (was 0041_forms.sql)
-- ============================================================================

-- Forms: reusable contact-style forms, embedded in posts and pages by the
-- editor's form card, and the responses visitors send through them.
CREATE TABLE forms (
 id VARCHAR(24) PRIMARY KEY,
 name VARCHAR(191) NOT NULL,
 -- 'active' accepts responses; 'closed' renders a notice and refuses them.
 status VARCHAR(20) NOT NULL DEFAULT 'active',
 -- The field definitions, as JSON. See ghost_core::forms::Field.
 fields TEXT NOT NULL,
 submit_label VARCHAR(100) NOT NULL DEFAULT 'Send',
 success_message VARCHAR(500) NOT NULL DEFAULT '',
 -- Comma-separated addresses told about each response. Empty falls back to
 -- the site-wide list in forms_config.
 notify_emails VARCHAR(1000) NOT NULL DEFAULT '',
 created_at TEXT NOT NULL,
 updated_at TEXT NOT NULL
);

CREATE TABLE form_submissions (
 id VARCHAR(24) PRIMARY KEY,
 form_id VARCHAR(24) NOT NULL REFERENCES forms(id) ON DELETE CASCADE,
 -- The form's name when the response arrived, so a rename does not relabel
 -- history.
 form_name VARCHAR(191) NOT NULL,
 -- The answers, as JSON, each carrying the label it was asked under.
 data TEXT NOT NULL,
 -- 'new', 'read' or 'spam'.
 status VARCHAR(20) NOT NULL DEFAULT 'new',
 -- The single-use token this response spent. UNIQUE is what makes a replayed
 -- request fail instead of filing the same response twice.
 nonce VARCHAR(32) NOT NULL UNIQUE,
 ip VARCHAR(64),
 user_agent VARCHAR(300),
 page_path VARCHAR(500),
 member_id VARCHAR(24),
 created_at TEXT NOT NULL
);
CREATE INDEX form_submissions_form ON form_submissions(form_id, created_at);
CREATE INDEX form_submissions_status ON form_submissions(status, created_at);
CREATE INDEX form_submissions_created ON form_submissions(created_at);

-- Site-wide forms settings: one row. Kept out of `settings` so nothing here is
-- ever serialised by the settings APIs — `secret` signs the submission tokens.
CREATE TABLE forms_config (
 id INTEGER PRIMARY KEY,
 notify_enabled INTEGER NOT NULL DEFAULT 1,
 notify_emails VARCHAR(1000) NOT NULL DEFAULT '',
 store_ip INTEGER NOT NULL DEFAULT 1,
 retention_days INTEGER NOT NULL DEFAULT 0,
 secret VARCHAR(64) NOT NULL DEFAULT ''
);
INSERT INTO forms_config(id) VALUES(1);

-- ============================================================================
-- form_success_action  (was 0042_form_success_action.sql)
-- ============================================================================

-- What a form does once a response is accepted: show its message
-- ('message'), show the message with a link to a URL or file ('link'), or
-- send the visitor on to a URL ('redirect').
ALTER TABLE forms ADD COLUMN success_action VARCHAR(20) NOT NULL DEFAULT 'message';
ALTER TABLE forms ADD COLUMN success_url VARCHAR(2000) NOT NULL DEFAULT '';
ALTER TABLE forms ADD COLUMN success_link_label VARCHAR(100) NOT NULL DEFAULT '';

-- legacy: 0012 media 1858
-- The Media module.
--
-- The library itself is the filesystem: `content/images`, `content/media` and
-- `content/files` are the record of what exists, and the media manager reads
-- them directly. That is deliberate — an install that has been publishing for
-- years already has files there with no row to their name, and a table that
-- claimed to be the index would have been wrong about every one of them from
-- the moment it was created.
--
-- This table holds only what the filesystem cannot: the words put beside a
-- file. A file with nothing written about it has no row here at all, which is
-- the ordinary case.

CREATE TABLE media_meta (
 -- The stored path, family directory included: `images/2026/11/cover-ab12.jpg`.
 -- The key rather than a surrogate id, because the file is the thing being
 -- described and its path is what identifies it. Bounded by
 -- ghost_core::media::MAX_PATH, and only ever written in the form
 -- ghost_core::media::Location::path composes.
 path VARCHAR(400) PRIMARY KEY,
 -- Which of the three families the path begins with: 'images', 'media' or
 -- 'files'. Stored so the library can read every title for one family in a
 -- single query instead of filtering on a path prefix.
 kind VARCHAR(10) NOT NULL,
 -- A human name for the file, shown instead of the file name. Empty means
 -- "use the file name".
 title VARCHAR(191) NOT NULL DEFAULT '',
 -- Alternative text, for an image used in a post. Empty means none was
 -- written; it is not the same as a deliberately empty alt on a decorative
 -- image, and the editor's own card still owns that choice per use.
 alt VARCHAR(300) NOT NULL DEFAULT '',
 caption VARCHAR(500) NOT NULL DEFAULT '',
 created_at TEXT NOT NULL,
 updated_at TEXT NOT NULL
);

-- The library lists one family at a time, newest first.
CREATE INDEX media_meta_kind ON media_meta(kind);

-- legacy: 0013 seo 4243
-- ============================================================================
-- 0013_seo.sql — the SEO module's settings
-- ============================================================================
--
-- The module has **no table of its own**. The report it renders is computed
-- from `posts` every time it is asked for, so there is nothing to store and
-- nothing that can go stale; see crates/ghost-db/src/repos/seo.rs for why
-- that is the only honest arrangement. What is here is the seven settings
-- rows the module writes.
--
-- They are rows rather than absent keys because `SettingsCache::set` only
-- ever UPDATEs: a key with no row is refused as "unknown setting", so a site
-- that upgraded into this module would show a settings page whose Save button
-- always failed. The same keys are in `crates/ghost-db/assets/
-- default-settings.json` for a brand-new install; this file is what carries
-- them onto a database that already exists.
--
-- Every default reproduces the behaviour the site had before the module
-- existed, so applying this migration changes nothing on its own:
--
--   seo_structured_data      true   Ghost emits Open Graph, Twitter cards and
--                                   schema.org JSON-LD unless privacy config
--                                   turns structured data off.
--   seo_append_site_title    false  Ghost titles a post with its own title and
--                                   nothing appended. On, it becomes
--                                   "A post - My Site"; archives carry the
--                                   site title either way, which is Ghost's
--                                   own behaviour and not configurable.
--   seo_sitemap_images       true   Feature images are listed in the post and
--                                   page sitemaps, as Ghost does.
--   seo_noindex_tag_pages    false  A tag archive is a legitimate landing
--   seo_noindex_author_pages false  page; hiding one is a choice, not a fix.
--   seo_noindex_paged_pages  false  `follow` is kept in all three cases.
--   seo_referrer_policy      ''     Empty reads as Ghost's default,
--                                   `no-referrer-when-downgrade`, through
--                                   ghost_core::seo::referrer_policy, which
--                                   also refuses any value we do not offer.
--   seo_robots_txt           ''     Empty means "serve the built-in file",
--                                   which names the sitemap and disallows
--                                   only /ghost/ and the machinery. Anything
--                                   stored here replaces it completely.
--
-- `indexnow_api_key` is not here: it exists already from the initial schema.
-- Settings → SEO is simply the first screen that offers it.
--
-- The boolean rows carry type 'boolean' and the two text rows 'string',
-- because `SettingsCache` reads the stored type to decide how to parse the
-- value. A boolean stored as a string still reads correctly —
-- ghost_core::seo::flag accepts "true"/"false" for exactly that reason — but
-- the Admin API serializes settings from this column, so getting it wrong
-- would hand an API client a string where it expects a boolean.

INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'seo', k, v, 'boolean', datetime('now'), datetime('now')
FROM (
    SELECT 'seo_structured_data'      AS k, 'true'  AS v UNION ALL
    SELECT 'seo_append_site_title',         'false'      UNION ALL
    SELECT 'seo_sitemap_images',            'true'       UNION ALL
    SELECT 'seo_noindex_tag_pages',         'false'      UNION ALL
    SELECT 'seo_noindex_author_pages',      'false'      UNION ALL
    SELECT 'seo_noindex_paged_pages',       'false'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.key = defaults.k);

INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'seo', k, '', 'string', datetime('now'), datetime('now')
FROM (
    SELECT 'seo_referrer_policy' AS k UNION ALL
    SELECT 'seo_robots_txt'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.key = defaults.k);

-- legacy: 0014 multilingual 5576
-- ============================================================================
-- 0014_multilingual.sql — publishing in more than one language
-- ============================================================================
--
-- The port already had `posts.locale` and `users.locale` from the initial
-- schema (Ghost carries both and reads neither). Nothing wrote them and
-- nothing read them, so a site had exactly one language: the `locale`
-- setting, which chose which `<theme>/locales/*.json` to load. That is
-- internationalisation — one site, one language, translated theme strings.
--
-- What was missing to make it *multilingual* is here: a way to say which
-- language an entry is in, a way to say that two entries are the same thing
-- in different languages, and a language for a tag.
--
-- ---------------------------------------------------------------------------
-- posts.translation_group — "these are the same entry"
-- ---------------------------------------------------------------------------
--
-- Every translation of one entry shares a group id; an entry with no
-- translations has NULL. A column rather than a join table because the
-- question asked of it is always "what else is in this group", never
-- "what groups is this in" — an entry is one thing in one language, so the
-- relationship is genuinely single-valued and a join table would only add a
-- second row to keep consistent.
--
-- The id is minted from the first entry that gets a sibling, so it is an
-- ordinary 24-character ObjectID like every other id here. Nothing reads it
-- as a reference, so there is no foreign key: a group is whatever rows carry
-- the value, and deleting the last sibling leaves a harmless orphan group of
-- one rather than a dangling pointer.
--
-- ---------------------------------------------------------------------------
-- posts.locale — NULL means the default language
-- ---------------------------------------------------------------------------
--
-- Not backfilled, deliberately. The default language is the `locale`
-- *setting*, which SQL here cannot read, and writing today's value into
-- every row would freeze it: changing the publication language later would
-- silently relabel every existing post as a translation into the old one.
-- So NULL is read as "the site's default language" everywhere
-- (`ghost_core::locales`), and every existing post stays correct through a
-- change of default.
--
-- ---------------------------------------------------------------------------
-- tags.locale — NULL means every language
-- ---------------------------------------------------------------------------
--
-- A tag with no locale is shown in all of them, which is what a site wants
-- for something like `#featured` or a brand name. A tag with a locale
-- appears only in that language's archives and only in that language's tag
-- pickers — the third of the three issues this migration exists for.
--
-- ---------------------------------------------------------------------------
-- The settings rows
-- ---------------------------------------------------------------------------
--
-- `SettingsCache::set` only ever UPDATEs and refuses a key with no row, so a
-- settings screen for a brand-new key has a Save button that always fails.
-- These are the rows behind Settings → Languages.
--
--   locales_enabled               []    Languages besides the default. Empty
--                                       means a single-language site, which
--                                       is what every existing install is —
--                                       so applying this migration changes
--                                       nothing a visitor can see.
--   navigation_locales            {}    locale → navigation array, for the
--   secondary_navigation_locales  {}    languages that want their own menu.
--                                       A language absent from the map falls
--                                       back to the site-wide `navigation`,
--                                       so adding a language does not empty
--                                       its menu.
--   locale_hreflang             true    Emit the `rel=alternate hreflang`
--                                       block. On, because it is the whole
--                                       point of publishing translations: it
--                                       is how a search engine learns that
--                                       two URLs are one page in two
--                                       languages rather than duplicates.

ALTER TABLE posts ADD COLUMN translation_group TEXT(24);
CREATE INDEX IF NOT EXISTS posts_translation_group_idx ON posts (translation_group);
-- The locale column already exists; this is what makes "every German post"
-- cheap enough to run on an archive page.
CREATE INDEX IF NOT EXISTS posts_locale_idx ON posts (locale);

ALTER TABLE tags ADD COLUMN locale TEXT(6);

INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'multilingual', k, v, t, datetime('now'), datetime('now')
FROM (
    SELECT 'locales_enabled'              AS k, '[]'   AS v, 'array'   AS t UNION ALL
    SELECT 'navigation_locales',                 '{}',       'object'        UNION ALL
    SELECT 'secondary_navigation_locales',       '{}',       'object'        UNION ALL
    SELECT 'locale_hreflang',                    'true',     'boolean'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.key = defaults.k);

-- legacy: 0015 security 10771
-- ============================================================================
-- 0015_security.sql — the Security module's settings
-- ============================================================================
--
-- The module has **no table of its own**, and this time that is not a
-- preference but the point. Everything it reports already exists and already
-- has an owner: `sessions` is who is signed in, `brute` is who is locked out,
-- `api_keys` and `webhooks` are the ways in that are not a password, `invites`
-- is who has been offered one, `users` is who there is, and `actions` is the
-- audit log. A security report holding its own copy of any of that would be a
-- second answer to a question the database already answers, and the two would
-- disagree the first time somebody changed something by another route — at
-- which point the report would be telling an administrator that the site is
-- safe on the strength of a stale row. See
-- crates/ghost-db/src/repos/security.rs.
--
-- What is here is the eight `settings` rows the module writes. They are rows
-- rather than absent keys because `SettingsCache::set` only ever UPDATEs: a
-- key with no row is refused as "unknown setting", so a site that upgraded
-- into this module would show a settings page whose Save button always
-- failed. The same keys are in crates/ghost-db/assets/default-settings.json
-- for a brand-new install; this file is what carries them onto a database
-- that already exists.
--
-- `require_email_mfa` is not here: it exists already. Settings → Security is
-- simply the first screen that offers it, and the Security report the first
-- thing that says what it is worth.
--
-- ----------------------------------------------------------------------------
-- These defaults are not all "whatever the site did before"
-- ----------------------------------------------------------------------------
--
-- The SEO module's migration makes a point of every default reproducing the
-- prior behaviour, so that installing it changes nothing. That rule is right
-- for a module whose settings are editorial preferences and wrong for one
-- whose settings are defences: a hardening switch that ships off is hardening
-- nobody has. The line drawn here is **can this break a working site**, and
-- the reasoning for each is in ghost_core::security's module doc. In short:
--
--   security_headers                     true   `nosniff`, `SAMEORIGIN`,
--                                               `frame-ancestors 'self'`, a
--                                               referrer policy and `no-store`
--                                               on admin responses. The admin
--                                               is never framed by another
--                                               origin and never relies on
--                                               content sniffing, so there is
--                                               no configuration in which
--                                               these break it. CHANGES
--                                               BEHAVIOUR, safely.
--   security_admin_referrer_policy  same-origin An admin URL carries post and
--                                               member ids in its path. Only
--                                               values that never send a path
--                                               off-origin are offered.
--   security_hsts                        false  A browser holds the promise
--                                               for two years and cannot be
--                                               told to forget it quickly. A
--                                               site that later loses its
--                                               certificate is unreachable,
--                                               not merely insecure. Somebody
--                                               has to choose this.
--   security_trust_proxy                 true   Believe `X-Forwarded-For`.
--                                               This IS the old behaviour and
--                                               it is the one case where the
--                                               permissive default wins: off,
--                                               on a proxied site, every
--                                               visitor shares one rate-limit
--                                               budget and the site locks
--                                               itself out — and nothing
--                                               inside the process can tell
--                                               whether there is a proxy. The
--                                               report flags it as critical
--                                               instead, because served
--                                               directly it makes every
--                                               brute-force budget in the
--                                               application advisory.
--   security_private_fetch               true   Refuse to fetch a URL that
--                                               resolves inside this server's
--                                               own network. The only thing it
--                                               stops is a bookmark or embed
--                                               card reading localhost or a
--                                               cloud metadata service, which
--                                               the webmention receiver has
--                                               refused since it shipped.
--                                               CHANGES BEHAVIOUR, safely.
--   security_session_days                '7'    How long a staff session may
--                                               live. 7 is the `Max-Age` the
--                                               session cookie has always
--                                               carried, so a browser was
--                                               already dropping it on this
--                                               schedule; what changes is that
--                                               the row behind it expires too,
--                                               so an id copied out of the
--                                               database stops working when
--                                               the cookie would have.
--   security_session_idle_minutes        '0'    No idle timeout, which is what
--                                               the site did. On, it signs
--                                               somebody out of a tab they
--                                               left open — a real improvement
--                                               and somebody's choice.
--   security_min_password_length        '10'    Ghost's own minimum, and what
--                                               every password path in this
--                                               application already enforces.
--   security_revoke_on_password_change   true   Sign an account out of its
--                                               other sessions when its
--                                               password changes. Two of the
--                                               three password paths already
--                                               did this; the switch exists so
--                                               the behaviour is visible.
--
-- The three numeric settings are stored as **strings** with type 'string',
-- not as numbers. `ghost_core::security::choice` reduces whatever is stored to
-- one of the values the screen offered and falls back to the default
-- otherwise, so a hand-edited row cannot produce a one-character password
-- floor or a session that never expires; storing them as text keeps the form
-- post, the stored row and the offered list all the same shape, which is what
-- makes that reduction a single comparison rather than three.
--
-- The boolean rows carry type 'boolean' because `SettingsCache` reads the
-- stored type to decide how to parse the value, and the Admin API serializes
-- settings from that column — getting it wrong would hand an API client a
-- string where it expects a boolean.

INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'security', k, v, 'boolean', datetime('now'), datetime('now')
FROM (
    SELECT 'security_headers'                   AS k, 'true'  AS v UNION ALL
    SELECT 'security_hsts',                           'false'      UNION ALL
    SELECT 'security_trust_proxy',                    'true'       UNION ALL
    SELECT 'security_private_fetch',                  'true'       UNION ALL
    SELECT 'security_revoke_on_password_change',      'true'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.key = defaults.k);

INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'security', k, v, 'string', datetime('now'), datetime('now')
FROM (
    SELECT 'security_admin_referrer_policy' AS k, 'same-origin' AS v UNION ALL
    SELECT 'security_session_days',               '7'                UNION ALL
    SELECT 'security_session_idle_minutes',       '0'                UNION ALL
    SELECT 'security_min_password_length',        '10'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.key = defaults.k);

-- ----------------------------------------------------------------------------
-- Two things the module's own report would otherwise open by reporting
-- ----------------------------------------------------------------------------
--
-- Both are consequences of the session policy this module introduces, and
-- both are cheaper to fix once here than to show an administrator as a
-- finding they have to click.
--
-- A session belonging to a suspended account. Suspending somebody has never
-- revoked their sessions — `verify_password` refuses a new sign-in, but a
-- browser that was already signed in carried on — so a database arriving at
-- this migration may well hold one, and the module's `suspended_sessions`
-- finding is Critical. The admin now revokes on suspension; this clears what
-- was already there.
DELETE FROM sessions WHERE user_id IN (SELECT id FROM users WHERE status <> 'active');

-- A session whose user no longer exists. `sessions.user_id` has no foreign
-- key, so deleting a staff member has always left the rows behind.
DELETE FROM sessions WHERE user_id NOT IN (SELECT id FROM users);

-- legacy: 0016 firewall 6957
-- ============================================================================
-- 0016_firewall.sql — the firewall's rules, and the spam switches
-- ============================================================================
--
-- The Security module's first table, and the reason it needed one: unlike the
-- posture report — which is computed from sessions, keys, staff and settings
-- that already exist — a list of barred addresses is not derivable from
-- anything. Somebody has to write it down. See
-- crates/ghost-db/src/repos/firewall.rs.
--
-- ----------------------------------------------------------------------------
-- What a rule is
-- ----------------------------------------------------------------------------
--
--   action     'block' | 'allow'. An allow is an exception somebody wrote
--              deliberately and beats a block, so a hole can be punched in a
--              range. Anything unrecognised is read as 'block' by
--              ghost_core::firewall::Action::parse — the safe reading of a
--              row nobody can parse, because a corrupted rule that refuses a
--              request is visible and fixable and one that admits a request
--              is neither.
--
--   scope      'site' | 'admin'. A site rule covers the admin too; an admin
--              rule leaves the publication readable, which is the point of
--              having two. Anything unrecognised is read as 'admin' — the
--              narrower of the two, because a rule meant for /ghost/ that
--              instead took the site down would hurt a reader who did
--              nothing.
--
--   pattern    A single address or a CIDR range, v4 or v6, stored
--              **normalized** by ghost_core::firewall::Pattern — '10.0.0.0/8'
--              and never '10.1.2.3/8'. Normalizing on the way in is what lets
--              the unique index below mean "one rule per range": without it
--              the same range spelled two ways is two rules that cannot both
--              be right.
--
--   expires_at NULL for a permanent rule. Most blocks should not be: an
--              address that attacked the site in March is usually somebody
--              else's by June, and a blocklist nobody prunes eventually
--              refuses a customer. An expired rule is filtered out on read
--              and swept at boot.
--
--   hits /     Updated when a rule actually refuses somebody, so the screen
--   last_hit_at can show which rules are doing anything. Deliberately NOT on
--              the hot path for a rule that matches nothing: only a block
--              that fired costs a write.
--
-- The unique index is on (scope, pattern) rather than on pattern alone: the
-- same address can legitimately be barred from the admin and allowed on the
-- site. It does not include `action`, so saving an allow for a range that is
-- already blocked at the same scope *replaces* it rather than producing two
-- contradictory rules — which is what somebody changing their mind means.

CREATE TABLE IF NOT EXISTS firewall_rules (
    id TEXT PRIMARY KEY NOT NULL,
    action TEXT(10) NOT NULL DEFAULT 'block',
    scope TEXT(10) NOT NULL DEFAULT 'admin',
    pattern TEXT(60) NOT NULL,
    note TEXT(200) NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    created_by TEXT(24),
    expires_at TEXT,
    hits INTEGER NOT NULL DEFAULT 0,
    last_hit_at TEXT
);

CREATE UNIQUE INDEX IF NOT EXISTS firewall_rules_scope_pattern
    ON firewall_rules (scope, pattern);
-- Read on every request when the firewall is on, filtered by expiry.
CREATE INDEX IF NOT EXISTS firewall_rules_expires ON firewall_rules (expires_at);

-- ----------------------------------------------------------------------------
-- The switches
-- ----------------------------------------------------------------------------
--
-- **Every one of these ships off**, which is a different rule from the one
-- 0015_security.sql argued for. There, two defences shipped on because no
-- configuration existed in which they broke a working site. Each of these
-- refuses somebody, and a site that starts silently turning away signups or
-- requests because a module was installed has had a decision made for it that
-- it cannot see being made.
--
--   firewall_enabled             false  Enforce firewall_rules at all. The
--                                       admin screen turns it on when the
--                                       first rule is saved, so an empty
--                                       firewall costs nothing and the switch
--                                       is never the thing somebody forgot.
--   spam_block_disposable_email  false  Refuse member signups from the
--                                       built-in disposable-address list
--                                       (ghost_core::firewall::
--                                       DISPOSABLE_DOMAINS), on top of
--                                       whatever is in Settings → Membership
--                                       → Spam filters.
--   spam_block_user_agents       false  Refuse requests whose User-Agent
--                                       matches spam_blocked_user_agents.
--   spam_signup_same_origin      false  Require a member signup to carry this
--                                       site's origin, as the forms endpoint
--                                       already does. Off by default because
--                                       a site that embeds its signup form
--                                       elsewhere has a legitimate reason for
--                                       cross-origin signups.
--   spam_blocked_user_agents     ''     One fragment per line, matched
--                                       case-insensitively as a substring.
--                                       Fragments and not patterns: a regular
--                                       expression evaluated against a header
--                                       on every request is a denial of
--                                       service somebody can write into their
--                                       own settings by accident.

INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'security', k, 'false', 'boolean', datetime('now'), datetime('now')
FROM (
    SELECT 'firewall_enabled'            AS k UNION ALL
    SELECT 'spam_block_disposable_email'      UNION ALL
    SELECT 'spam_block_user_agents'           UNION ALL
    SELECT 'spam_signup_same_origin'
) AS defaults
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.key = defaults.k);

INSERT INTO settings (id, `group`, key, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'security', 'spam_blocked_user_agents', '', 'string', datetime('now'), datetime('now')
WHERE NOT EXISTS (SELECT 1 FROM settings s WHERE s.key = 'spam_blocked_user_agents');

-- legacy: 0017 backups 700
-- ============================================================================
-- 0017_backups.sql — when the site backs itself up
-- ============================================================================
--
-- Backups themselves are files under content/backups/ (see
-- crates/ghost-api/src/backups.rs), not rows: a backup has to survive the
-- database being replaced by an older one, which is what restoring does.
-- What lives here is only the schedule: 'off' | 'daily' | 'weekly' | 'monthly'.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'backups','backup_schedule','off','string',datetime('now'),datetime('now'));

-- legacy: 0018 permissions 1974
-- ============================================================================
-- 0018_permissions.sql — what each staff role is allowed to reach
-- ============================================================================
--
-- The Permissions module (Owner only, /ghost/permissions/) stores the whole
-- role × resource matrix in this single `settings` row as a JSON object:
--
--   {"administrator": {"modules": {"*": "edit"}, …}, "editor": {…}, …}
--
-- One row rather than a table, for the same reason SEO has no table: there is
-- nothing here to query, join or index. It is read whole on every request
-- that needs it — out of the in-memory `SettingsCache`, not the database —
-- and written whole by one screen. A `role_permissions` table would be three
-- joins to answer "may this person open this page", recomputed per request.
--
-- The value ships EMPTY, and that is deliberate. An empty object means "no
-- role has been given anything unusual", and every role falls back to
-- ghost_core::permissions::defaults(), which reproduces exactly what the
-- admin did before this module existed: Administrators reach everything,
-- Editors manage all content and tags but no modules, tools or settings,
-- Authors their own entries, Contributors their own drafts. Installing this
-- module changes nothing until the Owner changes something.
--
-- The row has to exist before it can be written: `SettingsCache::set` only
-- ever UPDATEs and answers "unknown setting" when no row is there, which
-- presents as a Save button that always fails.
--
-- The Owner is deliberately absent from the stored object. Every check
-- short-circuits to full access for them, so the one person who can repair a
-- mistake on that screen cannot be locked out of it by one.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'permissions','permissions','{}','object',datetime('now'),datetime('now'));

-- legacy: 0019 popups 3184
-- ============================================================================
-- 0019_popups.sql — popups, and the leads they capture
-- ============================================================================
--
-- Two tables, because they answer two different questions and are written at
-- very different rates: `popups` is edited by staff a few times a campaign,
-- and `popup_leads` gains a row every time a visitor hands over an address.
--
-- Why the counters live on `popups` rather than in an events table:
-- an impression happens on every matching page view, and a row per impression
-- would be the busiest table on the site to answer one number per popup. The
-- counters are incremented in place and are deliberately approximate — a lost
-- increment costs a decimal place on a conversion rate, and nothing else
-- reads them. A lead, by contrast, is a person who asked for something and
-- gets a row of its own.
--
-- `member_id` is nullable and is NOT a foreign key: a lead is the record of
-- somebody asking, and it has to survive the member being deleted — that is
-- the whole point of keeping it. It is filled in when the signup succeeded.
CREATE TABLE IF NOT EXISTS popups (
  id              TEXT PRIMARY KEY,
  name            TEXT NOT NULL,
  status          TEXT NOT NULL DEFAULT 'draft',   -- draft | live
  kind            TEXT NOT NULL DEFAULT 'modal',   -- modal | slide_in | bar
  heading         TEXT NOT NULL DEFAULT '',
  body            TEXT NOT NULL DEFAULT '',
  button_label    TEXT NOT NULL DEFAULT '',
  button_url      TEXT NOT NULL DEFAULT '',        -- blank when it captures an address
  success_message TEXT NOT NULL DEFAULT '',
  capture_email   INTEGER NOT NULL DEFAULT 1,
  capture_name    INTEGER NOT NULL DEFAULT 0,
  trigger_kind    TEXT NOT NULL DEFAULT 'delay',   -- delay | scroll | exit
  trigger_value   INTEGER NOT NULL DEFAULT 5,
  frequency       TEXT NOT NULL DEFAULT 'once',    -- once | days | always
  frequency_days  INTEGER NOT NULL DEFAULT 0,
  audience        TEXT NOT NULL DEFAULT 'logged_out',
  targeting       TEXT NOT NULL DEFAULT 'everywhere',
  paths           TEXT NOT NULL DEFAULT '',        -- one prefix per line
  starts_at       TEXT,
  ends_at         TEXT,
  impressions     INTEGER NOT NULL DEFAULT 0,
  submissions     INTEGER NOT NULL DEFAULT 0,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);

-- The public endpoint asks one question — "which popups are live?" — on
-- requests that are already hot, so that one question gets the index.
CREATE INDEX IF NOT EXISTS popups_status_idx ON popups (status);

CREATE TABLE IF NOT EXISTS popup_leads (
  id         TEXT PRIMARY KEY,
  popup_id   TEXT NOT NULL,
  email      TEXT NOT NULL,
  name       TEXT NOT NULL DEFAULT '',
  source_url TEXT NOT NULL DEFAULT '',
  member_id  TEXT,
  created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS popup_leads_popup_idx ON popup_leads (popup_id, created_at);
-- Finding whether this address already came through a given popup is what
-- stops one person being counted as ten conversions.
CREATE INDEX IF NOT EXISTS popup_leads_email_idx ON popup_leads (popup_id, email);

-- legacy: 0020 popup_surface 981
-- ============================================================================
-- 0020_popup_surface.sql — which KIND of page a popup belongs on
-- ============================================================================
--
-- 0019 could target paths and nothing else, which cannot express "every
-- post": Ghost's default permalink puts a post at `/slug/`, at the root and
-- beside the static pages, so there is no prefix that means "posts". This
-- column is the other half of the question — `any`, `posts`, `pages`,
-- `home` or `archives` — and it is ANDed with the path rules rather than
-- replacing them.
--
-- A separate migration rather than an edit to 0019 because 0019 has been
-- applied: sqlx checksums a migration, and changing one that has run makes
-- every later startup fail.
--
-- The default is `any`, so every popup created before this column existed
-- behaves exactly as it did.
ALTER TABLE popups ADD COLUMN surface TEXT NOT NULL DEFAULT 'any';

-- legacy: 0021 popup_settings 1655
-- ============================================================================
-- 0021_popup_settings.sql — Settings → Popups
-- ============================================================================
--
-- The Popups module's four site-wide settings. They have to exist as rows
-- before they can be written: `SettingsCache::set` only ever UPDATEs, and a
-- module with settings and no migration has a Save button that always fails.
--
-- Every value reproduces the module as it behaved before these settings
-- existed, so applying this changes nothing a visitor sees:
--
--   popups_enabled         true   the master switch — popups were always on
--   popups_hide_on_mobile  false  they always showed on phones
--   popups_cooldown_hours  0      no spacing between popups beyond each
--                                 popup's own frequency
--   popups_consent_text    ''     no note under the address field
--
-- `ghost_core::popups::SiteSettings::read` also treats a MISSING row as these
-- defaults, so a site that has not run this yet still shows its popups rather
-- than reading the absent master switch as "off".
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'popups','popups_enabled','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'popups','popups_hide_on_mobile','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'popups','popups_cooldown_hours','0','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'popups','popups_consent_text','','string',datetime('now'),datetime('now'));

-- legacy: 0022 image_settings 1658
-- ============================================================================
-- 0022_image_settings.sql — Settings → Images
-- ============================================================================
--
-- The Media module's optimisation settings, as rows so `SettingsCache::set`
-- has something to UPDATE.
--
--   images_optimize        false  the master switch. OFF, because turning it
--                                 on rewrites people's uploads, and that is a
--                                 decision somebody makes — not something an
--                                 upgrade does to them. With it off, uploads
--                                 are stored byte-for-byte as before.
--   images_max_dimension   2000   the longest side kept; Ghost's own figure
--   images_jpeg_quality    82     indistinguishable on screen, ~1/3 the bytes
--   images_strip_metadata  true   camera metadata, including GPS, removed
--
-- The last three only take effect once the first is on, and are the values
-- the settings screen recommends, so switching optimisation on does something
-- sensible without further choices.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'images','images_optimize','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'images','images_max_dimension','2000','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'images','images_jpeg_quality','82','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'images','images_strip_metadata','true','boolean',datetime('now'),datetime('now'));

-- legacy: 0023 cookies 4431
-- ============================================================================
-- 0023_cookies.sql — Cookie consent & privacy compliance
-- ============================================================================
--
-- Two tables and thirteen settings rows.
--
-- `cookie_declarations` is the site's list of the cookies it sets, beyond the
-- ones the CMS sets itself (those are `ghost_core::cookies::builtin_cookies`,
-- not rows, because they are what the code does rather than what somebody
-- typed). Visitors read it in the banner's preferences panel and wherever an
-- author places `<div data-cookie-declaration></div>`.
--
--   category    necessary | preferences | analytics | marketing
--   tracker_key the `ghost_core::cookies::TRACKERS` entry it was added from,
--               or '' when typed by hand. Lets the scan tell which trackers
--               are already declared.
--
-- `cookie_consents` is the proof-of-consent log — GDPR Art. 7(1) asks the site
-- to be able to show that somebody agreed. It is deliberately thin: no IP
-- address, no user agent, no member id. A row is a random id the visitor's
-- own browser generated (and can show them), what they chose, under which
-- revision of the banner, and when. That is enough to answer "did this
-- person agree?" and not enough to identify anybody.
--
--   action      accept_all | reject_all | custom | gpc | acknowledge
--   categories  comma list in fixed order, always starting `necessary`
--   revision    the `cookies_revision` the decision was made under
--   gpc         1 when the request carried Sec-GPC: 1
--
-- Rows older than `cookies_log_days` are deleted by the module itself.
CREATE TABLE IF NOT EXISTS cookie_declarations (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  provider    TEXT NOT NULL DEFAULT '',
  category    TEXT NOT NULL DEFAULT 'necessary',
  duration    TEXT NOT NULL DEFAULT '',
  purpose     TEXT NOT NULL DEFAULT '',
  tracker_key TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS cookie_consents (
  id         TEXT PRIMARY KEY,
  consent_id TEXT NOT NULL,
  action     TEXT NOT NULL,
  categories TEXT NOT NULL,
  revision   INTEGER NOT NULL DEFAULT 1,
  gpc        INTEGER NOT NULL DEFAULT 0,
  page       TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);

-- The figures read a window by date; the log's search reads by consent id;
-- the retention sweep deletes by date.
CREATE INDEX IF NOT EXISTS cookie_consents_created_idx ON cookie_consents (created_at);
CREATE INDEX IF NOT EXISTS cookie_consents_consent_idx ON cookie_consents (consent_id);

-- Settings → Cookies. The banner ships OFF: a consent banner is a promise the
-- site owner has to choose to make, so installing this changes nothing a
-- visitor sees. Every other default is the stricter reading of the law —
-- ask first, honour GPC, keep a record — so switching it on is enough.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'cookies','cookies_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_mode','opt_in','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_layout','box','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_message','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_policy_url','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_revision','1','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_expiry_months','12','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_honour_gpc','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_block_embeds','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_reopen','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_log','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'cookies','cookies_log_days','365','number',datetime('now'),datetime('now'));

-- legacy: 0024 site_search 3195
-- ============================================================================
-- 0024_site_search.sql — Tools → Search and Filtering
-- ============================================================================
--
-- One table and seventeen settings rows.
--
-- `search_queries` is the insights log: one row per search a visitor settled
-- on (the visitor script sends it after a pause or a click, not on every
-- keystroke). It holds the query in its normalised form and how many results
-- it found — no address, no cookie, no member id — and rows older than 90
-- days are deleted by the tool itself. A zero in `results` is the useful
-- part: it is a reader asking for something the site does not have.
--
-- Every setting reproduces the search as it was before this tool existed:
-- Ghost's Sodo Search, posts only, members-only posts listed by title and
-- excerpt, authors and tags shown. Applying this changes nothing a visitor
-- sees. `ghost_core::site_search::Settings::read` also treats a missing row
-- as that default.
CREATE TABLE IF NOT EXISTS search_queries (
  id         TEXT PRIMARY KEY,
  query      TEXT NOT NULL,
  results    INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS search_queries_created_idx ON search_queries (created_at);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'search','search_engine','string','sodo',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_include_pages','boolean','false',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_include_members','boolean','true',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_exclude_tags','string','',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_full_text','boolean','false',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_show_authors','boolean','true',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_show_tags','boolean','true',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_weight_title','number','8',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_weight_excerpt','number','4',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_weight_tags','number','3',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_weight_body','number','1',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_order','string','relevance',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_limit','number','20',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_synonyms','string','',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_placeholder','string','',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_shortcut','boolean','true',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'search','search_log','boolean','true',datetime('now'),datetime('now'));

-- legacy: 0025 ads 4396
-- ============================================================================
-- 0025_ads.sql — Tools → Advertising & Ad Management
-- ============================================================================
--
-- Three tables and five settings rows.
--
-- `ad_advertisers` — who an ad is for: the name on the report and an address
-- to send it to. An ad need not have one (house ads promote the site itself).
--
-- `ads` — one creative and everything that decides where it runs.
--   status     draft | live | paused
--   kind       image | text | code      (code = an ad network's tag)
--   placement  post_top | post_paragraph | post_bottom | sticky | slot
--   audience   everyone | visitors | free | not_paid
--   device     all | desktop | mobile   (decided in CSS, not by sniffing)
--   targeting  everywhere | only | except, over `rules`: one path prefix or
--              `tag:slug` per line
--   weight     relative share when several ads compete for one placement
--   max_*      caps; 0 means none. Checked against the running totals below.
--   cpm/cpc    prices in cents, for the revenue estimate only
--   impressions, clicks  running totals, so a cap is one column read rather
--              than a SUM over the daily table on every page view
--
-- `ad_daily` — the same two counts per ad per day, for the charts and the
-- advertiser report. One row per (ad, day), incremented in place.
--
-- An impression is counted by the visitor script once half the ad has been
-- on screen for a second (the IAB viewability rule), not when the page was
-- rendered, so a report does not sell ads nobody could have seen.
--
-- The settings ship OFF: no ad anywhere, no script, and /ads.txt keeps
-- answering 404 until somebody writes one.
CREATE TABLE IF NOT EXISTS ad_advertisers (
  id         TEXT PRIMARY KEY,
  name       TEXT NOT NULL,
  email      TEXT NOT NULL DEFAULT '',
  website    TEXT NOT NULL DEFAULT '',
  notes      TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ads (
  id              TEXT PRIMARY KEY,
  advertiser_id   TEXT,
  name            TEXT NOT NULL,
  status          TEXT NOT NULL DEFAULT 'draft',
  kind            TEXT NOT NULL DEFAULT 'image',
  placement       TEXT NOT NULL DEFAULT 'post_bottom',
  paragraph       INTEGER NOT NULL DEFAULT 3,
  slot            TEXT NOT NULL DEFAULT '',
  image           TEXT NOT NULL DEFAULT '',
  link            TEXT NOT NULL DEFAULT '',
  alt             TEXT NOT NULL DEFAULT '',
  headline        TEXT NOT NULL DEFAULT '',
  body            TEXT NOT NULL DEFAULT '',
  cta             TEXT NOT NULL DEFAULT '',
  code            TEXT NOT NULL DEFAULT '',
  audience        TEXT NOT NULL DEFAULT 'everyone',
  device          TEXT NOT NULL DEFAULT 'all',
  targeting       TEXT NOT NULL DEFAULT 'everywhere',
  rules           TEXT NOT NULL DEFAULT '',
  weight          INTEGER NOT NULL DEFAULT 1,
  starts_at       TEXT,
  ends_at         TEXT,
  max_impressions INTEGER NOT NULL DEFAULT 0,
  max_clicks      INTEGER NOT NULL DEFAULT 0,
  cpm_cents       INTEGER NOT NULL DEFAULT 0,
  cpc_cents       INTEGER NOT NULL DEFAULT 0,
  impressions     INTEGER NOT NULL DEFAULT 0,
  clicks          INTEGER NOT NULL DEFAULT 0,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);
-- The renderer asks one question per page: which ads are live.
CREATE INDEX IF NOT EXISTS ads_status_idx ON ads (status);
CREATE INDEX IF NOT EXISTS ads_advertiser_idx ON ads (advertiser_id);

CREATE TABLE IF NOT EXISTS ad_daily (
  ad_id       TEXT NOT NULL,
  day         TEXT NOT NULL,
  impressions INTEGER NOT NULL DEFAULT 0,
  clicks      INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (ad_id, day)
);
CREATE INDEX IF NOT EXISTS ad_daily_day_idx ON ad_daily (day);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'ads','ads_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ads','ads_label','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ads','ads_hide_paid','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ads','ads_max_in_content','3','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ads','ads_txt','','string',datetime('now'),datetime('now'));

-- legacy: 0026 workflows 3235
-- ============================================================================
-- 0026_workflows.sql — Tools → Workflow & Editorial Management
-- ============================================================================
--
-- Four tables and five settings rows. Nothing here duplicates a post: every
-- table is keyed by `post_id` and says only what the post itself cannot —
-- where it is in the editorial pipeline and what people said about it.
--
-- `workflow_items` — one row per post or page that has been placed on the
-- board. A draft with no row sits in the second stage (writing); scheduled
-- and published entries are shown by their own status, not by `stage`.
--   stage      a key from the `workflow_stages` setting
--   due_on     YYYY-MM-DD, or NULL
--   priority   low | normal | high | urgent
--
-- `workflow_checks` — the manual checklist's ticks, one row per item ticked.
--   check_key  a slug of the checklist line, so renaming a line resets it
--
-- `workflow_notes` — editorial notes: internal, never on the site.
--
-- `workflow_events` — the item's history: created, moved, assigned, noted.
--   kind       created | moved | assigned | due | priority | checked | note
--
-- The settings ship with the approval gate OFF: installing this changes no
-- one's ability to publish.
CREATE TABLE IF NOT EXISTS workflow_items (
  post_id     TEXT PRIMARY KEY,
  stage       TEXT NOT NULL,
  assignee_id TEXT,
  reviewer_id TEXT,
  due_on      TEXT,
  priority    TEXT NOT NULL DEFAULT 'normal',
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS workflow_items_assignee_idx ON workflow_items (assignee_id);
CREATE INDEX IF NOT EXISTS workflow_items_due_idx ON workflow_items (due_on);

CREATE TABLE IF NOT EXISTS workflow_checks (
  post_id   TEXT NOT NULL,
  check_key TEXT NOT NULL,
  done_by   TEXT NOT NULL DEFAULT '',
  done_at   TEXT NOT NULL,
  PRIMARY KEY (post_id, check_key)
);

CREATE TABLE IF NOT EXISTS workflow_notes (
  id         TEXT PRIMARY KEY,
  post_id    TEXT NOT NULL,
  author_id  TEXT NOT NULL,
  body       TEXT NOT NULL,
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS workflow_notes_post_idx ON workflow_notes (post_id, created_at);

CREATE TABLE IF NOT EXISTS workflow_events (
  id         TEXT PRIMARY KEY,
  post_id    TEXT NOT NULL,
  actor_id   TEXT NOT NULL,
  kind       TEXT NOT NULL,
  detail     TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS workflow_events_post_idx ON workflow_events (post_id, created_at);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'workflows','workflow_stages','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'workflows','workflow_require_approval','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'workflows','workflow_approval_stage','ready','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'workflows','workflow_admins_bypass','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'workflows','workflow_checklist','Facts checked\nLinks checked\nRead aloud once','string',datetime('now'),datetime('now'));

-- legacy: 0027 social_media 3692
-- ============================================================================
-- 0027_social_media.sql — Tools → Social → Social media
-- ============================================================================
--
-- The accounts this site posts to on other platforms, and every share it has
-- made or will make. Not the social web (ActivityPub), which lives in the
-- federation tables: that makes the site itself an account; this posts to
-- accounts the site holds elsewhere.
--
-- `social_accounts` — one connected account.
--   network      x | bluesky | mastodon | threads | linkedin | facebook |
--                telegram | discord
--   credentials  JSON of what that network needs (tokens, keys, ids). Kept
--                here and NOT in `settings`, because the settings APIs
--                serialize every row and these are secrets. Never sent back
--                to a browser.
--   auto_share   1 = share every newly published post
--   template     this account's own text template; '' uses the site's
--   status       untested | ok | error, from the last test or share
--
-- `social_shares` — one post shared to one account, once.
--   status       scheduled | queued | sending | sent | failed
--   trigger      auto (on publish) | manual (composed by staff)
--   send_at      when a scheduled share is due
--   remote_url   the post on the other platform, when it says where
--
-- Seven settings rows: the default template, campaign tags, hashtags, and
-- the share buttons under posts — which ship OFF.
CREATE TABLE IF NOT EXISTS social_accounts (
  id              TEXT PRIMARY KEY,
  network         TEXT NOT NULL,
  name            TEXT NOT NULL DEFAULT '',
  credentials     TEXT NOT NULL,
  auto_share      INTEGER NOT NULL DEFAULT 0,
  template        TEXT NOT NULL DEFAULT '',
  status          TEXT NOT NULL DEFAULT 'untested',
  last_error      TEXT NOT NULL DEFAULT '',
  last_checked_at TEXT,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS social_shares (
  id          TEXT PRIMARY KEY,
  account_id  TEXT NOT NULL,
  post_id     TEXT NOT NULL,
  body        TEXT NOT NULL,
  status      TEXT NOT NULL DEFAULT 'queued',
  trigger_kind TEXT NOT NULL DEFAULT 'manual',
  send_at     TEXT,
  sent_at     TEXT,
  remote_id   TEXT NOT NULL DEFAULT '',
  remote_url  TEXT NOT NULL DEFAULT '',
  error       TEXT NOT NULL DEFAULT '',
  attempts    INTEGER NOT NULL DEFAULT 0,
  created_by  TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS social_shares_status_idx ON social_shares (status, send_at);
CREATE INDEX IF NOT EXISTS social_shares_post_idx ON social_shares (post_id);
CREATE INDEX IF NOT EXISTS social_shares_created_idx ON social_shares (created_at);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'social','social_share_buttons','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'social','social_share_networks','x,facebook,linkedin,bluesky,threads,whatsapp,email,copy','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'social','social_share_position','bottom','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'social','social_share_label','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'social','social_default_template','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'social','social_utm','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'social','social_hashtags','false','boolean',datetime('now'),datetime('now'));

-- legacy: 0028 caching 2629
-- ============================================================================
-- 0028_caching.sql — Tools → Caching & Performance
-- ============================================================================
--
-- Twelve settings rows and one table.
--
-- The page cache itself is in memory, not here: a cached page is worth
-- keeping only as long as the process that rendered it, and a restart is
-- exactly when it should be empty. What is stored is the configuration —
-- every switch OFF, so installing this changes no response — and the CDN
-- connection.
--
-- `cdn_config` — one row (`id = 'default'`) for the CDN the site sits
-- behind, so the tool can tell it to forget pages when content changes.
--   provider  cloudflare (the only one, for now)
--   zone      the Cloudflare zone id
--   token     an API token with Zone → Cache Purge. A secret: kept here and
--             NOT in `settings`, which the settings APIs serialize. Never
--             sent back to a browser.
CREATE TABLE IF NOT EXISTS cdn_config (
  id         TEXT PRIMARY KEY,
  provider   TEXT NOT NULL DEFAULT 'cloudflare',
  zone       TEXT NOT NULL DEFAULT '',
  token      TEXT NOT NULL DEFAULT '',
  last_purge TEXT,
  last_error TEXT NOT NULL DEFAULT '',
  updated_at TEXT NOT NULL
);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'caching','cache_pages','boolean','false',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'caching','cache_ttl','number','300',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'caching','cache_max_pages','number','500',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'caching','cache_exclude','string','',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'caching','cache_browser_ttl','number','0',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'caching','cache_cdn_ttl','number','0',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'caching','cache_etag','boolean','false',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'caching','cache_gzip','boolean','false',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'caching','perf_lazy_images','boolean','false',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'caching','perf_speculation','string','off',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'caching','perf_preconnect','string','',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'caching','cache_cdn_auto_purge','boolean','false',datetime('now'),datetime('now'));

-- legacy: 0029 directory 4213
-- ============================================================================
-- 0029_directory.sql — Tools → Directory & Classified Listings
-- ============================================================================
--
-- Two tables and ten settings rows.
--
-- `directory_categories` — how listings are grouped on the public directory.
--   tint      one of the admin's tints, for the category's chip
--
-- `directory_listings` — one entry. Directory entries and classifieds share
-- the table; a classified has a price and an `expires_at`.
--   kind        directory | classified
--   status      pending | published | rejected | draft
--   description plain text; never stored as HTML. Blank lines become
--               paragraphs when it is shown, escaped.
--   price_type  none | fixed | negotiable | free | on_request
--   submitter_* who sent it from the public form (blank for staff entries).
--               Personal data: shown only to staff, never on the site.
--   views, contact_clicks  running counts, approximate by design
--
-- The settings ship with the public directory OFF and submissions OFF:
-- installing this adds no page to the site.
CREATE TABLE IF NOT EXISTS directory_categories (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  description TEXT NOT NULL DEFAULT '',
  tint        TEXT NOT NULL DEFAULT 'blue',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS directory_listings (
  id              TEXT PRIMARY KEY,
  slug            TEXT NOT NULL UNIQUE,
  title           TEXT NOT NULL,
  kind            TEXT NOT NULL DEFAULT 'directory',
  status          TEXT NOT NULL DEFAULT 'pending',
  category_id     TEXT,
  summary         TEXT NOT NULL DEFAULT '',
  description     TEXT NOT NULL DEFAULT '',
  image           TEXT NOT NULL DEFAULT '',
  website         TEXT NOT NULL DEFAULT '',
  email           TEXT NOT NULL DEFAULT '',
  phone           TEXT NOT NULL DEFAULT '',
  address         TEXT NOT NULL DEFAULT '',
  location        TEXT NOT NULL DEFAULT '',
  price_cents     INTEGER NOT NULL DEFAULT 0,
  price_type      TEXT NOT NULL DEFAULT 'none',
  keywords        TEXT NOT NULL DEFAULT '',
  featured        INTEGER NOT NULL DEFAULT 0,
  submitter_name  TEXT NOT NULL DEFAULT '',
  submitter_email TEXT NOT NULL DEFAULT '',
  member_id       TEXT,
  reject_reason   TEXT NOT NULL DEFAULT '',
  views           INTEGER NOT NULL DEFAULT 0,
  contact_clicks  INTEGER NOT NULL DEFAULT 0,
  expires_at      TEXT,
  published_at    TEXT,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS directory_listings_status_idx ON directory_listings (status, published_at);
CREATE INDEX IF NOT EXISTS directory_listings_category_idx ON directory_listings (category_id);
CREATE INDEX IF NOT EXISTS directory_listings_submitter_idx ON directory_listings (submitter_email, created_at);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'directory','directory_enabled','boolean','false',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'directory','directory_title','string','',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'directory','directory_intro','string','',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'directory','directory_submissions','boolean','false',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'directory','directory_members_only','boolean','false',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'directory','directory_moderate','boolean','true',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'directory','directory_classified_days','number','30',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'directory','directory_per_page','number','24',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'directory','directory_show_contact','boolean','true',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'directory','directory_currency','string','USD',datetime('now'),datetime('now'));

-- legacy: 0030 builder 3049
-- ============================================================================
-- 0030_builder.sql — Tools → Page Builder & Visual Editor
-- ============================================================================
--
-- Three tables and nine settings rows.
--
-- `builder_layouts` — one per post or page that has been opened in the
-- builder. The post's own Lexical content is never touched: while `active`
-- is 1 the site draws `html` instead of it, and switching it off brings the
-- original back.
--   data    the layout JSON, already rebuilt by ghost_core::builder::normalise
--   html    what ghost_core::builder::render made of it, kept so a page view
--           never re-renders; rebuilt on every save and on a settings change
--
-- `builder_revisions` — the previous `data` on every save, newest kept.
--
-- `builder_templates` — sections and whole pages saved for reuse.
--   kind    section | page
--
-- `enabled` ships ON: a site with no layouts looks exactly as it did.
CREATE TABLE IF NOT EXISTS builder_layouts (
  post_id     TEXT PRIMARY KEY REFERENCES posts(id) ON DELETE CASCADE,
  data        TEXT NOT NULL,
  html        TEXT NOT NULL,
  active      INTEGER NOT NULL DEFAULT 1,
  updated_by  TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS builder_revisions (
  id          TEXT PRIMARY KEY,
  post_id     TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
  data        TEXT NOT NULL,
  created_by  TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS builder_revisions_post_idx ON builder_revisions (post_id, created_at);

CREATE TABLE IF NOT EXISTS builder_templates (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  kind        TEXT NOT NULL DEFAULT 'section',
  data        TEXT NOT NULL,
  created_by  TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'builder','builder_enabled','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_post_types','all','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_who','everyone','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_container_width','1140','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_section_space','80','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_radius','8','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_palette',',#7c4dff,#15171a,#6b7280,#f5f5f7,#ffffff','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_heading_font','theme','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_animations','true','boolean',datetime('now'),datetime('now'));

-- legacy: 0031 builder_theme 2235
-- ============================================================================
-- 0031_builder_theme.sql — Page Builder: Theme Builder, global widgets, kit
-- ============================================================================
--
-- `builder_templates` becomes the home of every reusable layout: saved
-- sections and pages, global widgets, and the Theme Builder's headers,
-- footers, single-post templates and popups.
--   options   JSON: where a part applies, and how a popup opens
--             (ghost_core::builder::parts::PartOptions)
--   active    a Theme Builder part only runs while this is 1
--   html      the rendered layout, kept so a page view never re-renders
--
-- Eight new settings rows: fonts, the theme header/footer selectors the
-- Theme Builder hides, and maintenance mode (off by default).
ALTER TABLE builder_templates ADD COLUMN options TEXT NOT NULL DEFAULT '{}';
ALTER TABLE builder_templates ADD COLUMN active INTEGER NOT NULL DEFAULT 0;
ALTER TABLE builder_templates ADD COLUMN html TEXT NOT NULL DEFAULT '';
CREATE INDEX IF NOT EXISTS builder_templates_kind_idx ON builder_templates (kind, active);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'builder','builder_body_font','theme','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_google_fonts','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_custom_font_name','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_custom_font_url','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_theme_header_selector','#gh-head, .gh-head, .site-header, body > header, body > nav','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_theme_footer_selector','.gh-foot, .gh-footer, .site-footer, body > footer','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_maintenance','off','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'builder','builder_maintenance_page','','string',datetime('now'),datetime('now'));

-- legacy: 0032 ecom 12162
-- ============================================================================
-- 0032_ecom.sql — Tools → E-commerce & Online Stores
-- ============================================================================
--
-- The store: a catalogue, the people who buy from it and what they bought.
--
-- `ecom_products` — one product. Its description is edited in Koenig, so the
--   Lexical document is kept (to reopen) beside the HTML it renders to (to
--   show). `options` is JSON: up to three `{name, values[]}`; `images` is a
--   JSON array of URLs, the first one the product's main image; `tags` is a
--   comma-separated list.
--   status   active | draft | archived — only active is on the storefront
--
-- `ecom_variants` — what is actually sold. Every product has at least one;
--   a product without options has exactly one, titled "Default Title".
--   Money is integer minor units (cents). `inventory` only means anything
--   when `track_inventory` is on.
--
-- `ecom_collections` + `ecom_collection_products` — groupings. A manual
--   collection lists its products; a smart one (`kind = 'smart'`) holds
--   every product matching `rules` (JSON), and the join table is unused.
--
-- `ecom_customers` — keyed on email. Linked to a member when one exists.
--   Totals are computed from orders, never stored, so they cannot drift.
--
-- `ecom_orders` + `ecom_order_items` + `ecom_order_events` — an order is a
--   frozen copy: titles, prices and addresses are copied in at checkout, so
--   editing or deleting a product never rewrites history. The events table
--   is the order's timeline.
--   financial_status   pending | paid | partially_refunded | refunded | voided
--   fulfillment_status unfulfilled | fulfilled
--   status             open | archived | cancelled
--
-- `ecom_discounts` — codes. kind percent (value = whole percent) | fixed
--   (value = cents) | free_shipping.
--
-- `ecom_shipping_rates` — what checkout offers, filtered by country and by
--   the order's subtotal.
--
-- `ecom_carts` — a visitor's cart, keyed by the random token in its cookie.
--   One with an email and no order after an hour is an abandoned checkout.
--
-- The settings ship with the storefront OFF: installing this adds no page
-- to the site.
CREATE TABLE IF NOT EXISTS ecom_products (
  id                  TEXT PRIMARY KEY,
  handle              TEXT NOT NULL UNIQUE,
  title               TEXT NOT NULL,
  status              TEXT NOT NULL DEFAULT 'draft',
  description_lexical TEXT NOT NULL DEFAULT '',
  description_html    TEXT NOT NULL DEFAULT '',
  excerpt             TEXT NOT NULL DEFAULT '',
  vendor              TEXT NOT NULL DEFAULT '',
  product_type        TEXT NOT NULL DEFAULT '',
  tags                TEXT NOT NULL DEFAULT '',
  images              TEXT NOT NULL DEFAULT '[]',
  options             TEXT NOT NULL DEFAULT '[]',
  seo_title           TEXT NOT NULL DEFAULT '',
  seo_description     TEXT NOT NULL DEFAULT '',
  requires_shipping   INTEGER NOT NULL DEFAULT 1,
  taxable             INTEGER NOT NULL DEFAULT 1,
  featured            INTEGER NOT NULL DEFAULT 0,
  published_at        TEXT,
  created_at          TEXT NOT NULL,
  updated_at          TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ecom_products_status_idx ON ecom_products (status, published_at);

CREATE TABLE IF NOT EXISTS ecom_variants (
  id               TEXT PRIMARY KEY,
  product_id       TEXT NOT NULL,
  title            TEXT NOT NULL DEFAULT 'Default Title',
  option1          TEXT NOT NULL DEFAULT '',
  option2          TEXT NOT NULL DEFAULT '',
  option3          TEXT NOT NULL DEFAULT '',
  sku              TEXT NOT NULL DEFAULT '',
  barcode          TEXT NOT NULL DEFAULT '',
  price_cents      INTEGER NOT NULL DEFAULT 0,
  compare_at_cents INTEGER NOT NULL DEFAULT 0,
  cost_cents       INTEGER NOT NULL DEFAULT 0,
  track_inventory  INTEGER NOT NULL DEFAULT 1,
  inventory        INTEGER NOT NULL DEFAULT 0,
  allow_backorder  INTEGER NOT NULL DEFAULT 0,
  weight_grams     INTEGER NOT NULL DEFAULT 0,
  image            TEXT NOT NULL DEFAULT '',
  position         INTEGER NOT NULL DEFAULT 0,
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ecom_variants_product_idx ON ecom_variants (product_id, position);

CREATE TABLE IF NOT EXISTS ecom_collections (
  id              TEXT PRIMARY KEY,
  handle          TEXT NOT NULL UNIQUE,
  title           TEXT NOT NULL,
  description     TEXT NOT NULL DEFAULT '',
  image           TEXT NOT NULL DEFAULT '',
  kind            TEXT NOT NULL DEFAULT 'manual',
  rules           TEXT NOT NULL DEFAULT '[]',
  match_all       INTEGER NOT NULL DEFAULT 1,
  sort            TEXT NOT NULL DEFAULT 'manual',
  published       INTEGER NOT NULL DEFAULT 1,
  seo_title       TEXT NOT NULL DEFAULT '',
  seo_description TEXT NOT NULL DEFAULT '',
  position        INTEGER NOT NULL DEFAULT 0,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ecom_collection_products (
  collection_id TEXT NOT NULL,
  product_id    TEXT NOT NULL,
  position      INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (collection_id, product_id)
);
CREATE INDEX IF NOT EXISTS ecom_collection_products_product_idx ON ecom_collection_products (product_id);

CREATE TABLE IF NOT EXISTS ecom_customers (
  id                TEXT PRIMARY KEY,
  email             TEXT NOT NULL UNIQUE,
  first_name        TEXT NOT NULL DEFAULT '',
  last_name         TEXT NOT NULL DEFAULT '',
  phone             TEXT NOT NULL DEFAULT '',
  accepts_marketing INTEGER NOT NULL DEFAULT 0,
  note              TEXT NOT NULL DEFAULT '',
  tags              TEXT NOT NULL DEFAULT '',
  address           TEXT NOT NULL DEFAULT '{}',
  member_id         TEXT,
  created_at        TEXT NOT NULL,
  updated_at        TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ecom_orders (
  id                 TEXT PRIMARY KEY,
  number             INTEGER NOT NULL UNIQUE,
  token              TEXT NOT NULL UNIQUE,
  customer_id        TEXT,
  email              TEXT NOT NULL DEFAULT '',
  phone              TEXT NOT NULL DEFAULT '',
  status             TEXT NOT NULL DEFAULT 'open',
  financial_status   TEXT NOT NULL DEFAULT 'pending',
  fulfillment_status TEXT NOT NULL DEFAULT 'unfulfilled',
  currency           TEXT NOT NULL DEFAULT 'USD',
  subtotal_cents     INTEGER NOT NULL DEFAULT 0,
  discount_cents     INTEGER NOT NULL DEFAULT 0,
  shipping_cents     INTEGER NOT NULL DEFAULT 0,
  tax_cents          INTEGER NOT NULL DEFAULT 0,
  total_cents        INTEGER NOT NULL DEFAULT 0,
  refunded_cents     INTEGER NOT NULL DEFAULT 0,
  tax_included       INTEGER NOT NULL DEFAULT 0,
  discount_code      TEXT NOT NULL DEFAULT '',
  shipping_method    TEXT NOT NULL DEFAULT '',
  shipping_address   TEXT NOT NULL DEFAULT '{}',
  payment_method     TEXT NOT NULL DEFAULT 'manual',
  payment_ref        TEXT NOT NULL DEFAULT '',
  note               TEXT NOT NULL DEFAULT '',
  staff_note         TEXT NOT NULL DEFAULT '',
  tracking_company   TEXT NOT NULL DEFAULT '',
  tracking_number    TEXT NOT NULL DEFAULT '',
  tracking_url       TEXT NOT NULL DEFAULT '',
  source             TEXT NOT NULL DEFAULT 'web',
  restocked          INTEGER NOT NULL DEFAULT 0,
  paid_at            TEXT,
  fulfilled_at       TEXT,
  cancelled_at       TEXT,
  created_at         TEXT NOT NULL,
  updated_at         TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ecom_orders_created_idx ON ecom_orders (created_at);
CREATE INDEX IF NOT EXISTS ecom_orders_customer_idx ON ecom_orders (customer_id);
CREATE INDEX IF NOT EXISTS ecom_orders_email_idx ON ecom_orders (email);

CREATE TABLE IF NOT EXISTS ecom_order_items (
  id            TEXT PRIMARY KEY,
  order_id      TEXT NOT NULL,
  product_id    TEXT,
  variant_id    TEXT,
  title         TEXT NOT NULL,
  variant_title TEXT NOT NULL DEFAULT '',
  sku           TEXT NOT NULL DEFAULT '',
  image         TEXT NOT NULL DEFAULT '',
  unit_cents    INTEGER NOT NULL DEFAULT 0,
  quantity      INTEGER NOT NULL DEFAULT 1,
  total_cents   INTEGER NOT NULL DEFAULT 0,
  requires_shipping INTEGER NOT NULL DEFAULT 1,
  position      INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS ecom_order_items_order_idx ON ecom_order_items (order_id, position);
CREATE INDEX IF NOT EXISTS ecom_order_items_product_idx ON ecom_order_items (product_id);

CREATE TABLE IF NOT EXISTS ecom_order_events (
  id         TEXT PRIMARY KEY,
  order_id   TEXT NOT NULL,
  kind       TEXT NOT NULL,
  message    TEXT NOT NULL,
  actor      TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ecom_order_events_order_idx ON ecom_order_events (order_id, created_at);

CREATE TABLE IF NOT EXISTS ecom_discounts (
  id                 TEXT PRIMARY KEY,
  code               TEXT NOT NULL UNIQUE,
  kind               TEXT NOT NULL DEFAULT 'percent',
  value              INTEGER NOT NULL DEFAULT 0,
  min_subtotal_cents INTEGER NOT NULL DEFAULT 0,
  usage_limit        INTEGER NOT NULL DEFAULT 0,
  once_per_customer  INTEGER NOT NULL DEFAULT 0,
  used_count         INTEGER NOT NULL DEFAULT 0,
  active             INTEGER NOT NULL DEFAULT 1,
  starts_at          TEXT,
  ends_at            TEXT,
  created_at         TEXT NOT NULL,
  updated_at         TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ecom_shipping_rates (
  id                 TEXT PRIMARY KEY,
  name               TEXT NOT NULL,
  price_cents        INTEGER NOT NULL DEFAULT 0,
  min_subtotal_cents INTEGER NOT NULL DEFAULT 0,
  max_subtotal_cents INTEGER NOT NULL DEFAULT 0,
  countries          TEXT NOT NULL DEFAULT '',
  position           INTEGER NOT NULL DEFAULT 0,
  created_at         TEXT NOT NULL,
  updated_at         TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ecom_carts (
  id            TEXT PRIMARY KEY,
  email         TEXT NOT NULL DEFAULT '',
  items         TEXT NOT NULL DEFAULT '[]',
  discount_code TEXT NOT NULL DEFAULT '',
  order_id      TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ecom_carts_updated_idx ON ecom_carts (updated_at);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'ecom','ecom_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_store_name','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_currency','USD','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_tax_rate','0','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_tax_included','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_tax_shipping','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_pay_manual','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_pay_bank','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_bank_details','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_pay_stripe','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_per_page','24','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_low_stock','5','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_send_receipts','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_countries','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_require_phone','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_policy_refund','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_policy_shipping','','string',datetime('now'),datetime('now'));

-- legacy: 0033 ecom_downloads 2696
-- ============================================================================
-- 0033_ecom_downloads.sql — Tools → E-commerce: digital downloads
-- ============================================================================
--
-- `ecom_files` — a product's downloadable files. The bytes live outside
--   every public route, at `content/private/ecom/<stored>`; `stored` is the
--   row's own id, never anything a person typed. `filename` is what the
--   buyer's browser saves it as.
--
-- `ecom_products.download_limit` / `download_days` — per purchase: how many
--   downloads (0 = unlimited) and for how many days after payment (0 = no
--   end).
--
-- `ecom_downloads` — one grant per paid order line of a product with files.
--   It names the buyer by email; a download needs a signed-in member with
--   that email. The limit and end date are copied in at grant time, so
--   changing the product later does not rewrite what was sold.
--
-- `ecom_download_log` — every file served: who, when, from where.
CREATE TABLE IF NOT EXISTS ecom_files (
  id           TEXT PRIMARY KEY,
  product_id   TEXT NOT NULL,
  name         TEXT NOT NULL,
  filename     TEXT NOT NULL,
  stored       TEXT NOT NULL,
  size_bytes   INTEGER NOT NULL DEFAULT 0,
  content_type TEXT NOT NULL DEFAULT 'application/octet-stream',
  position     INTEGER NOT NULL DEFAULT 0,
  created_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ecom_files_product_idx ON ecom_files (product_id, position);

ALTER TABLE ecom_products ADD COLUMN download_limit INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ecom_products ADD COLUMN download_days INTEGER NOT NULL DEFAULT 0;

CREATE TABLE IF NOT EXISTS ecom_downloads (
  id               TEXT PRIMARY KEY,
  order_id         TEXT NOT NULL,
  order_item_id    TEXT NOT NULL UNIQUE,
  product_id       TEXT NOT NULL,
  title            TEXT NOT NULL,
  email            TEXT NOT NULL,
  member_id        TEXT,
  download_count   INTEGER NOT NULL DEFAULT 0,
  download_limit   INTEGER NOT NULL DEFAULT 0,
  expires_at       TEXT,
  revoked          INTEGER NOT NULL DEFAULT 0,
  last_download_at TEXT,
  created_at       TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ecom_downloads_email_idx ON ecom_downloads (email, created_at);
CREATE INDEX IF NOT EXISTS ecom_downloads_order_idx ON ecom_downloads (order_id);

CREATE TABLE IF NOT EXISTS ecom_download_log (
  id         TEXT PRIMARY KEY,
  grant_id   TEXT NOT NULL,
  file_id    TEXT NOT NULL,
  member_id  TEXT,
  ip         TEXT NOT NULL DEFAULT '',
  user_agent TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ecom_download_log_grant_idx ON ecom_download_log (grant_id, created_at);

-- legacy: 0034 ecom_paths 522
-- 0034_ecom_paths.sql — Tools → E-commerce: the store's public addresses.
--   ecom_base_path     where the store lives: `shop` → /shop/
--   ecom_product_path  what precedes a product's handle: `shop/products`
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'ecom','ecom_base_path','shop','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_product_path','shop/products','string',datetime('now'),datetime('now'));

-- legacy: 0035 repair_search_settings 1470
-- 0024 inserted the setting type into value and the default into type.
-- Match the malformed seed rows exactly so saved preferences are preserved.
UPDATE settings
SET value = type,
    type = CASE
        WHEN `key` IN ('search_include_pages', 'search_include_members', 'search_full_text',
                       'search_show_authors', 'search_show_tags', 'search_shortcut', 'search_log')
            THEN 'boolean'
        WHEN `key` IN ('search_weight_title', 'search_weight_excerpt', 'search_weight_tags',
                       'search_weight_body', 'search_limit')
            THEN 'number'
        ELSE 'string'
    END
WHERE `group` = 'search'
  AND (`key`, value, type) IN (
      ('search_engine', 'string', 'sodo'),
      ('search_include_pages', 'boolean', 'false'),
      ('search_include_members', 'boolean', 'true'),
      ('search_exclude_tags', 'string', ''),
      ('search_full_text', 'boolean', 'false'),
      ('search_show_authors', 'boolean', 'true'),
      ('search_show_tags', 'boolean', 'true'),
      ('search_weight_title', 'number', '8'),
      ('search_weight_excerpt', 'number', '4'),
      ('search_weight_tags', 'number', '3'),
      ('search_weight_body', 'number', '1'),
      ('search_order', 'string', 'relevance'),
      ('search_limit', 'number', '20'),
      ('search_synonyms', 'string', ''),
      ('search_placeholder', 'string', ''),
      ('search_shortcut', 'boolean', 'true'),
      ('search_log', 'boolean', 'true')
  );

-- legacy: 0036 repair_caching_directory_settings 1721
-- Repair only the reversed seed rows from 0028 and 0029. Leave correctly
-- stored site settings and all directory content intact.
UPDATE settings
SET value = type,
    type = CASE
        WHEN `key` IN ('directory_classified_days', 'directory_per_page', 'cache_ttl', 'cache_max_pages', 'cache_browser_ttl', 'cache_cdn_ttl')
            THEN 'number'
        WHEN `key` IN ('directory_enabled', 'directory_submissions', 'directory_members_only', 'directory_moderate', 'directory_show_contact', 'cache_pages', 'cache_etag', 'cache_gzip', 'perf_lazy_images', 'cache_cdn_auto_purge')
            THEN 'boolean'
        ELSE 'string'
    END
WHERE `group` IN ('caching', 'directory')
  AND (`key`, value, type) IN (
      ('directory_enabled', 'boolean', 'false'),
      ('directory_title', 'string', ''),
      ('directory_intro', 'string', ''),
      ('directory_submissions', 'boolean', 'false'),
      ('directory_members_only', 'boolean', 'false'),
      ('directory_moderate', 'boolean', 'true'),
      ('directory_classified_days', 'number', '30'),
      ('directory_per_page', 'number', '24'),
      ('directory_show_contact', 'boolean', 'true'),
      ('directory_currency', 'string', 'USD'),
      ('cache_pages', 'boolean', 'false'),
      ('cache_ttl', 'number', '300'),
      ('cache_max_pages', 'number', '500'),
      ('cache_exclude', 'string', ''),
      ('cache_browser_ttl', 'number', '0'),
      ('cache_cdn_ttl', 'number', '0'),
      ('cache_etag', 'boolean', 'false'),
      ('cache_gzip', 'boolean', 'false'),
      ('perf_lazy_images', 'boolean', 'false'),
      ('perf_speculation', 'string', 'off'),
      ('perf_preconnect', 'string', ''),
      ('cache_cdn_auto_purge', 'boolean', 'false')
  );

-- legacy: 0037 directory_paths 394
-- Keep existing directory URLs as the defaults for new and upgraded sites.
INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'directory','directory_base_path','directory','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'directory','directory_listing_path','','string',datetime('now'),datetime('now'));

-- legacy: 0038 ecom_page_size_default 188
-- Replace the original seed value and preserve page sizes saved by merchants.
UPDATE settings SET value = '10'
WHERE `key` = 'ecom_per_page' AND value = '24' AND created_at = updated_at;

-- legacy: 0039 directory_page_size_default 189
-- Replace the original seed value and preserve page sizes saved by staff.
UPDATE settings SET value = '10'
WHERE `key` = 'directory_per_page' AND value = '24' AND created_at = updated_at;

-- legacy: 0040 payment_providers 1417
CREATE TABLE IF NOT EXISTS ecom_payment_products (
    product_id TEXT PRIMARY KEY NOT NULL,
    polar_product TEXT NOT NULL DEFAULT '',
    gumroad_product TEXT NOT NULL DEFAULT '',
    FOREIGN KEY (product_id) REFERENCES ecom_products(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS ecom_hosted_payments (
    order_id TEXT PRIMARY KEY NOT NULL,
    provider VARCHAR(12) NOT NULL,
    product_id TEXT NOT NULL,
    checkout_id TEXT NOT NULL DEFAULT '',
    checkout_url TEXT NOT NULL DEFAULT '',
    receipt_id TEXT NULL,
    UNIQUE(provider, receipt_id),
    FOREIGN KEY (order_id) REFERENCES ecom_orders(id) ON DELETE CASCADE
);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'payments','payments_polar_api_key','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'payments','payments_polar_webhook_secret','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'payments','payments_polar_sandbox','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'payments','payments_polar_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'payments','payments_gumroad_api_key','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'payments','payments_gumroad_enabled','false','boolean',datetime('now'),datetime('now'));

-- legacy: 0041 admin_address 300
INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'core','admin_path','vuuut','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'core','admin_default_redirect','true','boolean',datetime('now'),datetime('now'));

-- legacy: 0042 ecom_product_links 865
-- ============================================================================
-- 0042_ecom_product_links.sql — Tools → E-commerce: a product's outside links
-- ============================================================================
--
-- `ecom_products.demo_url` — where a buyer can try a digital product before
--   paying (a theme's demo site, a template preview). The storefront shows a
--   "Live demo" button; themes read it as `demo_url`.
--
-- `ecom_products.purchase_url` — a direct checkout somewhere else (a Polar or
--   Gumroad product link). When set, the storefront's Buy now goes there in
--   place of the cart; themes read it as `purchase_url`.
--
-- Both are an http(s) URL or empty.
ALTER TABLE ecom_products ADD COLUMN demo_url TEXT NOT NULL DEFAULT '';
ALTER TABLE ecom_products ADD COLUMN purchase_url TEXT NOT NULL DEFAULT '';

-- legacy: 0043 dummies 1737
-- ============================================================================
-- 0043_dummies.sql — Tools → Dummy content: what it generated
-- ============================================================================
--
-- Dummy content is ordinary content (posts, tags, users, members, products,
-- menu links) made for demonstration. These two tables are the only record of
-- which rows are dummies, so they can be removed again without touching
-- anything a person wrote. Nothing else reads them.
--
-- `dummy_batches` — one generation request.
--   `label`      'full' (the one-click demo) or 'custom'.
--   `summary`    what was asked for, in words ("6 tags and 16 posts").
--   `created_by` the staff user who generated it.
--
-- `dummy_items` — one generated thing.
--   `kind`        tags | users | posts | pages | members | products | navigation
--   `item_id`     the row's id; for a menu link, `<setting key>|<url>`.
--   `fingerprint` the row's `updated_at` when it was made (for a menu link,
--                 its label). Removal deletes an item only while this still
--                 matches: anything edited since has become somebody's work.
CREATE TABLE IF NOT EXISTS dummy_batches (
  id          TEXT PRIMARY KEY,
  label       TEXT NOT NULL,
  summary     TEXT NOT NULL,
  created_by  TEXT,
  created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS dummy_items (
  id          TEXT PRIMARY KEY,
  batch_id    TEXT NOT NULL,
  kind        TEXT NOT NULL,
  item_id     TEXT NOT NULL,
  fingerprint TEXT NOT NULL,
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS dummy_items_batch_idx ON dummy_items (batch_id);
CREATE INDEX IF NOT EXISTS dummy_items_kind_idx ON dummy_items (kind, item_id);

-- legacy: 0044 directory_rich_listings 3358
-- ============================================================================
-- 0044_directory_rich_listings.sql — Tools → Directory: real listings
-- ============================================================================
--
-- What the popular directories (maps, city guides, review sites) ask a
-- business for, added to `directory_listings`:
--
--   description_lexical / description_html
--               the description written in the post editor (Koenig). The
--               old plain `description` stays, kept as the plain-text copy
--               search and cards read; a public submission still fills only
--               the plain text.
--   logo        an image address, like `image`.
--   gallery     more images, one address per line. `image` stays the main one.
--   region, postal_code, country
--               the rest of the postal address (`location` is the town).
--   latitude, longitude
--               decimal degrees as text, or empty.
--   booking_url, video_url
--               http(s) or empty.
--   hours       JSON object, day key (mon … sun) → `closed`, `24h`, or
--               `HH:MM-HH:MM` ranges separated by commas.
--   hours_note  one line ("Kitchen closes an hour earlier").
--   price_level 0 (not set) … 4 ($ … $$$$).
--   amenities, payments
--               comma-separated, from fixed lists in vuuut_core::directory.
--   socials     JSON object, network → profile address.
--   established a year, or empty.
--   seo_title, seo_description
--               the search-engine listing; empty falls back to the title and
--               the summary.
--
-- `directory_categories.image` — a picture for the category tile themes show.
ALTER TABLE directory_listings ADD COLUMN description_lexical TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN description_html TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN logo TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN gallery TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN region TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN postal_code TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN country TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN latitude TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN longitude TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN booking_url TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN video_url TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN hours TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN hours_note TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN price_level INTEGER NOT NULL DEFAULT 0;
ALTER TABLE directory_listings ADD COLUMN amenities TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN payments TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN socials TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN established TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN seo_title TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_listings ADD COLUMN seo_description TEXT NOT NULL DEFAULT '';
ALTER TABLE directory_categories ADD COLUMN image TEXT NOT NULL DEFAULT '';

-- legacy: 0045 lms 11015
-- ============================================================================
-- 0045_lms.sql — Tools → LMS & Online Courses
-- ============================================================================
--
-- Courses made of sections and lessons, sold or given to members, with
-- progress, quizzes, assignments, reviews and certificates. What LearnDash,
-- LifterLMS, Tutor LMS, Sensei and LearnPress have in common.
--
-- `lms_categories` — how courses are grouped in the catalogue.
--
-- `lms_courses` — one course.
--   status        draft | published | archived
--   access        open      anyone may read every lesson, no account needed
--                 free      free, but a member account enrols you
--                 members   any signed-in member; paid members only when
--                           `tier_ids` is `paid`
--                 tiers     members of one of `tier_ids` (comma list)
--                 paid      bought through the store: `product_id` is the
--                           e-commerce product that grants it when paid
--   description*  the editor's Lexical and HTML, and a plain copy for search
--   outcomes, requirements, audience  one item per line
--   sequential    lessons unlock in order
--   capacity      0 = unlimited seats
--   access_days   0 = lifetime access after enrolment
--   opens_at / closes_at  the enrolment window, or NULL
--
-- `lms_sections` — the course's chapters (LearnDash "sections", Tutor
-- "topics"), ordered.
--
-- `lms_lessons` — a lesson, quiz or assignment, in a section.
--   kind          lesson | quiz | assignment
--   preview       readable before enrolling
--   drip_days     unlocks this many days after enrolment (0 = at once)
--   attachments   one `label|address` per line
--   pass_mark, attempts (0 = unlimited), time_limit (minutes), shuffle,
--   reveal (show the right answers after a try) — quizzes
--   points        an assignment's maximum grade
--
-- `lms_questions` — a quiz's questions.
--   kind          single | multiple | truefalse | text
--   options       JSON [{"t": text, "c": correct}]
--   answer        accepted answers to a text question, `|`-separated
--
-- `lms_enrollments` — a member in a course. One row per pair.
--   status        active | completed | expired | cancelled
--   source        free | staff | purchase | tier
--   progress      0–100, recomputed whenever a lesson is completed
--   certificate_code  set on completion when certificates are on; it is the
--                 public verification address
--
-- `lms_progress` — a completed lesson. `lms_attempts` — a quiz try.
-- `lms_submissions` — an assignment handed in; staff grade it.
-- `lms_reviews` — a student's rating and review, one per course.
--
-- Ships switched off: no public catalogue until somebody turns it on.
CREATE TABLE IF NOT EXISTS lms_categories (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  description TEXT NOT NULL DEFAULT '',
  tint        TEXT NOT NULL DEFAULT 'blue',
  image       TEXT NOT NULL DEFAULT '',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS lms_courses (
  id                  TEXT PRIMARY KEY,
  slug                TEXT NOT NULL UNIQUE,
  title               TEXT NOT NULL,
  subtitle            TEXT NOT NULL DEFAULT '',
  description         TEXT NOT NULL DEFAULT '',
  description_lexical TEXT NOT NULL DEFAULT '',
  description_html    TEXT NOT NULL DEFAULT '',
  image               TEXT NOT NULL DEFAULT '',
  intro_video         TEXT NOT NULL DEFAULT '',
  category_id         TEXT,
  instructor_id       TEXT,
  level               TEXT NOT NULL DEFAULT 'all',
  language            TEXT NOT NULL DEFAULT '',
  duration_minutes    INTEGER NOT NULL DEFAULT 0,
  status              TEXT NOT NULL DEFAULT 'draft',
  access              TEXT NOT NULL DEFAULT 'free',
  price_cents         INTEGER NOT NULL DEFAULT 0,
  compare_cents       INTEGER NOT NULL DEFAULT 0,
  product_id          TEXT,
  tier_ids            TEXT NOT NULL DEFAULT '',
  outcomes            TEXT NOT NULL DEFAULT '',
  requirements        TEXT NOT NULL DEFAULT '',
  audience            TEXT NOT NULL DEFAULT '',
  keywords            TEXT NOT NULL DEFAULT '',
  featured            INTEGER NOT NULL DEFAULT 0,
  sequential          INTEGER NOT NULL DEFAULT 0,
  certificate         INTEGER NOT NULL DEFAULT 1,
  capacity            INTEGER NOT NULL DEFAULT 0,
  access_days         INTEGER NOT NULL DEFAULT 0,
  opens_at            TEXT,
  closes_at           TEXT,
  seo_title           TEXT NOT NULL DEFAULT '',
  seo_description     TEXT NOT NULL DEFAULT '',
  views               INTEGER NOT NULL DEFAULT 0,
  sort_order          INTEGER NOT NULL DEFAULT 0,
  published_at        TEXT,
  created_at          TEXT NOT NULL,
  updated_at          TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS lms_courses_status_idx ON lms_courses (status, published_at);
CREATE INDEX IF NOT EXISTS lms_courses_category_idx ON lms_courses (category_id);
CREATE INDEX IF NOT EXISTS lms_courses_product_idx ON lms_courses (product_id);

CREATE TABLE IF NOT EXISTS lms_sections (
  id          TEXT PRIMARY KEY,
  course_id   TEXT NOT NULL,
  title       TEXT NOT NULL,
  summary     TEXT NOT NULL DEFAULT '',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS lms_sections_course_idx ON lms_sections (course_id, sort_order);

CREATE TABLE IF NOT EXISTS lms_lessons (
  id               TEXT PRIMARY KEY,
  course_id        TEXT NOT NULL,
  section_id       TEXT,
  slug             TEXT NOT NULL,
  title            TEXT NOT NULL,
  kind             TEXT NOT NULL DEFAULT 'lesson',
  status           TEXT NOT NULL DEFAULT 'published',
  summary          TEXT NOT NULL DEFAULT '',
  content_lexical  TEXT NOT NULL DEFAULT '',
  content_html     TEXT NOT NULL DEFAULT '',
  video_url        TEXT NOT NULL DEFAULT '',
  duration_minutes INTEGER NOT NULL DEFAULT 0,
  preview          INTEGER NOT NULL DEFAULT 0,
  drip_days        INTEGER NOT NULL DEFAULT 0,
  attachments      TEXT NOT NULL DEFAULT '',
  pass_mark        INTEGER NOT NULL DEFAULT 70,
  attempts         INTEGER NOT NULL DEFAULT 0,
  time_limit       INTEGER NOT NULL DEFAULT 0,
  shuffle          INTEGER NOT NULL DEFAULT 0,
  reveal           INTEGER NOT NULL DEFAULT 1,
  points           INTEGER NOT NULL DEFAULT 100,
  sort_order       INTEGER NOT NULL DEFAULT 0,
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL,
  UNIQUE (course_id, slug)
);
CREATE INDEX IF NOT EXISTS lms_lessons_section_idx ON lms_lessons (section_id, sort_order);

CREATE TABLE IF NOT EXISTS lms_questions (
  id          TEXT PRIMARY KEY,
  lesson_id   TEXT NOT NULL,
  kind        TEXT NOT NULL DEFAULT 'single',
  prompt      TEXT NOT NULL,
  options     TEXT NOT NULL DEFAULT '',
  answer      TEXT NOT NULL DEFAULT '',
  explanation TEXT NOT NULL DEFAULT '',
  points      INTEGER NOT NULL DEFAULT 1,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS lms_questions_lesson_idx ON lms_questions (lesson_id, sort_order);

CREATE TABLE IF NOT EXISTS lms_enrollments (
  id               TEXT PRIMARY KEY,
  course_id        TEXT NOT NULL,
  member_id        TEXT NOT NULL,
  status           TEXT NOT NULL DEFAULT 'active',
  source           TEXT NOT NULL DEFAULT 'free',
  order_id         TEXT,
  progress         INTEGER NOT NULL DEFAULT 0,
  last_lesson_id   TEXT,
  certificate_code TEXT,
  enrolled_at      TEXT NOT NULL,
  completed_at     TEXT,
  expires_at       TEXT,
  last_active_at   TEXT,
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL,
  UNIQUE (course_id, member_id)
);
CREATE INDEX IF NOT EXISTS lms_enrollments_member_idx ON lms_enrollments (member_id);
CREATE INDEX IF NOT EXISTS lms_enrollments_cert_idx ON lms_enrollments (certificate_code);

CREATE TABLE IF NOT EXISTS lms_progress (
  id            TEXT PRIMARY KEY,
  enrollment_id TEXT NOT NULL,
  lesson_id     TEXT NOT NULL,
  completed_at  TEXT NOT NULL,
  UNIQUE (enrollment_id, lesson_id)
);

CREATE TABLE IF NOT EXISTS lms_attempts (
  id            TEXT PRIMARY KEY,
  enrollment_id TEXT NOT NULL,
  lesson_id     TEXT NOT NULL,
  score         INTEGER NOT NULL DEFAULT 0,
  points        INTEGER NOT NULL DEFAULT 0,
  max_points    INTEGER NOT NULL DEFAULT 0,
  passed        INTEGER NOT NULL DEFAULT 0,
  answers       TEXT NOT NULL DEFAULT '',
  started_at    TEXT,
  submitted_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS lms_attempts_idx ON lms_attempts (enrollment_id, lesson_id);

CREATE TABLE IF NOT EXISTS lms_submissions (
  id            TEXT PRIMARY KEY,
  enrollment_id TEXT NOT NULL,
  lesson_id     TEXT NOT NULL,
  body          TEXT NOT NULL DEFAULT '',
  link          TEXT NOT NULL DEFAULT '',
  status        TEXT NOT NULL DEFAULT 'submitted',
  grade         INTEGER NOT NULL DEFAULT 0,
  feedback      TEXT NOT NULL DEFAULT '',
  submitted_at  TEXT NOT NULL,
  reviewed_at   TEXT,
  reviewed_by   TEXT,
  UNIQUE (enrollment_id, lesson_id)
);
CREATE INDEX IF NOT EXISTS lms_submissions_status_idx ON lms_submissions (status, submitted_at);

CREATE TABLE IF NOT EXISTS lms_reviews (
  id          TEXT PRIMARY KEY,
  course_id   TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  rating      INTEGER NOT NULL DEFAULT 5,
  title       TEXT NOT NULL DEFAULT '',
  body        TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'published',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL,
  UNIQUE (course_id, member_id)
);
CREATE INDEX IF NOT EXISTS lms_reviews_course_idx ON lms_reviews (course_id, status);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'lms','lms_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'lms','lms_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'lms','lms_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'lms','lms_base_path','courses','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'lms','lms_per_page','12','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'lms','lms_currency','USD','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'lms','lms_reviews','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'lms','lms_moderate_reviews','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'lms','lms_certificates','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'lms','lms_certificate_signer','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'lms','lms_show_students','true','boolean',datetime('now'),datetime('now'));

-- legacy: 0046 booking 8508
-- ============================================================================
-- 0046_booking.sql — Tools → Booking & Appointment Scheduling
-- ============================================================================
--
-- What Calendly, Acuity, Bookly, Amelia, SimplyBook and Square Appointments
-- have in common: services with a length and a price, the people who give
-- them and their weekly hours, time off, and bookings made on the site.
--
-- `booking_categories` — how services are grouped on the booking page.
--
-- `booking_services` — something that can be booked.
--   duration_minutes, buffer_before, buffer_after   in minutes
--   slot_interval   minutes between start times; 0 = the service's length
--   capacity        1 = an appointment; more = a class or group session
--   location_type   in_person | video | phone | customer (at their address)
--   payment         none (free or pay later) | onsite (pay at the visit) |
--                   online (Stripe at booking; the slot is held meanwhile)
--   staff_mode      any (first free person) | choose (the customer picks)
--   approval        bookings wait for staff to confirm
--   min_notice      minutes before a slot that it can still be booked
--   max_advance     days ahead that can be booked
--   external_url    book on another system (Calendly, Acuity, Cal.com…);
--                   the site links there instead of taking the booking
--   questions       JSON [{"label","kind","required"}] asked on the form
--   status          active | hidden (bookable by link only) | draft
--
-- `booking_staff` — a person (or a room, a court, a chair) that is booked.
--   hours           JSON week, day key → `closed` | `24h` | `HH:MM-HH:MM,…`
--                   (vuuut_core::directory::Hours); empty days use the
--                   business hours from settings
--
-- `booking_service_staff` — who gives what.
-- `booking_time_off` — a blocked span (UTC), for one person or, with no
--   staff_id, for the whole business (holidays).
--
-- `booking_bookings` — one booking.
--   ref             short public reference (BK-7H2Q-9XKM)
--   token           secret for the customer's manage page
--   starts_at, ends_at   UTC, the service time without buffers
--   status          awaiting_payment | pending | confirmed | completed |
--                   cancelled | no_show
--   payment_status  none | unpaid | paid | refunded
--   answers         JSON [{"label","value"}]
--   timezone        the customer's, for showing times back to them
--
-- Ships switched off: no booking page until somebody turns it on.
CREATE TABLE IF NOT EXISTS booking_categories (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  description TEXT NOT NULL DEFAULT '',
  tint        TEXT NOT NULL DEFAULT 'blue',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS booking_services (
  id                  TEXT PRIMARY KEY,
  slug                TEXT NOT NULL UNIQUE,
  name                TEXT NOT NULL,
  category_id         TEXT,
  summary             TEXT NOT NULL DEFAULT '',
  description         TEXT NOT NULL DEFAULT '',
  description_lexical TEXT NOT NULL DEFAULT '',
  description_html    TEXT NOT NULL DEFAULT '',
  image               TEXT NOT NULL DEFAULT '',
  tint                TEXT NOT NULL DEFAULT 'blue',
  duration_minutes    INTEGER NOT NULL DEFAULT 60,
  buffer_before       INTEGER NOT NULL DEFAULT 0,
  buffer_after        INTEGER NOT NULL DEFAULT 0,
  slot_interval       INTEGER NOT NULL DEFAULT 0,
  capacity            INTEGER NOT NULL DEFAULT 1,
  price_cents         INTEGER NOT NULL DEFAULT 0,
  payment             TEXT NOT NULL DEFAULT 'none',
  location_type       TEXT NOT NULL DEFAULT 'in_person',
  location            TEXT NOT NULL DEFAULT '',
  staff_mode          TEXT NOT NULL DEFAULT 'any',
  approval            INTEGER NOT NULL DEFAULT 0,
  min_notice          INTEGER NOT NULL DEFAULT 120,
  max_advance         INTEGER NOT NULL DEFAULT 60,
  external_url        TEXT NOT NULL DEFAULT '',
  questions           TEXT NOT NULL DEFAULT '',
  status              TEXT NOT NULL DEFAULT 'active',
  featured            INTEGER NOT NULL DEFAULT 0,
  seo_title           TEXT NOT NULL DEFAULT '',
  seo_description     TEXT NOT NULL DEFAULT '',
  sort_order          INTEGER NOT NULL DEFAULT 0,
  created_at          TEXT NOT NULL,
  updated_at          TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS booking_services_status_idx ON booking_services (status, sort_order);

CREATE TABLE IF NOT EXISTS booking_staff (
  id          TEXT PRIMARY KEY,
  slug        TEXT NOT NULL UNIQUE,
  name        TEXT NOT NULL,
  title       TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  bio         TEXT NOT NULL DEFAULT '',
  photo       TEXT NOT NULL DEFAULT '',
  tint        TEXT NOT NULL DEFAULT 'blue',
  hours       TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'active',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS booking_service_staff (
  service_id  TEXT NOT NULL,
  staff_id    TEXT NOT NULL,
  PRIMARY KEY (service_id, staff_id)
);

CREATE TABLE IF NOT EXISTS booking_time_off (
  id          TEXT PRIMARY KEY,
  staff_id    TEXT,
  starts_at   TEXT NOT NULL,
  ends_at     TEXT NOT NULL,
  reason      TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS booking_time_off_idx ON booking_time_off (starts_at, ends_at);

CREATE TABLE IF NOT EXISTS booking_bookings (
  id             TEXT PRIMARY KEY,
  ref            TEXT NOT NULL UNIQUE,
  token          TEXT NOT NULL UNIQUE,
  service_id     TEXT NOT NULL,
  staff_id       TEXT,
  starts_at      TEXT NOT NULL,
  ends_at        TEXT NOT NULL,
  seats          INTEGER NOT NULL DEFAULT 1,
  status         TEXT NOT NULL DEFAULT 'confirmed',
  name           TEXT NOT NULL,
  email          TEXT NOT NULL,
  phone          TEXT NOT NULL DEFAULT '',
  notes          TEXT NOT NULL DEFAULT '',
  answers        TEXT NOT NULL DEFAULT '',
  timezone       TEXT NOT NULL DEFAULT '',
  price_cents    INTEGER NOT NULL DEFAULT 0,
  payment_status TEXT NOT NULL DEFAULT 'none',
  payment_ref    TEXT NOT NULL DEFAULT '',
  member_id      TEXT,
  source         TEXT NOT NULL DEFAULT 'site',
  cancel_reason  TEXT NOT NULL DEFAULT '',
  internal_note  TEXT NOT NULL DEFAULT '',
  reminded_at    TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS booking_bookings_time_idx ON booking_bookings (starts_at, status);
CREATE INDEX IF NOT EXISTS booking_bookings_staff_idx ON booking_bookings (staff_id, starts_at);
CREATE INDEX IF NOT EXISTS booking_bookings_email_idx ON booking_bookings (email);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'booking','booking_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_base_path','book','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_timezone','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_hours','{"mon":"09:00-17:00","tue":"09:00-17:00","wed":"09:00-17:00","thu":"09:00-17:00","fri":"09:00-17:00","sat":"closed","sun":"closed"}','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_cancel_hours','24','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_reminder_hours','24','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_currency','USD','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_require_phone','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_terms','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'booking','booking_address','','string',datetime('now'),datetime('now'));

-- legacy: 0047 properties 9088
-- ============================================================================
-- 0047_properties.sql — Tools → Real Estate & Property Listings
-- ============================================================================
--
-- What Estatik, Easy Property Listings and Essential Real Estate have in
-- common: properties for sale or to rent, the types they are grouped by,
-- the agents they are listed by, and the enquiries visitors send.
-- The rules for every column are `vuuut_core::properties`.
--
-- `property_types` — House, Apartment, Land… how the catalogue is browsed.
--
-- `property_agents` — the person (or branch, or landlord) a property is
--   listed by. status: active | hidden (kept, not shown on the site).
--
-- `properties` — one property.
--   status           draft | published | archived  (is it on the site)
--   purpose          sale | rent
--   market           available | under_offer | sold | let  (where it is in
--                    the market; a sold house usually stays on the site)
--   price_cents      hundredths of the site currency; 0 or price_poa = 1
--                    shows "Price on application"
--   price_prefix     "" | Offers over | Guide price | From | …
--   rent_period      month | week | year | night ("" for a sale)
--   deposit_cents, service_charge_cents (a month), tax_cents (a year)
--   gallery          newline-separated photo URLs after the cover `image`
--   area, lot_area   whole numbers in the site's unit (properties_area_unit)
--   half_baths       counted apart, as US listings show them (3.5 baths)
--   features         comma-separated keys from vuuut_core::properties::FEATURES
--   extra_features   free lines the list does not have
--   floor_plans      JSON [{"title","image","size"}]
--   open_houses      JSON [{"date":"YYYY-MM-DD","start":"HH:MM","end":"HH:MM"}]
--   hide_address     show the street to staff only; the city still shows
--   enquiries        how many enquiries this property has had
--
-- `property_enquiries` — what visitors send from a property page.
--   kind             info | viewing
--   status           new | contacted | viewing | closed | spam
--   preferred_date   YYYY-MM-DD for a viewing; preferred_time
--                    morning | afternoon | evening | any
--   This is personal data: staff (Editor and above) only, never public.
--
-- Ships switched off: no public catalogue until somebody turns it on.

CREATE TABLE IF NOT EXISTS property_types (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  description TEXT NOT NULL DEFAULT '',
  image       TEXT NOT NULL DEFAULT '',
  tint        TEXT NOT NULL DEFAULT 'blue',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS property_agents (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  title       TEXT NOT NULL DEFAULT '',
  agency      TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  mobile      TEXT NOT NULL DEFAULT '',
  photo       TEXT NOT NULL DEFAULT '',
  bio         TEXT,
  website     TEXT NOT NULL DEFAULT '',
  license     TEXT NOT NULL DEFAULT '',
  languages   TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'active',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS properties (
  id                   TEXT PRIMARY KEY,
  slug                 TEXT NOT NULL UNIQUE,
  title                TEXT NOT NULL,
  status               TEXT NOT NULL DEFAULT 'draft',
  purpose              TEXT NOT NULL DEFAULT 'sale',
  market               TEXT NOT NULL DEFAULT 'available',
  type_id              TEXT,
  agent_id             TEXT,
  reference            TEXT NOT NULL DEFAULT '',
  price_cents          INTEGER NOT NULL DEFAULT 0,
  price_poa            INTEGER NOT NULL DEFAULT 0,
  price_prefix         TEXT NOT NULL DEFAULT '',
  rent_period          TEXT NOT NULL DEFAULT '',
  deposit_cents        INTEGER NOT NULL DEFAULT 0,
  service_charge_cents INTEGER NOT NULL DEFAULT 0,
  tax_cents            INTEGER NOT NULL DEFAULT 0,
  summary              TEXT NOT NULL DEFAULT '',
  description          TEXT,
  description_lexical  TEXT,
  description_html     TEXT,
  image                TEXT NOT NULL DEFAULT '',
  gallery              TEXT,
  bedrooms             INTEGER NOT NULL DEFAULT 0,
  bathrooms            INTEGER NOT NULL DEFAULT 0,
  half_baths           INTEGER NOT NULL DEFAULT 0,
  rooms                INTEGER NOT NULL DEFAULT 0,
  parking              INTEGER NOT NULL DEFAULT 0,
  area                 INTEGER NOT NULL DEFAULT 0,
  lot_area             INTEGER NOT NULL DEFAULT 0,
  year_built           INTEGER NOT NULL DEFAULT 0,
  floors               INTEGER NOT NULL DEFAULT 0,
  energy_rating        TEXT NOT NULL DEFAULT '',
  available_from       TEXT NOT NULL DEFAULT '',
  address              TEXT NOT NULL DEFAULT '',
  neighborhood         TEXT NOT NULL DEFAULT '',
  city                 TEXT NOT NULL DEFAULT '',
  region               TEXT NOT NULL DEFAULT '',
  postal_code          TEXT NOT NULL DEFAULT '',
  country              TEXT NOT NULL DEFAULT '',
  latitude             TEXT NOT NULL DEFAULT '',
  longitude            TEXT NOT NULL DEFAULT '',
  hide_address         INTEGER NOT NULL DEFAULT 0,
  features             TEXT NOT NULL DEFAULT '',
  extra_features       TEXT,
  floor_plans          TEXT,
  open_houses          TEXT,
  video_url            TEXT NOT NULL DEFAULT '',
  tour_url             TEXT NOT NULL DEFAULT '',
  brochure_url         TEXT NOT NULL DEFAULT '',
  featured             INTEGER NOT NULL DEFAULT 0,
  keywords             TEXT NOT NULL DEFAULT '',
  seo_title            TEXT NOT NULL DEFAULT '',
  seo_description      TEXT NOT NULL DEFAULT '',
  views                INTEGER NOT NULL DEFAULT 0,
  enquiries            INTEGER NOT NULL DEFAULT 0,
  published_at         TEXT,
  closed_at            TEXT,
  created_at           TEXT NOT NULL,
  updated_at           TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS properties_status_idx ON properties (status, purpose, market);
CREATE INDEX IF NOT EXISTS properties_type_idx ON properties (type_id);
CREATE INDEX IF NOT EXISTS properties_agent_idx ON properties (agent_id);
CREATE INDEX IF NOT EXISTS properties_city_idx ON properties (city);
CREATE INDEX IF NOT EXISTS properties_price_idx ON properties (price_cents);

CREATE TABLE IF NOT EXISTS property_enquiries (
  id             TEXT PRIMARY KEY,
  property_id    TEXT,
  agent_id       TEXT,
  kind           TEXT NOT NULL DEFAULT 'info',
  status         TEXT NOT NULL DEFAULT 'new',
  name           TEXT NOT NULL,
  email          TEXT NOT NULL,
  phone          TEXT NOT NULL DEFAULT '',
  message        TEXT,
  preferred_date TEXT NOT NULL DEFAULT '',
  preferred_time TEXT NOT NULL DEFAULT '',
  note           TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS property_enquiries_status_idx ON property_enquiries (status, created_at);
CREATE INDEX IF NOT EXISTS property_enquiries_property_idx ON property_enquiries (property_id);
CREATE INDEX IF NOT EXISTS property_enquiries_email_idx ON property_enquiries (email);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'properties','properties_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_per_page','12','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_area_unit','sqft','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_enquiries','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_show_agent_contact','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_mortgage','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_mortgage_rate','6.5','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_mortgage_term','25','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_mortgage_deposit','20','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_show_sold','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_base_path','properties','string',datetime('now'),datetime('now'));

-- legacy: 0048 podcast 9103
-- ============================================================================
-- 0048_podcast.sql — Tools → Podcast
-- ============================================================================
--
-- What Transistor, Buzzsprout, Captivate, Podbean and Libsyn give a show.
--
-- `podcast_shows` — a show (a site can run several).
--   category, category2   Apple's, "Arts" or "Arts > Design"
--   show_type       episodic | serial
--   links           JSON {platform key: url} (vuuut_core::podcast::PLATFORMS)
--   guid            podcast:guid, made once and never changed
--   locked          podcast:locked — other hosts may not import the feed
--   complete        itunes:complete — no more episodes
--   new_feed_url    itunes:new-feed-url, when the show moves away
--   status          active | hidden (feed and link only) | draft
--
-- `podcast_episodes` — one episode.
--   audio_url       /content/media/… or an https address elsewhere
--   duration        seconds
--   episode_type    full | trailer | bonus
--   access          public | members | paid — gated episodes are left out
--                   of the public feed and are in each member's private feed
--   status          draft | published; published with a future
--                   published_at is scheduled
--   transcript      WebVTT, SRT or plain text, as pasted
--   chapters        JSON [{"start": secs, "title", "url"}]
--   guid            kept from an imported feed so apps do not re-download
--   downloads       running total, for sorting; the detail is below
--
-- `podcast_people` — hosts, co-hosts and guests.
-- `podcast_credits` — who is on a show (owner_kind 'show') or an episode
--   ('episode'), and as what (host | cohost | guest | producer | editor).
-- `podcast_sponsors`, `podcast_episode_sponsors` — read on which episode.
-- `podcast_downloads` — one row per listener per episode per day (IAB-style
--   de-duplication). `listener` is a salted hash, never an address.
-- `podcast_requests` — guest applications and listener questions.
-- `podcast_reviews` — listener reviews the team chose to show.
-- `podcast_config` — one row: the secret that signs private feeds and the
--   salt for listener hashes. Not in `settings`, which the APIs serialise.
--
-- Ships switched off.
CREATE TABLE IF NOT EXISTS podcast_shows (
  id               TEXT PRIMARY KEY,
  slug             TEXT NOT NULL UNIQUE,
  title            TEXT NOT NULL,
  subtitle         TEXT NOT NULL DEFAULT '',
  description      TEXT NOT NULL DEFAULT '',
  artwork          TEXT NOT NULL DEFAULT '',
  banner           TEXT NOT NULL DEFAULT '',
  author           TEXT NOT NULL DEFAULT '',
  owner_name       TEXT NOT NULL DEFAULT '',
  owner_email      TEXT NOT NULL DEFAULT '',
  category         TEXT NOT NULL DEFAULT '',
  category2        TEXT NOT NULL DEFAULT '',
  language         TEXT NOT NULL DEFAULT 'en',
  explicit         INTEGER NOT NULL DEFAULT 0,
  show_type        TEXT NOT NULL DEFAULT 'episodic',
  copyright        TEXT NOT NULL DEFAULT '',
  links            TEXT NOT NULL DEFAULT '',
  funding_url      TEXT NOT NULL DEFAULT '',
  funding_label    TEXT NOT NULL DEFAULT '',
  guid             TEXT NOT NULL DEFAULT '',
  locked           INTEGER NOT NULL DEFAULT 0,
  complete         INTEGER NOT NULL DEFAULT 0,
  new_feed_url     TEXT NOT NULL DEFAULT '',
  tint             TEXT NOT NULL DEFAULT 'purple',
  status           TEXT NOT NULL DEFAULT 'active',
  sort_order       INTEGER NOT NULL DEFAULT 0,
  seo_title        TEXT NOT NULL DEFAULT '',
  seo_description  TEXT NOT NULL DEFAULT '',
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS podcast_episodes (
  id               TEXT PRIMARY KEY,
  show_id          TEXT NOT NULL,
  slug             TEXT NOT NULL,
  title            TEXT NOT NULL,
  summary          TEXT NOT NULL DEFAULT '',
  notes            TEXT NOT NULL DEFAULT '',
  notes_lexical    TEXT NOT NULL DEFAULT '',
  notes_html       TEXT NOT NULL DEFAULT '',
  audio_url        TEXT NOT NULL DEFAULT '',
  audio_type       TEXT NOT NULL DEFAULT 'audio/mpeg',
  audio_bytes      INTEGER NOT NULL DEFAULT 0,
  duration         INTEGER NOT NULL DEFAULT 0,
  video_url        TEXT NOT NULL DEFAULT '',
  artwork          TEXT NOT NULL DEFAULT '',
  season           INTEGER NOT NULL DEFAULT 0,
  number           INTEGER NOT NULL DEFAULT 0,
  episode_type     TEXT NOT NULL DEFAULT 'full',
  explicit         INTEGER NOT NULL DEFAULT 0,
  access           TEXT NOT NULL DEFAULT 'public',
  status           TEXT NOT NULL DEFAULT 'draft',
  published_at     TEXT,
  transcript       TEXT NOT NULL DEFAULT '',
  chapters         TEXT NOT NULL DEFAULT '',
  guid             TEXT NOT NULL DEFAULT '',
  featured         INTEGER NOT NULL DEFAULT 0,
  downloads        INTEGER NOT NULL DEFAULT 0,
  seo_title        TEXT NOT NULL DEFAULT '',
  seo_description  TEXT NOT NULL DEFAULT '',
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL,
  UNIQUE (show_id, slug)
);
CREATE INDEX IF NOT EXISTS podcast_episodes_show_idx ON podcast_episodes (show_id, status, published_at);

CREATE TABLE IF NOT EXISTS podcast_people (
  id          TEXT PRIMARY KEY,
  slug        TEXT NOT NULL UNIQUE,
  name        TEXT NOT NULL,
  title       TEXT NOT NULL DEFAULT '',
  bio         TEXT NOT NULL DEFAULT '',
  photo       TEXT NOT NULL DEFAULT '',
  website     TEXT NOT NULL DEFAULT '',
  links       TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS podcast_credits (
  owner_kind  TEXT NOT NULL,
  owner_id    TEXT NOT NULL,
  person_id   TEXT NOT NULL,
  role        TEXT NOT NULL DEFAULT 'guest',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (owner_kind, owner_id, person_id)
);
CREATE INDEX IF NOT EXISTS podcast_credits_person_idx ON podcast_credits (person_id);

CREATE TABLE IF NOT EXISTS podcast_sponsors (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  tagline     TEXT NOT NULL DEFAULT '',
  url         TEXT NOT NULL DEFAULT '',
  logo        TEXT NOT NULL DEFAULT '',
  promo_code  TEXT NOT NULL DEFAULT '',
  active      INTEGER NOT NULL DEFAULT 1,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS podcast_episode_sponsors (
  episode_id  TEXT NOT NULL,
  sponsor_id  TEXT NOT NULL,
  PRIMARY KEY (episode_id, sponsor_id)
);

CREATE TABLE IF NOT EXISTS podcast_downloads (
  id          TEXT PRIMARY KEY,
  episode_id  TEXT NOT NULL,
  show_id     TEXT NOT NULL,
  day         TEXT NOT NULL,
  listener    TEXT NOT NULL,
  app         TEXT NOT NULL DEFAULT 'Other',
  country     TEXT NOT NULL DEFAULT '',
  source      TEXT NOT NULL DEFAULT 'feed',
  created_at  TEXT NOT NULL,
  UNIQUE (episode_id, day, listener)
);
CREATE INDEX IF NOT EXISTS podcast_downloads_day_idx ON podcast_downloads (day, show_id);

CREATE TABLE IF NOT EXISTS podcast_requests (
  id          TEXT PRIMARY KEY,
  show_id     TEXT,
  kind        TEXT NOT NULL DEFAULT 'question',
  name        TEXT NOT NULL,
  email       TEXT NOT NULL,
  topic       TEXT NOT NULL DEFAULT '',
  message     TEXT NOT NULL DEFAULT '',
  link        TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'new',
  note        TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS podcast_requests_status_idx ON podcast_requests (status, created_at);

CREATE TABLE IF NOT EXISTS podcast_reviews (
  id          TEXT PRIMARY KEY,
  show_id     TEXT NOT NULL,
  author      TEXT NOT NULL DEFAULT '',
  rating      INTEGER NOT NULL DEFAULT 5,
  title       TEXT NOT NULL DEFAULT '',
  body        TEXT NOT NULL DEFAULT '',
  source      TEXT NOT NULL DEFAULT 'other',
  featured    INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS podcast_config (
  id          INTEGER PRIMARY KEY,
  secret      TEXT NOT NULL,
  salt        TEXT NOT NULL
);
INSERT OR IGNORE INTO podcast_config (id, secret, salt) VALUES (1, lower(hex(randomblob(32))), lower(hex(randomblob(16))));

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'podcast','podcast_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'podcast','podcast_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'podcast','podcast_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'podcast','podcast_base_path','podcast','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'podcast','podcast_count_downloads','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'podcast','podcast_per_page','12','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'podcast','podcast_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'podcast','podcast_requests','true','boolean',datetime('now'),datetime('now'));

-- legacy: 0049 portfolio 10623
-- ============================================================================
-- 0049_portfolio.sql — Tools → Portfolio
-- ============================================================================
--
-- A personal portfolio (projects, a résumé, skills, "hire me") and a studio
-- portfolio (projects, services, clients, team, a project brief) share these.
--
-- `portfolio_categories` — disciplines the grid filters by (Branding, Web…).
--
-- `portfolio_projects` — one project or case study.
--   cover, gallery  the first picture and the rest (newline list)
--   client_id       a row in portfolio_clients, or NULL and client_name
--   tools           comma list (Figma, React, Blender…)
--   metrics         JSON [{"value": "+38%", "label": "conversion"}]
--   credits         JSON [{"name", "role", "url"}]
--   accent          #hex the page is tinted with, or empty
--   layout          case_study | gallery | minimal
--   status          published | protected (listed, opens with a password)
--                   | unlisted (by link) | draft
--   password_hash   salt$sha256 (vuuut_core::portfolio::hash_password)
--   views           counted on page-cache misses, like the directory
--
-- `portfolio_project_categories`, `portfolio_project_services` — links.
-- `portfolio_services` — what can be hired: price_from in cents, 0 = no
--   price shown; deliverables a newline list.
-- `portfolio_clients` — names and logos; featured = on the logo wall.
-- `portfolio_testimonials` — quotes, optionally tied to a project.
-- `portfolio_team` — the people of a studio (or a person's collaborators).
-- `portfolio_entries` — the résumé: kind work | education | award | press |
--   talk | publication | certification | volunteer; date_from/date_to YYYY or
--   YYYY-MM; ongoing = to the present.
-- `portfolio_skills` — name, group, level 0–100 (0 = no bar).
-- `portfolio_enquiries` — the contact / project-brief form. status new |
--   replied | proposal | won | lost | archived | spam.
-- `portfolio_config` — one row: the secret that signs unlock cookies.
--
-- Ships switched off.
CREATE TABLE IF NOT EXISTS portfolio_categories (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  description TEXT NOT NULL DEFAULT '',
  tint        TEXT NOT NULL DEFAULT 'slate',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_projects (
  id               TEXT PRIMARY KEY,
  slug             TEXT NOT NULL UNIQUE,
  title            TEXT NOT NULL,
  subtitle         TEXT NOT NULL DEFAULT '',
  summary          TEXT NOT NULL DEFAULT '',
  body             TEXT NOT NULL DEFAULT '',
  body_lexical     TEXT NOT NULL DEFAULT '',
  body_html        TEXT NOT NULL DEFAULT '',
  cover            TEXT NOT NULL DEFAULT '',
  gallery          TEXT NOT NULL DEFAULT '',
  video_url        TEXT NOT NULL DEFAULT '',
  client_id        TEXT,
  client_name      TEXT NOT NULL DEFAULT '',
  year             INTEGER NOT NULL DEFAULT 0,
  duration         TEXT NOT NULL DEFAULT '',
  role             TEXT NOT NULL DEFAULT '',
  industry         TEXT NOT NULL DEFAULT '',
  location         TEXT NOT NULL DEFAULT '',
  tools            TEXT NOT NULL DEFAULT '',
  live_url         TEXT NOT NULL DEFAULT '',
  repo_url         TEXT NOT NULL DEFAULT '',
  metrics          TEXT NOT NULL DEFAULT '',
  credits          TEXT NOT NULL DEFAULT '',
  testimonial_id   TEXT,
  accent           TEXT NOT NULL DEFAULT '',
  layout           TEXT NOT NULL DEFAULT 'case_study',
  featured         INTEGER NOT NULL DEFAULT 0,
  status           TEXT NOT NULL DEFAULT 'draft',
  password_hash    TEXT NOT NULL DEFAULT '',
  sort_order       INTEGER NOT NULL DEFAULT 0,
  views            INTEGER NOT NULL DEFAULT 0,
  published_at     TEXT,
  seo_title        TEXT NOT NULL DEFAULT '',
  seo_description  TEXT NOT NULL DEFAULT '',
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS portfolio_projects_status_idx ON portfolio_projects (status, sort_order);

CREATE TABLE IF NOT EXISTS portfolio_project_categories (
  project_id   TEXT NOT NULL,
  category_id  TEXT NOT NULL,
  PRIMARY KEY (project_id, category_id)
);

CREATE TABLE IF NOT EXISTS portfolio_project_services (
  project_id  TEXT NOT NULL,
  service_id  TEXT NOT NULL,
  PRIMARY KEY (project_id, service_id)
);

CREATE TABLE IF NOT EXISTS portfolio_services (
  id            TEXT PRIMARY KEY,
  slug          TEXT NOT NULL UNIQUE,
  name          TEXT NOT NULL,
  summary       TEXT NOT NULL DEFAULT '',
  description   TEXT NOT NULL DEFAULT '',
  image         TEXT NOT NULL DEFAULT '',
  icon          TEXT NOT NULL DEFAULT 'spark',
  price_from    INTEGER NOT NULL DEFAULT 0,
  price_note    TEXT NOT NULL DEFAULT '',
  deliverables  TEXT NOT NULL DEFAULT '',
  status        TEXT NOT NULL DEFAULT 'active',
  featured      INTEGER NOT NULL DEFAULT 0,
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_clients (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  logo        TEXT NOT NULL DEFAULT '',
  url         TEXT NOT NULL DEFAULT '',
  industry    TEXT NOT NULL DEFAULT '',
  featured    INTEGER NOT NULL DEFAULT 1,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_testimonials (
  id          TEXT PRIMARY KEY,
  quote       TEXT NOT NULL,
  author      TEXT NOT NULL,
  role        TEXT NOT NULL DEFAULT '',
  company     TEXT NOT NULL DEFAULT '',
  photo       TEXT NOT NULL DEFAULT '',
  rating      INTEGER NOT NULL DEFAULT 0,
  project_id  TEXT,
  featured    INTEGER NOT NULL DEFAULT 0,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_team (
  id          TEXT PRIMARY KEY,
  slug        TEXT NOT NULL UNIQUE,
  name        TEXT NOT NULL,
  role        TEXT NOT NULL DEFAULT '',
  bio         TEXT NOT NULL DEFAULT '',
  photo       TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  links       TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'active',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_entries (
  id            TEXT PRIMARY KEY,
  kind          TEXT NOT NULL DEFAULT 'work',
  title         TEXT NOT NULL,
  organisation  TEXT NOT NULL DEFAULT '',
  location      TEXT NOT NULL DEFAULT '',
  url           TEXT NOT NULL DEFAULT '',
  date_from     TEXT NOT NULL DEFAULT '',
  date_to       TEXT NOT NULL DEFAULT '',
  ongoing       INTEGER NOT NULL DEFAULT 0,
  description   TEXT NOT NULL DEFAULT '',
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_skills (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  grp         TEXT NOT NULL DEFAULT '',
  level       INTEGER NOT NULL DEFAULT 0,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS portfolio_enquiries (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  email       TEXT NOT NULL,
  company     TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  budget      TEXT NOT NULL DEFAULT '',
  timeline    TEXT NOT NULL DEFAULT '',
  services    TEXT NOT NULL DEFAULT '',
  project     TEXT NOT NULL DEFAULT '',
  message     TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'new',
  note        TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS portfolio_enquiries_status_idx ON portfolio_enquiries (status, created_at);

CREATE TABLE IF NOT EXISTS portfolio_config (
  id      INTEGER PRIMARY KEY,
  secret  TEXT NOT NULL
);
INSERT OR IGNORE INTO portfolio_config (id, secret) VALUES (1, lower(hex(randomblob(32))));

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'portfolio','portfolio_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_base_path','portfolio','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_mode','personal','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_name','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_headline','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_about','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_portrait','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_location','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_availability','hidden','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_availability_note','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_phone','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_resume_url','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_socials','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_founded','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_enquiries','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_budgets','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_currency','USD','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'portfolio','portfolio_per_page','24','number',datetime('now'),datetime('now'));

-- legacy: 0050 custom_fields 1617
-- ============================================================================
-- 0050_custom_fields.sql — Tools → Custom fields
-- ============================================================================
--
-- Named values on the posts and pages a site already has, instead of a new
-- content type (rules: `vuuut_core::custom_fields`).
--
-- `posts.custom_fields` — the post's values, one JSON object keyed by field
--   key, typed by field (number, boolean, array of strings, string). NULL or
--   absent reads as `{}`. Kept on the post row so every reader of a post —
--   themes, `{{#get}}`, the Content API, previews, exports — has them with no
--   extra query. Values of keys no group defines any more are kept.
--
-- `custom_field_groups` — the definitions.
--   `location`   post | page | both.
--   `tag`        a tag slug: shown only on posts with that tag; '' = always.
--   `fields`     JSON array of field definitions, in order.
--   `active`     0 hides the group in the editor; values stay on the posts.
--   `source`     the theme a group was added from ('' = made here).
ALTER TABLE posts ADD COLUMN custom_fields TEXT;

CREATE TABLE IF NOT EXISTS custom_field_groups (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  location    TEXT NOT NULL DEFAULT 'post',
  tag         TEXT NOT NULL DEFAULT '',
  fields      TEXT NOT NULL DEFAULT '[]',
  active      INTEGER NOT NULL DEFAULT 1,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  source      TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

-- legacy: 0051 custom_field_themes 627
-- ============================================================================
-- 0051_custom_field_themes.sql — Tools → Custom fields: which themes use a group
-- ============================================================================
--
-- `custom_field_groups.themes` — comma-separated theme folder names the group
--   is for; '' means every theme. While the active theme is not listed, the
--   group's panel is hidden in the editor. Values stay on the posts either
--   way, so switching back to the theme brings them straight back.
ALTER TABLE custom_field_groups ADD COLUMN themes TEXT NOT NULL DEFAULT '';

-- legacy: 0052 crm 7798
-- ============================================================================
-- 0052_crm.sql — Tools → CRM & Marketing Automation
-- ============================================================================
--
-- The CRM owns no lead capture of its own. Members, form submissions, popup
-- leads, shop customers and orders, bookings, enquiries (portfolio, property,
-- podcast) and newsletter opens already land in their own tables; the CRM
-- reads them into one contact per email address and one timeline per contact.
--
-- `crm_contacts` — one person, keyed by lower-cased email.
--   member_id       the members row with this email, if any
--   stage           lifecycle: subscriber | lead | mql | sql | opportunity
--                   | customer | evangelist | other
--   score           lead score: the sum of crm_events.points (+ manual)
--   tags            comma list, each trimmed, lower-cased
--   owner_id        users.id of the staff member who owns the relationship
--   unsubscribed    1 = no journey email goes to them
--   unsub_token     random, the address of the one-click unsubscribe link
--
-- `crm_companies` — accounts. Contacts and deals point at one.
--
-- `crm_deals` — the pipeline. stage is a key from the pipeline in crm_config;
--   status open | won | lost. value in minor units (cents).
--
-- `crm_activities` — what staff did or must do: kind note | call | meeting |
--   email | task. A task has due_at and, once done, done_at.
--
-- `crm_events` — the timeline, and the queue journeys are triggered from.
--   kind/ref is unique: ref is the source row's id, so re-reading a source
--   never records the same thing twice. System events (stage_changed,
--   tag_added, deal_won, …) carry a fresh id as their ref.
--   processed = 1 once journeys have looked at it.
--
-- `crm_segments` — saved audiences: rules JSON, see vuuut_core::crm::Segment.
--
-- `crm_journeys` — marketing automation: a trigger and a list of steps,
--   both JSON (vuuut_core::crm::{Trigger, Step}). status draft | active | paused.
--
-- `crm_journey_runs` — one contact's way through one journey: the step it is
--   on and when it wakes. status waiting | done | exited | failed.
--   (journey_id, contact_id) is unique: a contact goes through once.
--   attempts counts failed tries at the current step (mail outages retry).
--
-- `crm_config` — one row: the pipeline stages and the scoring table, JSON.
CREATE TABLE IF NOT EXISTS crm_contacts (
  id               TEXT PRIMARY KEY,
  email            TEXT NOT NULL UNIQUE,
  name             TEXT NOT NULL DEFAULT '',
  phone            TEXT NOT NULL DEFAULT '',
  job_title        TEXT NOT NULL DEFAULT '',
  company_id       TEXT NULL,
  member_id        TEXT NULL,
  owner_id         TEXT NULL,
  stage            TEXT NOT NULL DEFAULT 'lead',
  score            INTEGER NOT NULL DEFAULT 0,
  manual_score     INTEGER NOT NULL DEFAULT 0,
  source           TEXT NOT NULL DEFAULT '',
  tags             TEXT NOT NULL DEFAULT '',
  city             TEXT NOT NULL DEFAULT '',
  country          TEXT NOT NULL DEFAULT '',
  website          TEXT NOT NULL DEFAULT '',
  notes            TEXT NULL,
  unsubscribed     INTEGER NOT NULL DEFAULT 0,
  unsub_token      TEXT NOT NULL,
  last_activity_at TEXT NULL,
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS crm_contacts_stage_idx ON crm_contacts (stage);
CREATE INDEX IF NOT EXISTS crm_contacts_company_idx ON crm_contacts (company_id);
CREATE INDEX IF NOT EXISTS crm_contacts_owner_idx ON crm_contacts (owner_id);
CREATE INDEX IF NOT EXISTS crm_contacts_member_idx ON crm_contacts (member_id);
CREATE INDEX IF NOT EXISTS crm_contacts_unsub_idx ON crm_contacts (unsub_token);

CREATE TABLE IF NOT EXISTS crm_companies (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  domain      TEXT NOT NULL DEFAULT '',
  industry    TEXT NOT NULL DEFAULT '',
  size        TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  city        TEXT NOT NULL DEFAULT '',
  country     TEXT NOT NULL DEFAULT '',
  owner_id    TEXT NULL,
  notes       TEXT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS crm_companies_domain_idx ON crm_companies (domain);

CREATE TABLE IF NOT EXISTS crm_deals (
  id             TEXT PRIMARY KEY,
  title          TEXT NOT NULL,
  value_cents    INTEGER NOT NULL DEFAULT 0,
  currency       TEXT NOT NULL DEFAULT 'USD',
  stage          TEXT NOT NULL,
  status         TEXT NOT NULL DEFAULT 'open',
  contact_id     TEXT NULL,
  company_id     TEXT NULL,
  owner_id       TEXT NULL,
  expected_close TEXT NULL,
  lost_reason    TEXT NOT NULL DEFAULT '',
  position       INTEGER NOT NULL DEFAULT 0,
  notes          TEXT NULL,
  closed_at      TEXT NULL,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS crm_deals_stage_idx ON crm_deals (status, stage, position);
CREATE INDEX IF NOT EXISTS crm_deals_contact_idx ON crm_deals (contact_id);
CREATE INDEX IF NOT EXISTS crm_deals_company_idx ON crm_deals (company_id);

CREATE TABLE IF NOT EXISTS crm_activities (
  id          TEXT PRIMARY KEY,
  kind        TEXT NOT NULL,
  subject     TEXT NOT NULL DEFAULT '',
  body        TEXT NULL,
  contact_id  TEXT NULL,
  company_id  TEXT NULL,
  deal_id     TEXT NULL,
  owner_id    TEXT NULL,
  created_by  TEXT NULL,
  due_at      TEXT NULL,
  done_at     TEXT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS crm_activities_contact_idx ON crm_activities (contact_id, created_at);
CREATE INDEX IF NOT EXISTS crm_activities_deal_idx ON crm_activities (deal_id);
CREATE INDEX IF NOT EXISTS crm_activities_company_idx ON crm_activities (company_id);
CREATE INDEX IF NOT EXISTS crm_activities_task_idx ON crm_activities (kind, done_at, due_at);

CREATE TABLE IF NOT EXISTS crm_events (
  id          TEXT PRIMARY KEY,
  contact_id  TEXT NOT NULL,
  kind        TEXT NOT NULL,
  ref         TEXT NOT NULL,
  title       TEXT NOT NULL DEFAULT '',
  detail      TEXT NOT NULL DEFAULT '',
  link        TEXT NOT NULL DEFAULT '',
  points      INTEGER NOT NULL DEFAULT 0,
  processed   INTEGER NOT NULL DEFAULT 0,
  occurred_at TEXT NOT NULL,
  created_at  TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS crm_events_ref_idx ON crm_events (kind, ref);
CREATE INDEX IF NOT EXISTS crm_events_contact_idx ON crm_events (contact_id, occurred_at);
CREATE INDEX IF NOT EXISTS crm_events_queue_idx ON crm_events (processed, created_at);

CREATE TABLE IF NOT EXISTS crm_segments (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  rules       TEXT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS crm_journeys (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'draft',
  trigger_def TEXT NULL,
  steps       TEXT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS crm_journey_runs (
  id          TEXT PRIMARY KEY,
  journey_id  TEXT NOT NULL,
  contact_id  TEXT NOT NULL,
  step        INTEGER NOT NULL DEFAULT 0,
  status      TEXT NOT NULL DEFAULT 'waiting',
  wake_at     TEXT NOT NULL,
  last_error  TEXT NOT NULL DEFAULT '',
  attempts    INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS crm_journey_runs_once_idx ON crm_journey_runs (journey_id, contact_id);
CREATE INDEX IF NOT EXISTS crm_journey_runs_due_idx ON crm_journey_runs (status, wake_at);

CREATE TABLE IF NOT EXISTS crm_config (
  id          INTEGER PRIMARY KEY,
  data        TEXT NULL,
  updated_at  TEXT NOT NULL
);

-- legacy: 0053 events 9207
-- ============================================================================
-- 0053_events.sql — Tools → Event Management & Calendars
-- ============================================================================
--
-- What The Events Calendar, Eventbrite, Luma, Meetup, Modern Events Calendar
-- and Sugar Calendar share: calendars to file events in, venues, one-off and
-- repeating events, RSVPs or ticket types with a price and a stock, a
-- waitlist, attendees who are checked in at the door, and calendar feeds
-- people can subscribe to.
--
-- `event_calendars` — a calendar events are filed in (Workshops, Meetups…).
--   tint        the colour it is drawn in, one of vuuut_core::events::TINTS
--   public      0 = staff-only: its events are not listed and no feed
--
-- `event_venues` — a place events happen.
--   map_url     an http(s) link to a map; empty = built from the address
--
-- `events` — one event, or the first of a series.
--   starts_at, ends_at   UTC; for an all-day event, midnight-to-midnight in
--                        the event's time zone
--   timezone    IANA zone the times were entered in; empty = settings
--   recurrence  JSON vuuut_core::events::Recurrence
--               {"freq":"weekly","interval":1,"days":[0,2],"until":"2027-06-30",
--                "count":0}; empty = one-off
--   exdates     JSON ["2027-01-05", …] local dates skipped in a series
--   mode        in_person | online | hybrid
--   online_url  the joining link; shown only to confirmed attendees
--   registration none (just listed) | rsvp (free sign-up) | tickets |
--               external (a link to Eventbrite, Luma, Meetup…)
--   capacity    places per occurrence; 0 = unlimited
--   waitlist    when full, take names on a waitlist instead of refusing
--   approval    sign-ups wait for staff to confirm
--   max_per_order  places one person can take at once
--   reg_opens_at, reg_closes_at   UTC, optional
--   questions   JSON [{"label","kind","required"}] asked on the form
--   status      draft | published | cancelled | postponed
--   visibility  public | unlisted (by link only) | members (signed-in members)
--
-- `event_tickets` — a ticket type on an event that sells tickets.
--   quantity    places of this type per occurrence; 0 = up to capacity
--   sales_start, sales_end   UTC, optional
--
-- `event_registrations` — one person's sign-up (one or more places).
--   ref         short public reference (EV-7H2Q-9XKM)
--   token       secret for the attendee's own page
--   occurrence  UTC start of the occurrence they signed up for
--   status      awaiting_payment | pending | confirmed | waitlisted |
--               cancelled
--   payment_status  none | unpaid | paid | refunded
--   lines       JSON [{"ticket_id","name","quantity","price_cents"}] — what
--               was taken; ticket_id is the first line's, for filtering
--   checked_in  places checked in so far (0 … quantity)
--
-- Ships switched off: no public events pages until somebody turns them on.
CREATE TABLE IF NOT EXISTS event_calendars (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  description TEXT NOT NULL DEFAULT '',
  tint        TEXT NOT NULL DEFAULT 'blue',
  public      INTEGER NOT NULL DEFAULT 1,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS event_venues (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  address     TEXT NOT NULL DEFAULT '',
  city        TEXT NOT NULL DEFAULT '',
  country     TEXT NOT NULL DEFAULT '',
  map_url     TEXT NOT NULL DEFAULT '',
  website     TEXT NOT NULL DEFAULT '',
  capacity    INTEGER NOT NULL DEFAULT 0,
  notes       TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS events (
  id                  TEXT PRIMARY KEY,
  slug                TEXT NOT NULL UNIQUE,
  title               TEXT NOT NULL,
  calendar_id         TEXT,
  venue_id            TEXT,
  summary             TEXT NOT NULL DEFAULT '',
  description         TEXT NOT NULL DEFAULT '',
  description_lexical TEXT NOT NULL DEFAULT '',
  description_html    TEXT NOT NULL DEFAULT '',
  image               TEXT NOT NULL DEFAULT '',
  starts_at           TEXT NOT NULL,
  ends_at             TEXT NOT NULL,
  all_day             INTEGER NOT NULL DEFAULT 0,
  timezone            TEXT NOT NULL DEFAULT '',
  recurrence          TEXT NOT NULL DEFAULT '',
  exdates             TEXT NOT NULL DEFAULT '',
  mode                TEXT NOT NULL DEFAULT 'in_person',
  location            TEXT NOT NULL DEFAULT '',
  online_url          TEXT NOT NULL DEFAULT '',
  registration        TEXT NOT NULL DEFAULT 'rsvp',
  external_url        TEXT NOT NULL DEFAULT '',
  capacity            INTEGER NOT NULL DEFAULT 0,
  waitlist            INTEGER NOT NULL DEFAULT 1,
  approval            INTEGER NOT NULL DEFAULT 0,
  max_per_order       INTEGER NOT NULL DEFAULT 4,
  reg_opens_at        TEXT,
  reg_closes_at       TEXT,
  questions           TEXT NOT NULL DEFAULT '',
  organizer_name      TEXT NOT NULL DEFAULT '',
  organizer_email     TEXT NOT NULL DEFAULT '',
  status              TEXT NOT NULL DEFAULT 'draft',
  visibility          TEXT NOT NULL DEFAULT 'public',
  featured            INTEGER NOT NULL DEFAULT 0,
  cancel_reason       TEXT NOT NULL DEFAULT '',
  seo_title           TEXT NOT NULL DEFAULT '',
  seo_description     TEXT NOT NULL DEFAULT '',
  created_at          TEXT NOT NULL,
  updated_at          TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS events_time_idx ON events (status, starts_at);
CREATE INDEX IF NOT EXISTS events_calendar_idx ON events (calendar_id);

CREATE TABLE IF NOT EXISTS event_tickets (
  id            TEXT PRIMARY KEY,
  event_id      TEXT NOT NULL,
  name          TEXT NOT NULL,
  description   TEXT NOT NULL DEFAULT '',
  price_cents   INTEGER NOT NULL DEFAULT 0,
  quantity      INTEGER NOT NULL DEFAULT 0,
  sales_start   TEXT,
  sales_end     TEXT,
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS event_tickets_event_idx ON event_tickets (event_id, sort_order);

CREATE TABLE IF NOT EXISTS event_registrations (
  id             TEXT PRIMARY KEY,
  ref            TEXT NOT NULL UNIQUE,
  token          TEXT NOT NULL UNIQUE,
  event_id       TEXT NOT NULL,
  occurrence     TEXT NOT NULL,
  ticket_id      TEXT,
  quantity       INTEGER NOT NULL DEFAULT 1,
  lines          TEXT NOT NULL DEFAULT '',
  status         TEXT NOT NULL DEFAULT 'confirmed',
  name           TEXT NOT NULL,
  email          TEXT NOT NULL,
  phone          TEXT NOT NULL DEFAULT '',
  answers        TEXT NOT NULL DEFAULT '',
  price_cents    INTEGER NOT NULL DEFAULT 0,
  payment_status TEXT NOT NULL DEFAULT 'none',
  payment_ref    TEXT NOT NULL DEFAULT '',
  member_id      TEXT,
  source         TEXT NOT NULL DEFAULT 'site',
  checked_in     INTEGER NOT NULL DEFAULT 0,
  checked_in_at  TEXT,
  internal_note  TEXT NOT NULL DEFAULT '',
  reminded_at    TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS event_registrations_event_idx ON event_registrations (event_id, occurrence, status);
CREATE INDEX IF NOT EXISTS event_registrations_email_idx ON event_registrations (email);
CREATE INDEX IF NOT EXISTS event_registrations_created_idx ON event_registrations (created_at);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'events','events_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_base_path','events','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_timezone','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_currency','USD','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_default_view','list','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_week_start','1','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_show_past','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_reminder_hours','24','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_cancel_hours','2','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_require_phone','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_show_attendees','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'events','events_terms','','string',datetime('now'),datetime('now'));

-- legacy: 0054 community 8584
-- ============================================================================
-- 0054_community.sql — Tools → Community & Social Networking
-- ============================================================================
--
-- What BuddyPress, BuddyBoss Platform and PeepSo share, built on the site's
-- own members (sign-in stays with Portal): profiles, an activity stream with
-- comments and likes, groups, following, private messages, notifications,
-- blocking and reporting.
--
-- `community_profiles` — a member who has joined the community.
--   handle      @name, unique, lower-case [a-z0-9_], 3–30
--   fields      JSON {"key": "value"} for the profile fields in settings
--   status      active | suspended (can read, cannot post, message or join)
--   messages    everyone | following (people they follow) | none
--
-- `community_groups`
--   privacy     public (anyone joins) | private (join on request; posts
--               visible to members only) | hidden (invite only, unlisted)
--   status      active | archived (read only)
--
-- `community_group_members`
--   role        owner | admin | moderator | member
--   status      active | pending (asked to join) | invited | banned
--
-- `community_posts` — an activity update, or (with parent_id) a comment.
--   group_id    the group it was posted in; NULL = the main feed
--   kind        status | joined_group | new_member (generated activity)
--   status      published | pending (awaiting moderation) | hidden
--
-- `community_threads`, `community_thread_members`, `community_messages` —
--   private conversations; last_read_at gives unread counts.
-- `community_notifications` — kind: like | comment | reply | mention |
--   follow | group_request | group_approved | group_invite | message
-- `community_reports` — target_kind: post | member | group;
--   status: open | resolved | dismissed
-- `community_blocks` — the blocker no longer sees the blocked, and they
--   cannot message or follow each other.
--
-- Ships switched off.
CREATE TABLE IF NOT EXISTS community_profiles (
  member_id     TEXT PRIMARY KEY,
  handle        TEXT NOT NULL UNIQUE,
  display_name  TEXT NOT NULL,
  headline      TEXT NOT NULL DEFAULT '',
  bio           TEXT NOT NULL DEFAULT '',
  avatar        TEXT NOT NULL DEFAULT '',
  cover         TEXT NOT NULL DEFAULT '',
  location      TEXT NOT NULL DEFAULT '',
  website       TEXT NOT NULL DEFAULT '',
  fields        TEXT NOT NULL DEFAULT '',
  status        TEXT NOT NULL DEFAULT 'active',
  messages      TEXT NOT NULL DEFAULT 'everyone',
  post_count    INTEGER NOT NULL DEFAULT 0,
  follower_count INTEGER NOT NULL DEFAULT 0,
  following_count INTEGER NOT NULL DEFAULT 0,
  last_active_at TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS community_groups (
  id            TEXT PRIMARY KEY,
  slug          TEXT NOT NULL UNIQUE,
  name          TEXT NOT NULL,
  description   TEXT NOT NULL DEFAULT '',
  avatar        TEXT NOT NULL DEFAULT '',
  cover         TEXT NOT NULL DEFAULT '',
  tint          TEXT NOT NULL DEFAULT 'blue',
  privacy       TEXT NOT NULL DEFAULT 'public',
  status        TEXT NOT NULL DEFAULT 'active',
  created_by    TEXT,
  member_count  INTEGER NOT NULL DEFAULT 0,
  post_count    INTEGER NOT NULL DEFAULT 0,
  featured      INTEGER NOT NULL DEFAULT 0,
  last_active_at TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS community_group_members (
  group_id    TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  role        TEXT NOT NULL DEFAULT 'member',
  status      TEXT NOT NULL DEFAULT 'active',
  created_at  TEXT NOT NULL,
  PRIMARY KEY (group_id, member_id)
);
CREATE INDEX IF NOT EXISTS community_group_members_member_idx ON community_group_members (member_id, status);

CREATE TABLE IF NOT EXISTS community_posts (
  id            TEXT PRIMARY KEY,
  member_id     TEXT NOT NULL,
  group_id      TEXT,
  parent_id     TEXT,
  kind          TEXT NOT NULL DEFAULT 'status',
  body          TEXT NOT NULL DEFAULT '',
  image         TEXT NOT NULL DEFAULT '',
  link_url      TEXT NOT NULL DEFAULT '',
  status        TEXT NOT NULL DEFAULT 'published',
  pinned        INTEGER NOT NULL DEFAULT 0,
  like_count    INTEGER NOT NULL DEFAULT 0,
  comment_count INTEGER NOT NULL DEFAULT 0,
  edited_at     TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS community_posts_feed_idx ON community_posts (parent_id, status, created_at);
CREATE INDEX IF NOT EXISTS community_posts_group_idx ON community_posts (group_id, created_at);
CREATE INDEX IF NOT EXISTS community_posts_member_idx ON community_posts (member_id, created_at);

CREATE TABLE IF NOT EXISTS community_likes (
  post_id     TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (post_id, member_id)
);

CREATE TABLE IF NOT EXISTS community_follows (
  follower_id TEXT NOT NULL,
  followed_id TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (follower_id, followed_id)
);
CREATE INDEX IF NOT EXISTS community_follows_followed_idx ON community_follows (followed_id);

CREATE TABLE IF NOT EXISTS community_blocks (
  blocker_id  TEXT NOT NULL,
  blocked_id  TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (blocker_id, blocked_id)
);

CREATE TABLE IF NOT EXISTS community_threads (
  id              TEXT PRIMARY KEY,
  subject         TEXT NOT NULL DEFAULT '',
  created_by      TEXT NOT NULL,
  last_message_at TEXT NOT NULL,
  created_at      TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS community_thread_members (
  thread_id     TEXT NOT NULL,
  member_id     TEXT NOT NULL,
  last_read_at  TEXT,
  left_at       TEXT,
  PRIMARY KEY (thread_id, member_id)
);
CREATE INDEX IF NOT EXISTS community_thread_members_member_idx ON community_thread_members (member_id);

CREATE TABLE IF NOT EXISTS community_messages (
  id          TEXT PRIMARY KEY,
  thread_id   TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  body        TEXT NOT NULL,
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS community_messages_thread_idx ON community_messages (thread_id, created_at);

CREATE TABLE IF NOT EXISTS community_notifications (
  id          TEXT PRIMARY KEY,
  member_id   TEXT NOT NULL,
  actor_id    TEXT,
  kind        TEXT NOT NULL,
  post_id     TEXT,
  group_id    TEXT,
  thread_id   TEXT,
  read_at     TEXT,
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS community_notifications_member_idx ON community_notifications (member_id, read_at, created_at);

CREATE TABLE IF NOT EXISTS community_reports (
  id           TEXT PRIMARY KEY,
  reporter_id  TEXT NOT NULL,
  target_kind  TEXT NOT NULL,
  target_id    TEXT NOT NULL,
  reason       TEXT NOT NULL DEFAULT '',
  status       TEXT NOT NULL DEFAULT 'open',
  note         TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  resolved_at  TEXT
);
CREATE INDEX IF NOT EXISTS community_reports_status_idx ON community_reports (status, created_at);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'community','community_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_base_path','community','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_visibility','public','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_who_can_join','members','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_moderation','off','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_group_creation','members','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_messaging','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_blocked_words','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_profile_fields','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_guidelines','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'community','community_notify_email','','string',datetime('now'),datetime('now'));

-- legacy: 0055 forums 9176
-- ============================================================================
-- 0055_forums.sql — Tools → Forums & Discussion Boards
-- ============================================================================
--
-- What Discourse, phpBB, bbPress, wpForo and Asgaros Forum have in common,
-- built on the site's own members (sign-in stays with Portal): a board of
-- categories and forums, topics made of numbered Markdown posts, and the
-- reading and moderation tools around them.
--
-- `forum_forums` — the board's structure, two kinds in one tree:
--   kind         category (a heading, top level only) | forum
--   parent_id    a forum's category, or its parent forum (a subforum)
--   read_access  everyone | members | paid | moderators
--   post_access  members | paid | moderators (starting topics and replying)
--   layout       discussion | qa (a topic's starter can accept an answer)
--   locked       1 = read only for everyone but moderators
--   moderation   inherit (the board's setting) | off | all
--   last_*       the newest visible post, for the board index
--
-- `forum_topics`
--   slug         unique, the topic's address
--   tags         ",tag,other," — commas round every tag so LIKE '%,x,%' finds one
--   status       published | pending (awaiting moderation) | hidden
--   sticky       0 normal | 1 sticky in its forum | 2 announcement (on every forum)
--   locked       1 = closed to new replies
--   solved_post_id  the accepted answer (Q&A forums)
--   last_number  the highest published post number, for unread counts
--
-- `forum_posts` — every post in a topic; number 1 is the opening post.
--   reply_to_id  the post this one answers, for "in reply to"
--   body         Markdown as typed; HTML only through `forums::render_markdown`
--   status       published | pending | hidden
--
-- `forum_profiles` — a member who has posted or set up their forum identity.
--   username     unique, lower-case [a-z0-9_.-], 3–30, the @mention
--   role         member | moderator (moderates every forum)
--   status       active | suspended (can read, cannot post, like or report)
--
-- `forum_reads` — the highest post number a member has seen, per topic.
-- `forum_subscriptions` — target_kind topic | forum: watching.
-- `forum_notifications` — kind: reply | mention | quote | like | solved |
--   watching (a new topic or reply in something watched) | moved
-- `forum_reports` — a post flagged to the moderators; status open |
--   resolved | dismissed.
--
-- Ships switched off.
CREATE TABLE IF NOT EXISTS forum_forums (
  id             TEXT PRIMARY KEY,
  parent_id      TEXT,
  kind           TEXT NOT NULL DEFAULT 'forum',
  slug           TEXT NOT NULL UNIQUE,
  name           TEXT NOT NULL,
  description    TEXT,
  icon           TEXT NOT NULL DEFAULT '',
  tint           TEXT NOT NULL DEFAULT 'blue',
  position       INTEGER NOT NULL DEFAULT 0,
  read_access    TEXT NOT NULL DEFAULT 'everyone',
  post_access    TEXT NOT NULL DEFAULT 'members',
  layout         TEXT NOT NULL DEFAULT 'discussion',
  locked         INTEGER NOT NULL DEFAULT 0,
  moderation     TEXT NOT NULL DEFAULT 'inherit',
  topic_count    INTEGER NOT NULL DEFAULT 0,
  post_count     INTEGER NOT NULL DEFAULT 0,
  last_topic_id  TEXT,
  last_post_id   TEXT,
  last_member_id TEXT,
  last_post_at   TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS forum_forums_parent_idx ON forum_forums (parent_id, position);

CREATE TABLE IF NOT EXISTS forum_topics (
  id              TEXT PRIMARY KEY,
  forum_id        TEXT NOT NULL,
  member_id       TEXT NOT NULL,
  title           TEXT NOT NULL,
  slug            TEXT NOT NULL UNIQUE,
  tags            TEXT NOT NULL DEFAULT '',
  status          TEXT NOT NULL DEFAULT 'published',
  sticky          INTEGER NOT NULL DEFAULT 0,
  locked          INTEGER NOT NULL DEFAULT 0,
  solved_post_id  TEXT,
  view_count      INTEGER NOT NULL DEFAULT 0,
  reply_count     INTEGER NOT NULL DEFAULT 0,
  like_count      INTEGER NOT NULL DEFAULT 0,
  last_number     INTEGER NOT NULL DEFAULT 1,
  first_post_id   TEXT,
  last_post_id    TEXT,
  last_member_id  TEXT,
  last_post_at    TEXT NOT NULL,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS forum_topics_forum_idx ON forum_topics (forum_id, status, sticky, last_post_at);
CREATE INDEX IF NOT EXISTS forum_topics_latest_idx ON forum_topics (status, last_post_at);
CREATE INDEX IF NOT EXISTS forum_topics_member_idx ON forum_topics (member_id, created_at);

CREATE TABLE IF NOT EXISTS forum_posts (
  id           TEXT PRIMARY KEY,
  topic_id     TEXT NOT NULL,
  member_id    TEXT NOT NULL,
  number       INTEGER NOT NULL DEFAULT 1,
  reply_to_id  TEXT,
  body         TEXT,
  status       TEXT NOT NULL DEFAULT 'published',
  like_count   INTEGER NOT NULL DEFAULT 0,
  edit_count   INTEGER NOT NULL DEFAULT 0,
  edited_at    TEXT,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS forum_posts_topic_idx ON forum_posts (topic_id, number);
CREATE INDEX IF NOT EXISTS forum_posts_member_idx ON forum_posts (member_id, created_at);
CREATE INDEX IF NOT EXISTS forum_posts_status_idx ON forum_posts (status, created_at);

CREATE TABLE IF NOT EXISTS forum_likes (
  post_id     TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (post_id, member_id)
);

CREATE TABLE IF NOT EXISTS forum_profiles (
  member_id      TEXT PRIMARY KEY,
  username       TEXT NOT NULL UNIQUE,
  display_name   TEXT NOT NULL,
  avatar         TEXT NOT NULL DEFAULT '',
  title          TEXT NOT NULL DEFAULT '',
  signature      TEXT,
  role           TEXT NOT NULL DEFAULT 'member',
  status         TEXT NOT NULL DEFAULT 'active',
  email_replies  INTEGER NOT NULL DEFAULT 1,
  topic_count    INTEGER NOT NULL DEFAULT 0,
  post_count     INTEGER NOT NULL DEFAULT 0,
  likes_received INTEGER NOT NULL DEFAULT 0,
  solutions      INTEGER NOT NULL DEFAULT 0,
  last_seen_at   TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS forum_reads (
  member_id    TEXT NOT NULL,
  topic_id     TEXT NOT NULL,
  last_number  INTEGER NOT NULL DEFAULT 0,
  updated_at   TEXT NOT NULL,
  PRIMARY KEY (member_id, topic_id)
);

CREATE TABLE IF NOT EXISTS forum_subscriptions (
  member_id    TEXT NOT NULL,
  target_kind  TEXT NOT NULL,
  target_id    TEXT NOT NULL,
  created_at   TEXT NOT NULL,
  PRIMARY KEY (member_id, target_kind, target_id)
);
CREATE INDEX IF NOT EXISTS forum_subscriptions_target_idx ON forum_subscriptions (target_kind, target_id);

CREATE TABLE IF NOT EXISTS forum_bookmarks (
  member_id   TEXT NOT NULL,
  post_id     TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (member_id, post_id)
);

CREATE TABLE IF NOT EXISTS forum_notifications (
  id          TEXT PRIMARY KEY,
  member_id   TEXT NOT NULL,
  actor_id    TEXT,
  kind        TEXT NOT NULL,
  topic_id    TEXT,
  post_id     TEXT,
  read_at     TEXT,
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS forum_notifications_member_idx ON forum_notifications (member_id, read_at, created_at);

CREATE TABLE IF NOT EXISTS forum_reports (
  id           TEXT PRIMARY KEY,
  reporter_id  TEXT NOT NULL,
  post_id      TEXT NOT NULL,
  reason       TEXT NOT NULL DEFAULT '',
  status       TEXT NOT NULL DEFAULT 'open',
  note         TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  resolved_at  TEXT
);
CREATE INDEX IF NOT EXISTS forum_reports_status_idx ON forum_reports (status, created_at);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'forums','forums_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_base_path','forums','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_visibility','public','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_who_can_post','members','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_moderation','off','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_edit_window','0','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_per_page','20','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_signatures','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_email_replies','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_blocked_words','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_guidelines','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'forums','forums_notify_email','','string',datetime('now'),datetime('now'));

-- legacy: 0056 property_idx 5714
-- ============================================================================
-- 0056_property_idx.sql — Tools → Properties: IDX (MLS listings on the site)
-- ============================================================================
--
-- IDX ("Internet Data Exchange") is how a broker shows the whole MLS — not
-- just their own listings — on their own site. Here a feed is a connection
-- to an MLS: the RESO Web API (OData, a bearer token from the MLS or its
-- vendor), or a JSON or CSV export at an address. Listings it brings in live
-- in `properties` beside the agency's own, marked `source = 'idx'`, and are
-- kept up to date by a scheduled sync; the MLS's rules travel with them:
-- "Listing courtesy of", the MLS's disclaimer and logo, and when the data
-- was last updated.
--
-- `properties`, new columns:
--   source          manual | idx
--   feed_id         the feed an IDX listing came from
--   listing_key     the feed's own key for it (RESO ListingKey), unique per feed
--   mls_number      the number buyers quote (RESO ListingId)
--   list_office, list_agent   who listed it — shown as "Listing courtesy of"
--   list_date       YYYY-MM-DD it came on the market (days on market)
--   mls_updated_at  the feed's ModificationTimestamp, for incremental syncs
--
-- `property_feeds`
--   kind            reso | json | csv
--   token           secret: the bearer token (RESO) — never shown back
--   resource        the OData resource, "Property" unless the MLS differs
--   odata_filter     an extra OData $filter (e.g. City eq 'Portland'), RESO only
--   office_id       only this office's listings (blank = the whole feed)
--   auto_publish    1 = new listings go live straight away
--   include_closed  1 = keep sold/leased listings (as Sold / Let)
--   sync_minutes    how often to sync; 0 = only when asked
--   status          active | paused
--   last_*          the last run, for the admin
-- `property_idx_runs` — one row per sync: what changed, or why it failed.
-- `property_saved_searches` — a member's saved search and how often to be
--   told about new matches: instant (hourly) | daily | weekly | off.
-- `property_alerts` — which listings a saved search has already sent.
-- `property_favorites` — a member's saved homes.
ALTER TABLE properties ADD COLUMN source TEXT NOT NULL DEFAULT 'manual';
ALTER TABLE properties ADD COLUMN feed_id TEXT;
ALTER TABLE properties ADD COLUMN listing_key TEXT NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN mls_number TEXT NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_office TEXT NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_agent TEXT NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN list_date TEXT NOT NULL DEFAULT '';
ALTER TABLE properties ADD COLUMN mls_updated_at TEXT NOT NULL DEFAULT '';
CREATE INDEX IF NOT EXISTS properties_feed_idx ON properties (feed_id, listing_key);
CREATE INDEX IF NOT EXISTS properties_source_idx ON properties (source, status);

CREATE TABLE IF NOT EXISTS property_feeds (
  id               TEXT PRIMARY KEY,
  name             TEXT NOT NULL,
  kind             TEXT NOT NULL DEFAULT 'reso',
  url              TEXT NOT NULL,
  token            TEXT NOT NULL DEFAULT '',
  resource         TEXT NOT NULL DEFAULT 'Property',
  odata_filter           TEXT NOT NULL DEFAULT '',
  office_id        TEXT NOT NULL DEFAULT '',
  mls_name         TEXT NOT NULL DEFAULT '',
  mls_logo         TEXT NOT NULL DEFAULT '',
  disclaimer       TEXT,
  auto_publish     INTEGER NOT NULL DEFAULT 1,
  include_closed   INTEGER NOT NULL DEFAULT 0,
  sync_minutes     INTEGER NOT NULL DEFAULT 360,
  status           TEXT NOT NULL DEFAULT 'active',
  last_sync_at     TEXT,
  last_full_at     TEXT,
  last_status      TEXT NOT NULL DEFAULT '',
  last_message     TEXT NOT NULL DEFAULT '',
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS property_idx_runs (
  id           TEXT PRIMARY KEY,
  feed_id      TEXT NOT NULL,
  full_sync    INTEGER NOT NULL DEFAULT 0,
  started_at   TEXT NOT NULL,
  finished_at  TEXT,
  added        INTEGER NOT NULL DEFAULT 0,
  updated      INTEGER NOT NULL DEFAULT 0,
  removed      INTEGER NOT NULL DEFAULT 0,
  skipped      INTEGER NOT NULL DEFAULT 0,
  status       TEXT NOT NULL DEFAULT 'running',
  message      TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS property_idx_runs_feed_idx ON property_idx_runs (feed_id, started_at);

CREATE TABLE IF NOT EXISTS property_saved_searches (
  id               TEXT PRIMARY KEY,
  member_id        TEXT NOT NULL,
  name             TEXT NOT NULL,
  query            TEXT NOT NULL DEFAULT '',
  frequency        TEXT NOT NULL DEFAULT 'daily',
  last_checked_at  TEXT,
  last_sent_at     TEXT,
  created_at       TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS property_saved_searches_member_idx ON property_saved_searches (member_id);

CREATE TABLE IF NOT EXISTS property_alerts (
  search_id    TEXT NOT NULL,
  property_id  TEXT NOT NULL,
  sent_at      TEXT NOT NULL,
  PRIMARY KEY (search_id, property_id)
);

CREATE TABLE IF NOT EXISTS property_favorites (
  member_id    TEXT NOT NULL,
  property_id  TEXT NOT NULL,
  created_at   TEXT NOT NULL,
  PRIMARY KEY (member_id, property_id)
);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'properties','properties_idx_registration','0','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_idx_alerts','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'properties','properties_map','true','boolean',datetime('now'),datetime('now'));

-- legacy: 0057 jobs 8997
-- ============================================================================
-- 0057_jobs.sql — Tools → Job Boards & Recruitment
-- ============================================================================
--
-- What WP Job Manager, Simple Job Board and JobSearch have in common: jobs
-- that companies post, the categories they are browsed by, the applications
-- candidates send, and the alerts people sign up for. The rules for every
-- column are `vuuut_core::jobs`.
--
-- `job_categories` — Engineering, Design, Sales… how the board is browsed.
--
-- `job_companies` — the employer a job is posted by.
--   status   active | hidden | pending (sent in with a public job post and
--            not yet approved; shown nowhere until it is)
--
-- `jobs` — one vacancy.
--   status           draft | pending | published | closed
--                    (pending = sent in from the site and waiting for review;
--                    closed = taken down by hand). Expiry is not a status: a
--                    job whose `expires_at` has passed is simply not listed,
--                    so nothing has to run at midnight to take it down.
--   job_types        comma-separated keys: full_time, part_time, contract…
--   workplace        onsite | remote | hybrid
--   salary_*_cents   hundredths of the site currency per `salary_period`
--                    (year | month | week | day | hour); 0 = not given
--   questions        screening questions, one per line
--   apply_method     form (on this site) | email | url
--   deadline         YYYY-MM-DD, applications close after this day
--   expires_at       YYYY-MM-DD, the listing leaves the board after this day
--   filled           the position has been filled (stays listed, marked)
--   submitter_*      who sent it in, for jobs posted from the site
--
-- `job_applications` — what candidates send.
--   status           new | reviewing | shortlisted | interview | offered |
--                    hired | rejected
--   answers          JSON [{"q","a"}] — the screening questions as asked
--   resume_path      relative to content/data/job-resumes/, never served
--                    publicly; staff download it through the admin
--   rating           0 (unrated) … 5
--   This is personal data: staff (Editor and above) only, never public.
--
-- `job_alerts` — "email me new jobs like these".
--   status           pending (confirmation sent) | active
--   token            the secret in the confirm and unsubscribe links
--   frequency        daily | weekly
--
-- Ships switched off: no public board until somebody turns it on.

CREATE TABLE IF NOT EXISTS job_categories (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  description TEXT NOT NULL DEFAULT '',
  tint        TEXT NOT NULL DEFAULT 'blue',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS job_companies (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  tagline     TEXT NOT NULL DEFAULT '',
  description TEXT,
  logo        TEXT NOT NULL DEFAULT '',
  website     TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  industry    TEXT NOT NULL DEFAULT '',
  size        TEXT NOT NULL DEFAULT '',
  location    TEXT NOT NULL DEFAULT '',
  linkedin    TEXT NOT NULL DEFAULT '',
  twitter     TEXT NOT NULL DEFAULT '',
  featured    INTEGER NOT NULL DEFAULT 0,
  status      TEXT NOT NULL DEFAULT 'active',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS jobs (
  id                  TEXT PRIMARY KEY,
  slug                TEXT NOT NULL UNIQUE,
  title               TEXT NOT NULL,
  status              TEXT NOT NULL DEFAULT 'draft',
  company_id          TEXT,
  category_id         TEXT,
  job_types           TEXT NOT NULL DEFAULT '',
  workplace           TEXT NOT NULL DEFAULT 'onsite',
  city                TEXT NOT NULL DEFAULT '',
  region              TEXT NOT NULL DEFAULT '',
  country             TEXT NOT NULL DEFAULT '',
  remote_region       TEXT NOT NULL DEFAULT '',
  salary_min_cents    INTEGER NOT NULL DEFAULT 0,
  salary_max_cents    INTEGER NOT NULL DEFAULT 0,
  salary_period       TEXT NOT NULL DEFAULT 'year',
  salary_hidden       INTEGER NOT NULL DEFAULT 0,
  experience          TEXT NOT NULL DEFAULT '',
  positions           INTEGER NOT NULL DEFAULT 1,
  summary             TEXT NOT NULL DEFAULT '',
  description         TEXT,
  description_lexical TEXT,
  description_html    TEXT,
  skills              TEXT NOT NULL DEFAULT '',
  benefits            TEXT,
  questions           TEXT,
  apply_method        TEXT NOT NULL DEFAULT 'form',
  apply_email         TEXT NOT NULL DEFAULT '',
  apply_url           TEXT NOT NULL DEFAULT '',
  deadline            TEXT NOT NULL DEFAULT '',
  expires_at          TEXT NOT NULL DEFAULT '',
  featured            INTEGER NOT NULL DEFAULT 0,
  filled              INTEGER NOT NULL DEFAULT 0,
  views               INTEGER NOT NULL DEFAULT 0,
  applications        INTEGER NOT NULL DEFAULT 0,
  submitter_name      TEXT NOT NULL DEFAULT '',
  submitter_email     TEXT NOT NULL DEFAULT '',
  keywords            TEXT NOT NULL DEFAULT '',
  seo_title           TEXT NOT NULL DEFAULT '',
  seo_description     TEXT NOT NULL DEFAULT '',
  published_at        TEXT,
  created_at          TEXT NOT NULL,
  updated_at          TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS jobs_status_idx ON jobs (status, expires_at);
CREATE INDEX IF NOT EXISTS jobs_company_idx ON jobs (company_id);
CREATE INDEX IF NOT EXISTS jobs_category_idx ON jobs (category_id);
CREATE INDEX IF NOT EXISTS jobs_published_idx ON jobs (published_at);

CREATE TABLE IF NOT EXISTS job_applications (
  id            TEXT PRIMARY KEY,
  job_id        TEXT,
  company_id    TEXT,
  status        TEXT NOT NULL DEFAULT 'new',
  name          TEXT NOT NULL,
  email         TEXT NOT NULL,
  phone         TEXT NOT NULL DEFAULT '',
  location      TEXT NOT NULL DEFAULT '',
  linkedin      TEXT NOT NULL DEFAULT '',
  portfolio     TEXT NOT NULL DEFAULT '',
  cover_letter  TEXT,
  answers       TEXT,
  resume_path   TEXT NOT NULL DEFAULT '',
  resume_name   TEXT NOT NULL DEFAULT '',
  resume_type   TEXT NOT NULL DEFAULT '',
  resume_size   INTEGER NOT NULL DEFAULT 0,
  rating        INTEGER NOT NULL DEFAULT 0,
  note          TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS job_applications_status_idx ON job_applications (status, created_at);
CREATE INDEX IF NOT EXISTS job_applications_job_idx ON job_applications (job_id);
CREATE INDEX IF NOT EXISTS job_applications_email_idx ON job_applications (email);

CREATE TABLE IF NOT EXISTS job_alerts (
  id           TEXT PRIMARY KEY,
  email        TEXT NOT NULL,
  keywords     TEXT NOT NULL DEFAULT '',
  category_id  TEXT,
  job_type     TEXT NOT NULL DEFAULT '',
  workplace    TEXT NOT NULL DEFAULT '',
  location     TEXT NOT NULL DEFAULT '',
  frequency    TEXT NOT NULL DEFAULT 'daily',
  status       TEXT NOT NULL DEFAULT 'pending',
  token        TEXT NOT NULL UNIQUE,
  last_sent_at TEXT,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS job_alerts_status_idx ON job_alerts (status, last_sent_at);
CREATE INDEX IF NOT EXISTS job_alerts_email_idx ON job_alerts (email);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'jobs','jobs_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_per_page','20','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_base_path','jobs','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_submissions','off','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_duration_days','30','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_applications','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_resume','optional','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_candidate_email','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_show_salary','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_hide_filled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'jobs','jobs_alerts','true','boolean',datetime('now'),datetime('now'));

-- legacy: 0058 affiliates 8180
-- ============================================================================
-- 0058_affiliates.sql — Tools → Affiliate Marketing & Management
-- ============================================================================
--
-- What AffiliateWP (an affiliate programme) and Pretty Links /
-- ThirstyAffiliates (short, tracked links to other sites) have in common.
-- The rules for every column are `vuuut_core::affiliates`.
--
-- `affiliates` — a member of the site who promotes it for a commission.
--   member_id     the site member the affiliate signs in as (one each)
--   code          what goes in their links: /?ref=code
--   status        pending | active | inactive | rejected
--   rate_type     default | percentage | flat   (default = the programme's)
--   rate          hundredths of a percent, or cents, by rate_type
--
-- `affiliate_visits` — somebody arrived through an affiliate's link.
--   ip_hash       salted hash, never the address itself
--   referral_id   set when the visit turned into a referral
--
-- `affiliate_referrals` — something an affiliate is owed for.
--   kind          sale (a store order) | signup (a new member) |
--                 subscription (a referred member's payment) | manual
--   reference     the order, member or payment it is for; unique per kind,
--                 so a replayed webhook or a reloaded page cannot pay twice
--   status        pending (waiting for approval) | unpaid (approved, owed) |
--                 paid | rejected
--   amount_cents  what the customer paid; commission_cents what is owed
--
-- `affiliate_orders` — a store order placed by a referred visitor, held
--   until it is paid (then it becomes a referral) or never is.
-- `affiliate_payouts` — money sent to an affiliate, and the referrals it paid.
-- `affiliate_creatives` — banners and text the portal offers affiliates.
--
-- `affiliate_links` — cloaked links: /go/slug → somewhere else, counted.
--   redirect      301 | 302 | 307
--   forward_params pass the visitor's query string on
-- `affiliate_link_clicks` — clicks per link per day (one row each).
--
-- Ships switched off: no portal and no tracking until somebody turns it on.

CREATE TABLE IF NOT EXISTS affiliates (
  id            TEXT PRIMARY KEY,
  member_id     TEXT NOT NULL UNIQUE,
  code          TEXT NOT NULL UNIQUE,
  name          TEXT NOT NULL,
  email         TEXT NOT NULL,
  status        TEXT NOT NULL DEFAULT 'pending',
  rate_type     TEXT NOT NULL DEFAULT 'default',
  rate          INTEGER NOT NULL DEFAULT 0,
  payment_email TEXT NOT NULL DEFAULT '',
  website       TEXT NOT NULL DEFAULT '',
  promotion     TEXT,
  notes         TEXT,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS affiliates_status_idx ON affiliates (status);

CREATE TABLE IF NOT EXISTS affiliate_visits (
  id           TEXT PRIMARY KEY,
  affiliate_id TEXT NOT NULL,
  url          TEXT NOT NULL DEFAULT '',
  referrer     TEXT NOT NULL DEFAULT '',
  campaign     TEXT NOT NULL DEFAULT '',
  ip_hash      TEXT NOT NULL DEFAULT '',
  referral_id  TEXT,
  created_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS affiliate_visits_affiliate_idx ON affiliate_visits (affiliate_id, created_at);
CREATE INDEX IF NOT EXISTS affiliate_visits_created_idx ON affiliate_visits (created_at);

CREATE TABLE IF NOT EXISTS affiliate_referrals (
  id               TEXT PRIMARY KEY,
  affiliate_id     TEXT NOT NULL,
  visit_id         TEXT,
  kind             TEXT NOT NULL,
  reference        TEXT NOT NULL,
  description      TEXT NOT NULL DEFAULT '',
  amount_cents     INTEGER NOT NULL DEFAULT 0,
  commission_cents INTEGER NOT NULL DEFAULT 0,
  currency         TEXT NOT NULL DEFAULT 'USD',
  status           TEXT NOT NULL DEFAULT 'pending',
  payout_id        TEXT,
  created_at       TEXT NOT NULL,
  updated_at       TEXT NOT NULL,
  UNIQUE (kind, reference)
);
CREATE INDEX IF NOT EXISTS affiliate_referrals_affiliate_idx ON affiliate_referrals (affiliate_id, status);
CREATE INDEX IF NOT EXISTS affiliate_referrals_status_idx ON affiliate_referrals (status, created_at);

CREATE TABLE IF NOT EXISTS affiliate_orders (
  order_id     TEXT PRIMARY KEY,
  affiliate_id TEXT NOT NULL,
  visit_id     TEXT,
  created_at   TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS affiliate_payouts (
  id           TEXT PRIMARY KEY,
  affiliate_id TEXT NOT NULL,
  amount_cents INTEGER NOT NULL,
  currency     TEXT NOT NULL DEFAULT 'USD',
  method       TEXT NOT NULL DEFAULT 'manual',
  reference    TEXT NOT NULL DEFAULT '',
  note         TEXT NOT NULL DEFAULT '',
  referrals    INTEGER NOT NULL DEFAULT 0,
  created_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS affiliate_payouts_affiliate_idx ON affiliate_payouts (affiliate_id, created_at);

CREATE TABLE IF NOT EXISTS affiliate_creatives (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  kind        TEXT NOT NULL DEFAULT 'image',
  image       TEXT NOT NULL DEFAULT '',
  text        TEXT NOT NULL DEFAULT '',
  url         TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'active',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS affiliate_links (
  id             TEXT PRIMARY KEY,
  slug           TEXT NOT NULL UNIQUE,
  title          TEXT NOT NULL DEFAULT '',
  target_url     TEXT NOT NULL,
  redirect       INTEGER NOT NULL DEFAULT 307,
  nofollow       INTEGER NOT NULL DEFAULT 1,
  sponsored      INTEGER NOT NULL DEFAULT 1,
  forward_params INTEGER NOT NULL DEFAULT 0,
  category       TEXT NOT NULL DEFAULT '',
  notes          TEXT NOT NULL DEFAULT '',
  status         TEXT NOT NULL DEFAULT 'active',
  clicks         INTEGER NOT NULL DEFAULT 0,
  last_click_at  TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS affiliate_link_clicks (
  link_id TEXT NOT NULL,
  day     TEXT NOT NULL,
  clicks  INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (link_id, day)
);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'affiliates','affiliates_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_intro','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_terms','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_base_path','affiliates','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_param','ref','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_cookie_days','30','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_credit','last','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_rate_type','percentage','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_rate','20','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_signup_commission','0','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_recurring','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_auto_approve','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_auto_approve_referrals','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_min_payout','50','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_links_enabled','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'affiliates','affiliates_link_prefix','go','string',datetime('now'),datetime('now'));

-- legacy: 0059 staff_roles 2583
-- ============================================================================
-- 0059_staff_roles.sql — Tools → User Roles & Permissions
-- ============================================================================
--
-- What User Role Editor, Members and PublishPress Capabilities add to a
-- site's fixed roles. The built-in roles' grants stay in the `permissions`
-- setting (0018); this adds the rest. Rules: `vuuut_core::permissions`.
--
-- `staff_roles` — a custom role: "Shop manager", "SEO editor"…
--   slug        unique, never a built-in role's name
--   base_role   Administrator | Editor | Author | Contributor — the built-in
--               role its holders keep in `roles_users`, which decides
--               everything this module does not (staff management, the
--               Admin API). The custom role decides tools, settings and
--               content.
--   grants      JSON, the same shape as one role in the `permissions` setting
--
-- `staff_role_assignments` — who holds a custom role. Ignored (the person
--   falls back to their built-in role) whenever their built-in role is no
--   longer the custom role's base — e.g. changed under Settings → Staff —
--   so a stale assignment can never widen anything.
--
-- `staff_user_overrides` — per-person exceptions on top of their role:
--   JSON {"tools":{key:access}, "settings":{…}, "posts", "pages", "tags"}.
--
-- `permission_events` — who changed what, when.

CREATE TABLE IF NOT EXISTS staff_roles (
  slug        TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  base_role   TEXT NOT NULL DEFAULT 'Editor',
  color       TEXT NOT NULL DEFAULT 'blue',
  grants      TEXT,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS staff_role_assignments (
  user_id     TEXT PRIMARY KEY,
  role_slug   TEXT NOT NULL,
  assigned_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS staff_role_assignments_role_idx ON staff_role_assignments (role_slug);

CREATE TABLE IF NOT EXISTS staff_user_overrides (
  user_id    TEXT PRIMARY KEY,
  overrides  TEXT,
  note       TEXT NOT NULL DEFAULT '',
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS permission_events (
  id         TEXT PRIMARY KEY,
  actor_id   TEXT NOT NULL DEFAULT '',
  actor_name TEXT NOT NULL DEFAULT '',
  action     TEXT NOT NULL,
  subject    TEXT NOT NULL DEFAULT '',
  detail     TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS permission_events_created_idx ON permission_events (created_at);

-- legacy: 0060 support 7455
-- ============================================================================
-- 0060_support.sql — Tools → Live Chat & Customer Support
-- ============================================================================
--
-- A chat widget on the public site and an inbox in the admin — what
-- Chatway, Tawk.to, Tidio, Chatwoot and LiveChat do. The rules for every
-- column are `vuuut_core::support`.
--
-- `support_visitors` — somebody who opened the widget and wrote.
--   token_hash   sha-256 of the random token in their `vuuut-chat` cookie;
--                the token itself is never stored
--   member_id    the site member, when they were signed in
--   blocked      1: their messages are refused (and anyone on the same
--                ip_hash who has no cookie yet)
--   ip_hash      salted hash, never the address itself
--
-- `support_conversations` — one thread between a visitor and the team.
--   number       #1, #2… for people to refer to
--   channel      chat (live) | form (a message left while away)
--   status       open | pending (waiting on the visitor) | resolved
--   assignee_id  the staff user it belongs to, or NULL
--   unread_agent visitor messages no agent has opened yet
--   last_from    visitor | agent — who spoke last
--   rating       1 good, -1 bad, 0 not rated
--   *_typing_at  the last keystroke each side reported
--   emailed_at   the last time the visitor was emailed a reply they missed
--
-- `support_messages` — one message. `seq` counts up within a conversation,
--   and is what the widget and the inbox poll "after".
--   author       visitor | agent | note (private, staff only) | system
--
-- `support_canned` — saved replies, inserted with /shortcut.
-- `support_articles` — help articles the widget can search.
-- `support_presence` — when each agent's inbox last checked in.
--
-- Ships switched off: no widget on any page until somebody turns it on.

CREATE TABLE IF NOT EXISTS support_visitors (
  id            TEXT PRIMARY KEY,
  token_hash    TEXT NOT NULL UNIQUE,
  name          TEXT NOT NULL DEFAULT '',
  email         TEXT NOT NULL DEFAULT '',
  member_id     TEXT,
  blocked       INTEGER NOT NULL DEFAULT 0,
  ip_hash       TEXT NOT NULL DEFAULT '',
  user_agent    TEXT NOT NULL DEFAULT '',
  last_page     TEXT NOT NULL DEFAULT '',
  first_seen_at TEXT NOT NULL,
  last_seen_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS support_visitors_ip_idx ON support_visitors (ip_hash);

CREATE TABLE IF NOT EXISTS support_conversations (
  id                TEXT PRIMARY KEY,
  number            INTEGER NOT NULL UNIQUE,
  visitor_id        TEXT NOT NULL,
  channel           TEXT NOT NULL DEFAULT 'chat',
  status            TEXT NOT NULL DEFAULT 'open',
  assignee_id       TEXT,
  page_url          TEXT NOT NULL DEFAULT '',
  referrer          TEXT NOT NULL DEFAULT '',
  labels            TEXT NOT NULL DEFAULT '',
  unread_agent      INTEGER NOT NULL DEFAULT 0,
  last_from         TEXT NOT NULL DEFAULT 'visitor',
  last_preview      TEXT NOT NULL DEFAULT '',
  last_message_at   TEXT NOT NULL,
  first_response_at TEXT,
  resolved_at       TEXT,
  rating            INTEGER NOT NULL DEFAULT 0,
  rating_comment    TEXT NOT NULL DEFAULT '',
  visitor_seen_at   TEXT,
  visitor_typing_at TEXT,
  agent_typing_at   TEXT,
  agent_typing_name TEXT NOT NULL DEFAULT '',
  emailed_at        TEXT,
  created_at        TEXT NOT NULL,
  updated_at        TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS support_conversations_status_idx ON support_conversations (status, last_message_at);
CREATE INDEX IF NOT EXISTS support_conversations_visitor_idx ON support_conversations (visitor_id);
CREATE INDEX IF NOT EXISTS support_conversations_assignee_idx ON support_conversations (assignee_id);

CREATE TABLE IF NOT EXISTS support_messages (
  id              TEXT PRIMARY KEY,
  conversation_id TEXT NOT NULL,
  seq             INTEGER NOT NULL,
  author          TEXT NOT NULL,
  user_id         TEXT,
  author_name     TEXT NOT NULL DEFAULT '',
  body            TEXT NOT NULL,
  created_at      TEXT NOT NULL,
  UNIQUE (conversation_id, seq)
);

CREATE TABLE IF NOT EXISTS support_canned (
  id         TEXT PRIMARY KEY,
  shortcut   TEXT NOT NULL UNIQUE,
  title      TEXT NOT NULL,
  body       TEXT NOT NULL,
  uses       INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS support_articles (
  id         TEXT PRIMARY KEY,
  title      TEXT NOT NULL,
  body       TEXT NOT NULL,
  category   TEXT NOT NULL DEFAULT '',
  status     TEXT NOT NULL DEFAULT 'published',
  position   INTEGER NOT NULL DEFAULT 0,
  views      INTEGER NOT NULL DEFAULT 0,
  helpful    INTEGER NOT NULL DEFAULT 0,
  unhelpful  INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS support_presence (
  user_id      TEXT PRIMARY KEY,
  away         INTEGER NOT NULL DEFAULT 0,
  last_seen_at TEXT NOT NULL
);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'support','support_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_greeting','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_reply_time','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_away_message','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_color','#FF1A75','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_position','right','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_prechat','optional','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_availability','auto','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_offline','form','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_hours_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_hours_days','1,2,3,4,5','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_hours_open','09:00','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_hours_close','17:00','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_timezone','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_rating','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_articles','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_email_replies','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_auto_close_hours','24','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_hide_paths','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'support','support_sound','true','boolean',datetime('now'),datetime('now'));

-- legacy: 0061 sliders 1639
-- ============================================================================
-- 0061_sliders.sql — Tools → Slider & Carousel
-- ============================================================================
--
-- One row per slider. Everything about it — kind, source, layout, motion,
-- navigation, style and the slides themselves — is one JSON document in
-- `data`, read and made safe by `vuuut_core::sliders::{parse, normalise}`.
-- Keeping it one document means a save is one write: a slider can never be
-- half old settings and half new slides.
--
--   name    what staff call it in the admin
--   slug    the handle themes use: {{slider "spring-sale"}}; unique
--   status  active (shown wherever it is placed) | draft (shows nothing)
--   kind    slider | carousel | ticker | gallery | coverflow — a copy of
--           data.kind, kept so the list can show it without parsing JSON
--   data    the document (TEXT here, MEDIUMTEXT on MySQL; read through
--           `types::Text`)
--
-- Posts and pages keep only a placeholder naming the slider
-- (<div class="kg-card kg-slider-card" data-slider="…">), so editing a
-- slider updates every page it is on, and deleting one removes it everywhere.

CREATE TABLE IF NOT EXISTS sliders (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  status      VARCHAR(16) NOT NULL DEFAULT 'active',
  kind        VARCHAR(16) NOT NULL DEFAULT 'slider',
  data        TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS sliders_updated ON sliders(updated_at);

-- legacy: 0062 images_webp 657
-- ============================================================================
-- 0062_images_webp.sql — Settings → Images → Convert uploads to WebP
-- ============================================================================
--
-- The row `SettingsCache::set` UPDATEs. OFF: it changes the format, and so
-- the file name, of what people upload — a decision somebody makes, not
-- something an upgrade does to them. It only acts with images_optimize on.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'images','images_webp','false','boolean',datetime('now'),datetime('now'));

-- legacy: 0063 ecom_documents 2769
-- ============================================================================
-- 0063_ecom_documents.sql — Store → Invoices & packing slips
-- ============================================================================
--
-- ecom_invoices: one row per order that has had an invoice made. The number
-- is its own gap-free sequence (`seq`, unique, so two invoices made at the
-- same instant cannot share one), spelled out once in `number` with the
-- prefix in force when it was issued, and never changed after. Not a column
-- on ecom_orders: most orders never need one, and an order's own insert stays
-- as it was.
--
-- The settings rows exist so `SettingsCache::set` has something to UPDATE;
-- their values are the ones vuuut_core::ecom_docs reads as defaults.
CREATE TABLE IF NOT EXISTS ecom_invoices (
  order_id    TEXT PRIMARY KEY,
  seq         INTEGER NOT NULL UNIQUE,
  number      TEXT NOT NULL,
  issued_at   TEXT NOT NULL
);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'ecom','ecom_doc_company','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_address','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_tax_label','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_tax_id','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_contact','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_logo','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_footer','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_prefix','INV-','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_suffix','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_padding','5','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_start','1','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_paper','a4','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_accent','#984059','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_show_sku','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_slip_prices','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_attach','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ecom','ecom_doc_customer','true','boolean',datetime('now'),datetime('now'));

-- legacy: 0064 maintenance 1805
-- ============================================================================
-- 0064_maintenance.sql — Tools → Maintenance & Coming soon
-- ============================================================================
--
-- The tool's settings, and the end of the Page Builder's own maintenance
-- switch (builder_maintenance / builder_maintenance_page), which it replaces.
-- The page it shows is a builder template of kind 'maintenance', so no table.
-- Off by default: closing a site is somebody's decision.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'maintenance','maintenance_mode','off','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_design','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_ends_at','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_auto_off','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_key','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_allow_paths','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_allow_ips','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_frame','full','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_retry_hours','1','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maintenance','maintenance_title','','string',datetime('now'),datetime('now'));
DELETE FROM settings WHERE key IN ('builder_maintenance', 'builder_maintenance_page');

-- legacy: 0065 tables 1560
-- ============================================================================
-- 0065_tables.sql — Tools → Tables
-- ============================================================================
--
-- One row per table. Columns, rows of cells, features, style and responsive
-- behaviour are one JSON document in `data`, read and made safe by
-- `vuuut_core::tables::{parse, normalise}`, so a save is one write.
--
--   name    what staff call it in the admin
--   slug    the handle themes use: {{table "price-list"}}; unique
--   status  active (shown wherever it is placed) | draft (shows nothing)
--   cols    how many columns, rows how many rows — copies kept so the list
--           can show them without parsing JSON
--   data    the document (TEXT here, MEDIUMTEXT on MySQL; read through `types::Text`)
--
-- The name is data_tables because TABLES is a MySQL keyword.
--
-- Posts and pages keep only a placeholder naming the table
-- (<div class="kg-card kg-table-card" data-table="…">), so editing a table
-- updates every page it is on, and deleting one removes it everywhere.

CREATE TABLE IF NOT EXISTS data_tables (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  status      VARCHAR(16) NOT NULL DEFAULT 'active',
  cols        INTEGER NOT NULL DEFAULT 0,
  rows_count  INTEGER NOT NULL DEFAULT 0,
  data        TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS data_tables_updated ON data_tables(updated_at);

-- legacy: 0066 network_address 344
-- 0066_network_address.sql — Social Networking's public pages move from
-- /community/ to /network/ by default. Only sites still on the old default
-- move; a chosen address is left alone. Old links redirect.
UPDATE settings SET value = 'network' WHERE `key` = 'community_base_path' AND (value = 'community' OR value = '' OR value IS NULL);

-- legacy: 0067 mega_menus 1410
-- ============================================================================
-- 0067_mega_menus.sql — Tools → Navigations & Menus → Mega menus
-- ============================================================================
--
-- One row per mega menu. Its items, panels, blocks and settings are one JSON
-- document in `data`, read and made safe by
-- `vuuut_core::megamenu::{parse, normalise}`, so a save is one write.
--
--   name    what staff call it in the admin
--   slug    the handle themes use: {{mega_menu "main"}}; unique
--   items   how many top-level items — kept so the list need not parse JSON
--   data    the document (TEXT here, MEDIUMTEXT on MySQL; read through `types::Text`)
--
-- `mega_menu_primary` names the menu (by id) that `{{navigation}}` draws in
-- place of the primary navigation; empty means the ordinary menu.

CREATE TABLE IF NOT EXISTS mega_menus (
  id          VARCHAR(24) PRIMARY KEY,
  name        VARCHAR(191) NOT NULL,
  slug        VARCHAR(80) NOT NULL UNIQUE,
  items       INTEGER NOT NULL DEFAULT 0,
  data        TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS mega_menus_updated ON mega_menus(updated_at);

INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'site','mega_menu_primary','','string',datetime('now'),datetime('now'));

-- legacy: 0068 menu_options 787
-- Tools → Navigations & Menus, two more settings:
--   navigation_locales_shared  []  language codes that show the default
--                                  language's primary and secondary menus
--                                  instead of their own (which are kept).
--   navigation_extra           []  extra menus for every language:
--                                  [{name, slug, items}], reached by
--                                  {{navigation type="<slug>"}}.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'multilingual','navigation_locales_shared','[]','array',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'site','navigation_extra','[]','array',datetime('now'),datetime('now'));

-- legacy: 0069 collection_parent 385
-- Store collections in two levels: a department (Kids) and the collections
-- under it (Girls 8Y–15Y). `parent_id` is the department's id, '' for a
-- top-level collection. One level only; the admin keeps it that way.
ALTER TABLE ecom_collections ADD COLUMN parent_id TEXT NOT NULL DEFAULT '';
CREATE INDEX IF NOT EXISTS ecom_collections_parent_idx ON ecom_collections (parent_id);

-- legacy: 0070 backup_keep 542
-- ============================================================================
-- 0070_backup_keep.sql — how many backups are kept
-- ============================================================================
--
-- Until now always ten (vuuut_api::backups::MAX_BACKUPS); Backup & Migration
-- lets the site choose. Read by vuuut_api::backups::keep.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'backups','backup_keep','10','number',datetime('now'),datetime('now'));

-- legacy: 0071 announcements_comments 2667
-- ============================================================================
-- 0071_announcements_comments.sql — many announcements; finer comment rules
-- ============================================================================
--
-- `announcements` — Tools → Announcement keeps a list instead of one bar.
--   title       what staff call it; never shown on the site
--   content     Markdown, shown in the bar
--   background  dark | light | accent (Ghost's three)
--   visibility  JSON array of visitors | free_members | paid_members
--   starts_at   UTC; NULL = as soon as it is on
--   ends_at     UTC; NULL = until it is switched off. Expiry is not a status:
--               a bar past its end is simply not live.
--   status      on | off (switched off by hand)
--   priority    higher wins when several are live for the same visitor
-- vuuut_api::announcements keeps Ghost's announcement_* settings in step
-- with the top live one, so themes and the Admin API see what is showing.
-- The single announcement a site already had becomes the first row.
CREATE TABLE IF NOT EXISTS announcements (
  id          VARCHAR(24) PRIMARY KEY,
  title       VARCHAR(191) NOT NULL,
  content     TEXT NOT NULL,
  background  VARCHAR(16) NOT NULL DEFAULT 'dark',
  visibility  VARCHAR(191) NOT NULL DEFAULT '[]',
  starts_at   VARCHAR(32),
  ends_at     VARCHAR(32),
  status      VARCHAR(16) NOT NULL DEFAULT 'on',
  priority    BIGINT NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL,
  updated_at  VARCHAR(32) NOT NULL
);
CREATE INDEX IF NOT EXISTS announcements_status ON announcements (status);

INSERT INTO announcements (id,title,content,background,visibility,status,priority,created_at,updated_at)
SELECT lower(hex(randomblob(12))),'Announcement',c.value,
  COALESCE((SELECT value FROM settings WHERE key='announcement_background'),'dark'),
  COALESCE((SELECT value FROM settings WHERE key='announcement_visibility'),'[]'),
  'on',0,datetime('now'),datetime('now')
FROM settings c WHERE c.key='announcement_content' AND c.value IS NOT NULL AND c.value <> '';

-- Comments: which paid tiers may comment when commenting is "paid" (empty =
-- every paid member), and who may read comments at all:
-- everyone | members | paid.
INSERT OR IGNORE INTO settings (id,`group`,key,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'comments','comments_tiers','[]','array',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'comments','comments_visibility','everyone','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'comments','comments_last_audience','all','string',datetime('now'),datetime('now'));

-- legacy: 0072 builder_vbuilder_rename 1074
-- The page builder's imported-layout metadata was keyed "elementor" and its
-- opaque widget kind was "elementor-widget"; both are now "vbuilder". Cached
-- HTML is redrawn on start (the style marker moved to data-vb-vbuilder="7"),
-- so only the class name of the opaque widget is patched here.
UPDATE builder_layouts SET data = REPLACE(REPLACE(data, '"elementor-widget"', '"vbuilder-widget"'), '"elementor":', '"vbuilder":')
 WHERE data LIKE '%elementor%';
UPDATE builder_layouts SET html = REPLACE(html, 'vb-w-elementor-widget', 'vb-w-vbuilder-widget')
 WHERE html LIKE '%vb-w-elementor-widget%';
UPDATE builder_templates SET data = REPLACE(REPLACE(data, '"elementor-widget"', '"vbuilder-widget"'), '"elementor":', '"vbuilder":')
 WHERE data LIKE '%elementor%';
UPDATE builder_templates SET html = REPLACE(html, 'vb-w-elementor-widget', 'vb-w-vbuilder-widget')
 WHERE html LIKE '%vb-w-elementor-widget%';
UPDATE builder_revisions SET data = REPLACE(REPLACE(data, '"elementor-widget"', '"vbuilder-widget"'), '"elementor":', '"vbuilder":')
 WHERE data LIKE '%elementor%';

-- legacy: 0073 ims 15858
-- ============================================================================
-- 0073_ims.sql — Apps → Institute Management System
-- ============================================================================
--
-- One institute — a school, a college or a university — run from the admin
-- and shown on the site. The rules for every column are `vuuut_core::ims`.
--
-- `ims_sessions` — academic years ("2026–27"). One is `current`.
--
-- `ims_departments` — faculties and departments (a school uses them for its
--   subject departments). `parent_id` nests a department under a faculty.
--   kind        faculty | department | office
--
-- `ims_programs` — what a student is admitted to: a class or grade at a
--   school ("Grade 6"), a programme at a college or university ("BSc
--   Computer Science"). `admissions_open` puts it on the admissions form;
--   `public` on the site.
--
-- `ims_sections` — a program's group for one session: "Grade 6 · A",
--   "BSc CS · 2026 batch". `teacher_id` is the class teacher or adviser.
--
-- `ims_subjects` — subjects (school) or courses (college, university).
--   `lms_course_id` links one to a course in Apps → LMS, which is how its
--   online lessons reach the student portal.
--
-- `ims_staff` — teachers, faculty and office staff. `public` puts a person
--   in the site's faculty directory.
--
-- `ims_students` — enrolled students. Personal data: staff only, never
--   public. A student reaches their own record through the portal by signing
--   in as a member with the student's or guardian's email. `member_id` is
--   set when staff give portal access from the admin.
--   status      active | graduated | left | suspended
--
-- `ims_applications` — admission applications sent from the site.
--   status      new | reviewing | accepted | rejected | enrolled
--   ref         the applicant's application number (APP-2026-0001)
--
-- `ims_timetable` — one weekly period: day 1 (Monday) … 7, HH:MM times.
--
-- `ims_attendance` — one student on one day (YYYY-MM-DD).
--   status      present | absent | late | excused
--
-- `ims_exams`, `ims_marks` — an exam (a term test, a midterm, a final) and
--   the score each student got in each subject. `published` shows results
--   in the portal and the public result lookup.
--
-- `ims_grades` — the grade scale: a letter from a minimum percentage, with
--   a grade point.
--
-- `ims_fee_plans`, `ims_invoices`, `ims_payments` — fees. A plan can be
--   linked to a store product (`product_id`, Apps → E-commerce): a paid
--   order for that product from a student's or guardian's email settles
--   that student's oldest open invoice of the plan.
--   invoice status   unpaid | partial | paid | void
--
-- `ims_notices` — the notice board. audience: public | students | staff.
--
-- `ims_calendar` — the academic calendar: terms, holidays, exams, events.
--
-- Ships switched off: no public pages until somebody turns them on.

CREATE TABLE IF NOT EXISTS ims_sessions (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  starts_on   TEXT NOT NULL DEFAULT '',
  ends_on     TEXT NOT NULL DEFAULT '',
  is_current  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_departments (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  slug        TEXT NOT NULL UNIQUE,
  kind        TEXT NOT NULL DEFAULT 'department',
  parent_id   TEXT,
  head_id     TEXT,
  summary     TEXT NOT NULL DEFAULT '',
  description TEXT,
  image       TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_programs (
  id              TEXT PRIMARY KEY,
  name            TEXT NOT NULL,
  slug            TEXT NOT NULL UNIQUE,
  code            TEXT NOT NULL DEFAULT '',
  department_id   TEXT,
  level           TEXT NOT NULL DEFAULT '',
  duration        TEXT NOT NULL DEFAULT '',
  credits         INTEGER NOT NULL DEFAULT 0,
  seats           INTEGER NOT NULL DEFAULT 0,
  fee_label       TEXT NOT NULL DEFAULT '',
  summary         TEXT NOT NULL DEFAULT '',
  description     TEXT,
  eligibility     TEXT,
  image           TEXT NOT NULL DEFAULT '',
  admissions_open INTEGER NOT NULL DEFAULT 1,
  public          INTEGER NOT NULL DEFAULT 1,
  sort_order      INTEGER NOT NULL DEFAULT 0,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_programs_department_idx ON ims_programs (department_id);

CREATE TABLE IF NOT EXISTS ims_sections (
  id          TEXT PRIMARY KEY,
  program_id  TEXT NOT NULL,
  session_id  TEXT,
  name        TEXT NOT NULL,
  room        TEXT NOT NULL DEFAULT '',
  teacher_id  TEXT,
  capacity    INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_sections_program_idx ON ims_sections (program_id, session_id);

CREATE TABLE IF NOT EXISTS ims_subjects (
  id            TEXT PRIMARY KEY,
  code          TEXT NOT NULL DEFAULT '',
  name          TEXT NOT NULL,
  program_id    TEXT,
  credits       INTEGER NOT NULL DEFAULT 0,
  kind          TEXT NOT NULL DEFAULT 'core',
  teacher_id    TEXT,
  lms_course_id TEXT,
  summary       TEXT NOT NULL DEFAULT '',
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_subjects_program_idx ON ims_subjects (program_id);

CREATE TABLE IF NOT EXISTS ims_staff (
  id             TEXT PRIMARY KEY,
  name           TEXT NOT NULL,
  slug           TEXT NOT NULL UNIQUE,
  designation    TEXT NOT NULL DEFAULT '',
  department_id  TEXT,
  kind           TEXT NOT NULL DEFAULT 'teaching',
  email          TEXT NOT NULL DEFAULT '',
  phone          TEXT NOT NULL DEFAULT '',
  photo          TEXT NOT NULL DEFAULT '',
  bio            TEXT,
  qualifications TEXT NOT NULL DEFAULT '',
  specialisation TEXT NOT NULL DEFAULT '',
  joined_on      TEXT NOT NULL DEFAULT '',
  status         TEXT NOT NULL DEFAULT 'active',
  public         INTEGER NOT NULL DEFAULT 1,
  sort_order     INTEGER NOT NULL DEFAULT 0,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_staff_department_idx ON ims_staff (department_id);

CREATE TABLE IF NOT EXISTS ims_students (
  id                TEXT PRIMARY KEY,
  admission_no      TEXT NOT NULL UNIQUE,
  roll_no           TEXT NOT NULL DEFAULT '',
  name              TEXT NOT NULL,
  email             TEXT NOT NULL DEFAULT '',
  phone             TEXT NOT NULL DEFAULT '',
  dob               TEXT NOT NULL DEFAULT '',
  gender            TEXT NOT NULL DEFAULT '',
  blood_group       TEXT NOT NULL DEFAULT '',
  photo             TEXT NOT NULL DEFAULT '',
  address           TEXT NOT NULL DEFAULT '',
  guardian_name     TEXT NOT NULL DEFAULT '',
  guardian_relation TEXT NOT NULL DEFAULT '',
  guardian_phone    TEXT NOT NULL DEFAULT '',
  guardian_email    TEXT NOT NULL DEFAULT '',
  program_id        TEXT,
  section_id        TEXT,
  session_id        TEXT,
  status            TEXT NOT NULL DEFAULT 'active',
  admitted_on       TEXT NOT NULL DEFAULT '',
  member_id         TEXT,
  notes             TEXT,
  created_at        TEXT NOT NULL,
  updated_at        TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_students_section_idx ON ims_students (section_id, status);
CREATE INDEX IF NOT EXISTS ims_students_program_idx ON ims_students (program_id, status);
CREATE INDEX IF NOT EXISTS ims_students_email_idx ON ims_students (email);
CREATE INDEX IF NOT EXISTS ims_students_guardian_idx ON ims_students (guardian_email);

CREATE TABLE IF NOT EXISTS ims_applications (
  id              TEXT PRIMARY KEY,
  ref             TEXT NOT NULL UNIQUE,
  program_id      TEXT,
  session_id      TEXT,
  name            TEXT NOT NULL,
  email           TEXT NOT NULL,
  phone           TEXT NOT NULL DEFAULT '',
  dob             TEXT NOT NULL DEFAULT '',
  gender          TEXT NOT NULL DEFAULT '',
  address         TEXT NOT NULL DEFAULT '',
  guardian_name   TEXT NOT NULL DEFAULT '',
  guardian_phone  TEXT NOT NULL DEFAULT '',
  guardian_email  TEXT NOT NULL DEFAULT '',
  previous_school TEXT NOT NULL DEFAULT '',
  previous_result TEXT NOT NULL DEFAULT '',
  message         TEXT,
  status          TEXT NOT NULL DEFAULT 'new',
  student_id      TEXT,
  note            TEXT,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_applications_status_idx ON ims_applications (status, created_at);
CREATE INDEX IF NOT EXISTS ims_applications_email_idx ON ims_applications (email);

CREATE TABLE IF NOT EXISTS ims_timetable (
  id          TEXT PRIMARY KEY,
  section_id  TEXT NOT NULL,
  day         INTEGER NOT NULL,
  starts      TEXT NOT NULL,
  ends        TEXT NOT NULL,
  subject_id  TEXT,
  teacher_id  TEXT,
  room        TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_timetable_section_idx ON ims_timetable (section_id, day);

CREATE TABLE IF NOT EXISTS ims_attendance (
  id          TEXT PRIMARY KEY,
  section_id  TEXT,
  student_id  TEXT NOT NULL,
  day         TEXT NOT NULL,
  status      TEXT NOT NULL DEFAULT 'present',
  note        TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL,
  UNIQUE (student_id, day)
);
CREATE INDEX IF NOT EXISTS ims_attendance_section_idx ON ims_attendance (section_id, day);

CREATE TABLE IF NOT EXISTS ims_exams (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  session_id  TEXT,
  program_id  TEXT,
  term        TEXT NOT NULL DEFAULT '',
  starts_on   TEXT NOT NULL DEFAULT '',
  ends_on     TEXT NOT NULL DEFAULT '',
  max_marks   INTEGER NOT NULL DEFAULT 100,
  weight      INTEGER NOT NULL DEFAULT 100,
  published   INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_marks (
  id          TEXT PRIMARY KEY,
  exam_id     TEXT NOT NULL,
  student_id  TEXT NOT NULL,
  subject_id  TEXT NOT NULL,
  score       REAL NOT NULL DEFAULT 0,
  absent      INTEGER NOT NULL DEFAULT 0,
  remark      TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL,
  UNIQUE (exam_id, student_id, subject_id)
);
CREATE INDEX IF NOT EXISTS ims_marks_student_idx ON ims_marks (student_id);

CREATE TABLE IF NOT EXISTS ims_grades (
  id          TEXT PRIMARY KEY,
  letter      TEXT NOT NULL,
  min_percent INTEGER NOT NULL DEFAULT 0,
  point       REAL NOT NULL DEFAULT 0,
  remark      TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_fee_plans (
  id           TEXT PRIMARY KEY,
  name         TEXT NOT NULL,
  program_id   TEXT,
  amount_cents INTEGER NOT NULL DEFAULT 0,
  frequency    TEXT NOT NULL DEFAULT 'term',
  product_id   TEXT,
  summary      TEXT NOT NULL DEFAULT '',
  active       INTEGER NOT NULL DEFAULT 1,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ims_invoices (
  id           TEXT PRIMARY KEY,
  number       TEXT NOT NULL UNIQUE,
  student_id   TEXT NOT NULL,
  plan_id      TEXT,
  title        TEXT NOT NULL,
  amount_cents INTEGER NOT NULL DEFAULT 0,
  paid_cents   INTEGER NOT NULL DEFAULT 0,
  issued_on    TEXT NOT NULL DEFAULT '',
  due_on       TEXT NOT NULL DEFAULT '',
  status       TEXT NOT NULL DEFAULT 'unpaid',
  note         TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_invoices_student_idx ON ims_invoices (student_id, status);
CREATE INDEX IF NOT EXISTS ims_invoices_status_idx ON ims_invoices (status, due_on);

CREATE TABLE IF NOT EXISTS ims_payments (
  id           TEXT PRIMARY KEY,
  invoice_id   TEXT NOT NULL,
  student_id   TEXT NOT NULL,
  amount_cents INTEGER NOT NULL DEFAULT 0,
  method       TEXT NOT NULL DEFAULT 'cash',
  reference    TEXT NOT NULL DEFAULT '',
  paid_on      TEXT NOT NULL DEFAULT '',
  order_id     TEXT,
  note         TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_payments_invoice_idx ON ims_payments (invoice_id);
CREATE INDEX IF NOT EXISTS ims_payments_paid_idx ON ims_payments (paid_on);

CREATE TABLE IF NOT EXISTS ims_notices (
  id           TEXT PRIMARY KEY,
  title        TEXT NOT NULL,
  slug         TEXT NOT NULL UNIQUE,
  category     TEXT NOT NULL DEFAULT 'general',
  summary      TEXT NOT NULL DEFAULT '',
  body         TEXT,
  audience     TEXT NOT NULL DEFAULT 'public',
  pinned       INTEGER NOT NULL DEFAULT 0,
  attachment   TEXT NOT NULL DEFAULT '',
  status       TEXT NOT NULL DEFAULT 'published',
  published_at TEXT,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_notices_published_idx ON ims_notices (status, published_at);

CREATE TABLE IF NOT EXISTS ims_calendar (
  id          TEXT PRIMARY KEY,
  title       TEXT NOT NULL,
  kind        TEXT NOT NULL DEFAULT 'event',
  starts_on   TEXT NOT NULL,
  ends_on     TEXT NOT NULL DEFAULT '',
  summary     TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ims_calendar_starts_idx ON ims_calendar (starts_on);

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'ims','ims_enabled','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_type','school','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_name','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_tagline','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_about','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_logo','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_cover','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_established','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_accreditation','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_address','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_phone','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_head_name','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_head_title','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_head_photo','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_head_message','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_base_path','institute','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_admissions','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_results','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_portal','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_show_staff','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_pass_percent','40','number',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_notify_email','','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'ims','ims_applicant_email','true','boolean',datetime('now'),datetime('now'));

-- legacy: 0074 polls 2870
-- ============================================================================
-- 0074_polls.sql — Tools → Polls
-- ============================================================================
--
-- polls        one row per poll. The question, answers and every setting
--              are one JSON document in `data`, read and made safe by
--              `vuuut_core::polls::{parse, normalise}`. `kind`, `starts_at`,
--              `ends_at` and `votes` are copies kept so the list can sort and
--              count without parsing JSON.
--                status   draft (shows nowhere) | active | closed (stopped by
--                         hand; shows what "after it ends" says)
--                starts_at / ends_at  UTC 'YYYY-MM-DD HH:MM:SS', '' = none
-- poll_votes   one row per ballot: who (a hash — of the member's id, or of
--              a random browser cookie — never the address or the cookie
--              itself), the network hash used for "one vote per network",
--              any written answer, and the page it came from.
-- poll_picks   one row per answer chosen on a ballot (a ranking keeps each
--              answer's position), so results are a GROUP BY.
--
-- Posts and pages keep only a placeholder naming the poll
-- (<div class="kg-card kg-poll-card" data-poll="…">).

CREATE TABLE IF NOT EXISTS polls (
  id            VARCHAR(24) PRIMARY KEY,
  name          VARCHAR(191) NOT NULL,
  slug          VARCHAR(80) NOT NULL UNIQUE,
  status        VARCHAR(16) NOT NULL DEFAULT 'draft',
  kind          VARCHAR(16) NOT NULL DEFAULT 'single',
  starts_at     VARCHAR(32) NOT NULL DEFAULT '',
  ends_at       VARCHAR(32) NOT NULL DEFAULT '',
  votes         INTEGER NOT NULL DEFAULT 0,
  last_vote_at  VARCHAR(32) NOT NULL DEFAULT '',
  data          TEXT NOT NULL,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS polls_updated ON polls(updated_at);

CREATE TABLE IF NOT EXISTS poll_votes (
  id          VARCHAR(24) PRIMARY KEY,
  poll_id     VARCHAR(24) NOT NULL,
  voter       VARCHAR(64) NOT NULL,
  member_id   VARCHAR(24) NOT NULL DEFAULT '',
  net         VARCHAR(64) NOT NULL DEFAULT '',
  answer      VARCHAR(2000) NOT NULL DEFAULT '',
  page        VARCHAR(191) NOT NULL DEFAULT '',
  created_at  VARCHAR(32) NOT NULL
);
CREATE INDEX IF NOT EXISTS poll_votes_voter ON poll_votes(poll_id, voter);
CREATE INDEX IF NOT EXISTS poll_votes_net ON poll_votes(poll_id, net);
CREATE INDEX IF NOT EXISTS poll_votes_time ON poll_votes(poll_id, created_at);

CREATE TABLE IF NOT EXISTS poll_picks (
  vote_id   VARCHAR(24) NOT NULL,
  poll_id   VARCHAR(24) NOT NULL,
  choice    VARCHAR(16) NOT NULL,
  position  INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS poll_picks_poll ON poll_picks(poll_id, choice);
CREATE INDEX IF NOT EXISTS poll_picks_vote ON poll_picks(vote_id);

-- legacy: 0075 ims_weekend 803
-- ============================================================================
-- 0075_ims_weekend.sql — Apps → Institute: the school week
-- ============================================================================
--
-- ims_weekend  the weekly days off, Monday = 1 … Sunday = 7, comma-separated
--              ("6,7" Saturday and Sunday; "5,6" Friday and Saturday; "none"
--              for a seven-day week). Read by `vuuut_core::ims::parse_weekend`;
--              the timetable, registers, portal and sample data follow it.
--              The default keeps the behaviour from before the setting.

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'ims','ims_weekend','6,7','string',datetime('now'),datetime('now'));

-- legacy: 0076 notices 4680
-- ============================================================================
-- 0076_notices.sql — Tools → Notice board
-- ============================================================================
--
-- A notice board for any site that publishes circulars: a school's notices,
-- a ministry's orders, an NGO's tenders. Separate from the Institute app's
-- own `ims_notices` (which serves its portal audiences).
--
-- notice_boards      a site can have several boards — Notices, Tenders,
--                    Recruitment — each at its own address (`path`, one to
--                    three segments: "notices", "tenders", "about/circulars")
--                    with its own introduction and settings. A hidden board
--                    shows nowhere.
-- notices            one row per notice, on one board.
--                      status       draft | published
--                      published_at UTC 'YYYY-MM-DD HH:MM:SS'; in the future =
--                                   scheduled (shown from then on)
--                      expires_on   'YYYY-MM-DD' or ''; after it the notice
--                                   moves to the archive
--                      priority     normal | important | urgent
--                      reference    the memo / circular number, free text
--                      issued_by    the office or person issuing it
--                      audience     who it is for, free text ("Parents")
-- notice_categories  a board's sections, with a tint.
-- notice_files       the downloads on a notice. The bytes are in
--                    content/files/ (the media library's file family); the
--                    row keeps the visitor-facing name, type, size and a
--                    download count. `family` (pdf, doc, sheet, slides,
--                    image, archive, text) is what the list filters on.
--
-- Counts are BIGINT on MySQL and added up in Rust, never with SUM().

CREATE TABLE IF NOT EXISTS notice_boards (
  id           VARCHAR(24) PRIMARY KEY,
  name         VARCHAR(120) NOT NULL,
  path         VARCHAR(80) NOT NULL UNIQUE,
  intro        VARCHAR(500) NOT NULL DEFAULT '',
  visible      INTEGER NOT NULL DEFAULT 1,
  archive      INTEGER NOT NULL DEFAULT 1,
  show_counts  INTEGER NOT NULL DEFAULT 0,
  per_page     INTEGER NOT NULL DEFAULT 20,
  new_days     INTEGER NOT NULL DEFAULT 7,
  sort_order   INTEGER NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS notice_categories (
  id           VARCHAR(24) PRIMARY KEY,
  board_id     VARCHAR(24) NOT NULL DEFAULT '',
  name         VARCHAR(120) NOT NULL,
  slug         VARCHAR(120) NOT NULL,
  description  VARCHAR(500) NOT NULL DEFAULT '',
  tint         VARCHAR(16) NOT NULL DEFAULT 'blue',
  sort_order   INTEGER NOT NULL DEFAULT 0,
  created_at   VARCHAR(32) NOT NULL,
  updated_at   VARCHAR(32) NOT NULL
);

CREATE INDEX IF NOT EXISTS notice_categories_board ON notice_categories(board_id, slug);

CREATE TABLE IF NOT EXISTS notices (
  id            VARCHAR(24) PRIMARY KEY,
  title         VARCHAR(191) NOT NULL,
  slug          VARCHAR(191) NOT NULL UNIQUE,
  board_id      VARCHAR(24) NOT NULL DEFAULT '',
  summary       VARCHAR(500) NOT NULL DEFAULT '',
  body          TEXT,
  category_id   VARCHAR(24) NOT NULL DEFAULT '',
  reference     VARCHAR(120) NOT NULL DEFAULT '',
  issued_by     VARCHAR(160) NOT NULL DEFAULT '',
  audience      VARCHAR(160) NOT NULL DEFAULT '',
  priority      VARCHAR(16) NOT NULL DEFAULT 'normal',
  pinned        INTEGER NOT NULL DEFAULT 0,
  status        VARCHAR(16) NOT NULL DEFAULT 'draft',
  published_at  VARCHAR(32) NOT NULL DEFAULT '',
  expires_on    VARCHAR(10) NOT NULL DEFAULT '',
  views         INTEGER NOT NULL DEFAULT 0,
  created_at    VARCHAR(32) NOT NULL,
  updated_at    VARCHAR(32) NOT NULL
);
CREATE INDEX IF NOT EXISTS notices_live ON notices(board_id, status, published_at);
CREATE INDEX IF NOT EXISTS notices_category ON notices(category_id);

CREATE TABLE IF NOT EXISTS notice_files (
  id          VARCHAR(24) PRIMARY KEY,
  notice_id   VARCHAR(24) NOT NULL,
  name        VARCHAR(191) NOT NULL,
  ext         VARCHAR(12) NOT NULL DEFAULT '',
  family      VARCHAR(16) NOT NULL DEFAULT 'file',
  size        INTEGER NOT NULL DEFAULT 0,
  path        VARCHAR(400) NOT NULL DEFAULT '',
  url         VARCHAR(500) NOT NULL,
  downloads   INTEGER NOT NULL DEFAULT 0,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  VARCHAR(32) NOT NULL
);
CREATE INDEX IF NOT EXISTS notice_files_notice ON notice_files(notice_id, sort_order);
CREATE INDEX IF NOT EXISTS notice_files_family ON notice_files(family);

-- legacy: 0077 notice_dates 971
-- ============================================================================
-- 0077_notice_dates.sql — Tools → Notice board: memo dates and deadlines
-- ============================================================================
--
-- notices.issued_on      'YYYY-MM-DD' or '': the date printed on the memo or
--                        gazette, which is often earlier than the day it was
--                        posted (`published_at`). Shown as "Dated".
-- notice_boards.deadline how the board words a notice's expiry date, from
--                        `vuuut_core::notices::DEADLINES`: valid ("Valid
--                        until" / "Expired"), last ("Last date" / "Closed")
--                        or closes ("Closes" / "Closed"). A Tenders or
--                        Recruitment board uses the last two.
ALTER TABLE notices ADD COLUMN issued_on TEXT NOT NULL DEFAULT '';
ALTER TABLE notice_boards ADD COLUMN deadline TEXT NOT NULL DEFAULT 'valid';

-- legacy: 0078 ims_notices_to_notice_board 5991
-- ============================================================================
-- 0078_ims_notices_to_notice_board.sql — the Institute app's notices move to
-- Tools → Notice board
-- ============================================================================
--
-- The Institute app (IMS) kept its own small notice board in `ims_notices`.
-- The Notice board tool now does that job for every kind of site, so IMS
-- notices are copied into it and `ims_notices` is dropped.
--
-- Where each notice goes, by its old audience:
--   public    the board at /notices/ (made, visible, if the site has none)
--   students  "Student notices" (/student-notices/), a hidden board: it shows
--             nowhere on the site, and the student portal lists it
--   staff     "Staff notices" (/staff-notices/), hidden
--
-- Each notice keeps its id, title, summary, text, pin, status and dates, and
-- its slug unless the Notice board already has that slug (then the slug
-- gets the first characters of the id). IMS categories become the board's
-- categories. An attachment link becomes the notice's one file. The old
-- addresses (/institute/notices/…) redirect to the new ones.
--
-- A board is only made when it has notices to receive.

UPDATE ims_notices SET audience = 'public' WHERE audience NOT IN ('students', 'staff');
UPDATE ims_notices SET category = 'general' WHERE category NOT IN ('general', 'admission', 'exam', 'academic', 'holiday', 'event');

CREATE TEMP TABLE ims_audience_board (audience TEXT, path TEXT, name TEXT, visible INTEGER, label TEXT, sort_order INTEGER);
INSERT INTO ims_audience_board VALUES
  ('public',   'notices',         'Notices',         1, '',                     0),
  ('students', 'student-notices', 'Student notices', 0, 'Students & guardians', 90),
  ('staff',    'staff-notices',   'Staff notices',   0, 'Staff',                91);

CREATE TEMP TABLE ims_category_map (category TEXT, name TEXT, slug TEXT, tint TEXT, sort_order INTEGER);
INSERT INTO ims_category_map VALUES
  ('general',   'General',         'general',       'slate',  0),
  ('admission', 'Admissions',      'admissions',    'blue',   1),
  ('exam',      'Exams & results', 'exams-results', 'purple', 2),
  ('academic',  'Academic',        'academic',      'teal',   3),
  ('holiday',   'Holidays',        'holidays',      'green',  4),
  ('event',     'Events',          'events',        'amber',  5);

-- the boards
INSERT INTO notice_boards (id, name, path, intro, visible, archive, show_counts, per_page, new_days, deadline, sort_order, created_at, updated_at)
SELECT lower(hex(randomblob(12))), a.name, a.path, '', a.visible, 1, 0, 20, 7, 'valid', a.sort_order,
       strftime('%Y-%m-%d %H:%M:%S', 'now'), strftime('%Y-%m-%d %H:%M:%S', 'now')
FROM ims_audience_board a
WHERE EXISTS (SELECT 1 FROM ims_notices n WHERE n.audience = a.audience)
  AND NOT EXISTS (SELECT 1 FROM notice_boards b WHERE b.path = a.path);

-- the categories each board needs
INSERT INTO notice_categories (id, board_id, name, slug, description, tint, sort_order, created_at, updated_at)
SELECT lower(hex(randomblob(12))), b.id, m.name, m.slug, '', m.tint, m.sort_order,
       strftime('%Y-%m-%d %H:%M:%S', 'now'), strftime('%Y-%m-%d %H:%M:%S', 'now')
FROM (SELECT DISTINCT audience, category FROM ims_notices) u
JOIN ims_audience_board a ON a.audience = u.audience
JOIN notice_boards b ON b.path = a.path
JOIN ims_category_map m ON m.category = u.category
WHERE NOT EXISTS (SELECT 1 FROM notice_categories c WHERE c.board_id = b.id AND c.slug = m.slug);

-- the notices
INSERT INTO notices (id, title, slug, board_id, summary, body, category_id, reference, issued_by, audience, priority, pinned, status, published_at, expires_on, views, created_at, updated_at)
SELECT n.id, n.title,
       CASE WHEN EXISTS (SELECT 1 FROM notices x WHERE x.slug = n.slug) THEN n.slug || '-' || substr(n.id, 1, 6) ELSE n.slug END,
       b.id, n.summary, n.body, COALESCE(c.id, ''), '', '', a.label, 'normal', n.pinned, n.status,
       COALESCE(n.published_at, ''), '', 0, n.created_at, n.updated_at
FROM ims_notices n
JOIN ims_audience_board a ON a.audience = n.audience
JOIN notice_boards b ON b.path = a.path
JOIN ims_category_map m ON m.category = n.category
LEFT JOIN notice_categories c ON c.board_id = b.id AND c.slug = m.slug
WHERE NOT EXISTS (SELECT 1 FROM notices y WHERE y.id = n.id);

-- an attachment link becomes the notice's file, its type read from the address
INSERT INTO notice_files (id, notice_id, name, ext, family, size, path, url, downloads, sort_order, created_at)
SELECT lower(hex(randomblob(12))), n.id, 'Attachment',
       CASE WHEN n.u LIKE '%.pdf' THEN 'pdf' WHEN n.u LIKE '%.docx' THEN 'docx' WHEN n.u LIKE '%.doc' THEN 'doc'
            WHEN n.u LIKE '%.xlsx' THEN 'xlsx' WHEN n.u LIKE '%.xls' THEN 'xls' WHEN n.u LIKE '%.csv' THEN 'csv'
            WHEN n.u LIKE '%.pptx' THEN 'pptx' WHEN n.u LIKE '%.ppt' THEN 'ppt'
            WHEN n.u LIKE '%.jpg' THEN 'jpg' WHEN n.u LIKE '%.jpeg' THEN 'jpeg' WHEN n.u LIKE '%.png' THEN 'png'
            WHEN n.u LIKE '%.zip' THEN 'zip' WHEN n.u LIKE '%.txt' THEN 'txt' ELSE '' END,
       CASE WHEN n.u LIKE '%.pdf' THEN 'pdf' WHEN n.u LIKE '%.doc' OR n.u LIKE '%.docx' THEN 'doc'
            WHEN n.u LIKE '%.xls' OR n.u LIKE '%.xlsx' OR n.u LIKE '%.csv' THEN 'sheet'
            WHEN n.u LIKE '%.ppt' OR n.u LIKE '%.pptx' THEN 'slides'
            WHEN n.u LIKE '%.jpg' OR n.u LIKE '%.jpeg' OR n.u LIKE '%.png' THEN 'image'
            WHEN n.u LIKE '%.zip' THEN 'archive' WHEN n.u LIKE '%.txt' THEN 'text' ELSE 'file' END,
       0, '', n.attachment, 0, 0, n.created_at
FROM (SELECT id, attachment, created_at, lower(attachment) AS u FROM ims_notices WHERE attachment <> '') n
WHERE EXISTS (SELECT 1 FROM notices x WHERE x.id = n.id)
  AND NOT EXISTS (SELECT 1 FROM notice_files y WHERE y.notice_id = n.id);

DROP TABLE ims_audience_board;
DROP TABLE ims_category_map;
DROP INDEX IF EXISTS ims_notices_published_idx;
DROP TABLE ims_notices;

-- legacy: 0079 reviews_calendars_maps 12067
-- ============================================================================
-- 0079_reviews_calendars_maps.sql — Tools → Reviews, Calendars and Maps
-- ============================================================================
--
-- Several apps kept their own reviews, calendar and maps: LMS course reviews,
-- podcast listener reviews, portfolio testimonials, the Institute's academic
-- calendar, and a map embed of their own in Directory, Properties and Events.
-- Three tools now do those jobs for every kind of site, and the apps use them.
--
-- reviews            one row per review or testimonial, about one subject:
--                      subject     site | course | show | project | product |
--                                  listing | property | service | event
--                                  (site = the business as a whole)
--                      subject_id  the course, show, project… id; '' for site
--                      member_id   set when a signed-in member wrote it
--                      rating      1–5, or 0 for a quote without stars
--                      source      where it was written: site, google,
--                                  facebook, trustpilot, yelp, apple,
--                                  spotify, email, social, direct, other
--                      status      pending | published | hidden | spam
--                      reply       the owner's public answer, plain text
--                      ip_hash     a salted hash, to limit one visitor's
--                                  reviews; never the address itself
-- calendars          a calendar shown on the site (Academic calendar,
--                    Opening hours & holidays…).
--                      default_view  month | list | agenda
--                      week_start    0 Sunday, 1 Monday
--                      events        1 = also shows the Events app's sessions
--                      app           '' or the app that reads it ('ims' is
--                                    the Institute's academic calendar)
-- calendar_entries   a dated entry on one calendar. Dates are 'YYYY-MM-DD',
--                    times 'HH:MM' in the site's zone ('' = all day).
--                      recur        none | weekly | monthly | yearly
--                      recur_until  'YYYY-MM-DD' or '' (no end)
-- maps               a map shown on the site.
--                      style        '' (the site's default) | streets |
--                                   light | dark | voyager | satellite
--                      zoom         0 = fit every place
--                      source       places (its own) | listings | properties
--                                   | venues — the last three read the apps
--                      source_filter  a category / type / city slug, or ''
-- map_places         a pin on a map: decimal degrees as text.
--
-- And `event_venues` gains latitude/longitude so a venue can be drawn.
--
-- What moves, and where:
--   lms_reviews             → reviews (subject course; author from members)
--   podcast_reviews         → reviews (subject show)
--   portfolio_testimonials  → reviews (subject project when it names one,
--                             else site; the quote is the body)
--   ims_calendar            → "Academic calendar" (app ims), made only when
--                             there is something to move
--   lms_reviews / lms_moderate_reviews settings → reviews_courses /
--                             reviews_moderate
-- Each row keeps its id and dates. The old tables are dropped.

CREATE TABLE IF NOT EXISTS reviews (
  id          TEXT PRIMARY KEY,
  subject     TEXT NOT NULL DEFAULT 'site',
  subject_id  TEXT NOT NULL DEFAULT '',
  member_id   TEXT NOT NULL DEFAULT '',
  author      TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  role        TEXT NOT NULL DEFAULT '',
  company     TEXT NOT NULL DEFAULT '',
  photo       TEXT NOT NULL DEFAULT '',
  rating      INTEGER NOT NULL DEFAULT 5,
  title       TEXT NOT NULL DEFAULT '',
  body        TEXT NOT NULL DEFAULT '',
  source      TEXT NOT NULL DEFAULT 'site',
  status      TEXT NOT NULL DEFAULT 'published',
  featured    INTEGER NOT NULL DEFAULT 0,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  reply       TEXT NOT NULL DEFAULT '',
  replied_at  TEXT NOT NULL DEFAULT '',
  ip_hash     TEXT NOT NULL DEFAULT '',
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS reviews_subject_idx ON reviews (subject, subject_id, status);
CREATE INDEX IF NOT EXISTS reviews_status_idx ON reviews (status, created_at);

CREATE TABLE IF NOT EXISTS calendars (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  slug          TEXT NOT NULL UNIQUE,
  description   TEXT NOT NULL DEFAULT '',
  tint          TEXT NOT NULL DEFAULT 'blue',
  public        INTEGER NOT NULL DEFAULT 1,
  default_view  TEXT NOT NULL DEFAULT 'month',
  week_start    INTEGER NOT NULL DEFAULT 1,
  events        INTEGER NOT NULL DEFAULT 0,
  app           TEXT NOT NULL DEFAULT '',
  sort_order    INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS calendar_entries (
  id           TEXT PRIMARY KEY,
  calendar_id  TEXT NOT NULL,
  title        TEXT NOT NULL,
  kind         TEXT NOT NULL DEFAULT 'event',
  starts_on    TEXT NOT NULL,
  ends_on      TEXT NOT NULL DEFAULT '',
  start_time   TEXT NOT NULL DEFAULT '',
  end_time     TEXT NOT NULL DEFAULT '',
  location     TEXT NOT NULL DEFAULT '',
  url          TEXT NOT NULL DEFAULT '',
  summary      TEXT NOT NULL DEFAULT '',
  recur        TEXT NOT NULL DEFAULT 'none',
  recur_until  TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS calendar_entries_cal_idx ON calendar_entries (calendar_id, starts_on);

CREATE TABLE IF NOT EXISTS maps (
  id             TEXT PRIMARY KEY,
  name           TEXT NOT NULL,
  slug           TEXT NOT NULL UNIQUE,
  status         TEXT NOT NULL DEFAULT 'active',
  style          TEXT NOT NULL DEFAULT '',
  height         INTEGER NOT NULL DEFAULT 420,
  zoom           INTEGER NOT NULL DEFAULT 0,
  center_lat     TEXT NOT NULL DEFAULT '',
  center_lng     TEXT NOT NULL DEFAULT '',
  source         TEXT NOT NULL DEFAULT 'places',
  source_filter  TEXT NOT NULL DEFAULT '',
  show_list      INTEGER NOT NULL DEFAULT 1,
  search         INTEGER NOT NULL DEFAULT 0,
  scroll_zoom    INTEGER NOT NULL DEFAULT 0,
  pin_tint       TEXT NOT NULL DEFAULT '',
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS map_places (
  id           TEXT PRIMARY KEY,
  map_id       TEXT NOT NULL,
  title        TEXT NOT NULL,
  latitude     TEXT NOT NULL DEFAULT '',
  longitude    TEXT NOT NULL DEFAULT '',
  address      TEXT NOT NULL DEFAULT '',
  description  TEXT NOT NULL DEFAULT '',
  url          TEXT NOT NULL DEFAULT '',
  phone        TEXT NOT NULL DEFAULT '',
  image        TEXT NOT NULL DEFAULT '',
  tint         TEXT NOT NULL DEFAULT '',
  category     TEXT NOT NULL DEFAULT '',
  sort_order   INTEGER NOT NULL DEFAULT 0,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS map_places_map_idx ON map_places (map_id, sort_order);

ALTER TABLE event_venues ADD COLUMN latitude TEXT NOT NULL DEFAULT '';
ALTER TABLE event_venues ADD COLUMN longitude TEXT NOT NULL DEFAULT '';

-- ---------------------------------------------------------------------------
-- reviews from the apps
-- ---------------------------------------------------------------------------

INSERT INTO reviews (id, subject, subject_id, member_id, author, email, rating, title, body, source, status, created_at, updated_at)
SELECT r.id, 'course', r.course_id, r.member_id, COALESCE(NULLIF(m.name, ''), 'A student'), COALESCE(m.email, ''),
       r.rating, r.title, COALESCE(r.body, ''), 'site',
       CASE WHEN r.status IN ('pending', 'published', 'hidden') THEN r.status ELSE 'hidden' END,
       r.created_at, r.updated_at
FROM lms_reviews r
LEFT JOIN members m ON m.id = r.member_id
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = r.id);

INSERT INTO reviews (id, subject, subject_id, author, rating, title, body, source, status, featured, created_at, updated_at)
SELECT p.id, 'show', p.show_id, p.author, p.rating, p.title, COALESCE(p.body, ''),
       CASE WHEN p.source IN ('apple', 'spotify', 'email', 'social') THEN p.source ELSE 'other' END,
       'published', p.featured, p.created_at, p.created_at
FROM podcast_reviews p
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = p.id);

INSERT INTO reviews (id, subject, subject_id, author, role, company, photo, rating, body, source, status, featured, sort_order, created_at, updated_at)
SELECT t.id,
       CASE WHEN COALESCE(t.project_id, '') <> '' THEN 'project' ELSE 'site' END,
       COALESCE(t.project_id, ''), t.author, t.role, t.company, t.photo, t.rating, COALESCE(t.quote, ''),
       'direct', 'published', t.featured, t.sort_order, t.created_at, t.updated_at
FROM portfolio_testimonials t
WHERE NOT EXISTS (SELECT 1 FROM reviews x WHERE x.id = t.id);

-- ---------------------------------------------------------------------------
-- the Institute's academic calendar
-- ---------------------------------------------------------------------------

INSERT INTO calendars (id, name, slug, description, tint, public, default_view, week_start, events, app, sort_order, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'Academic calendar',
       CASE WHEN EXISTS (SELECT 1 FROM calendars c WHERE c.slug = 'academic-calendar') THEN 'academic-calendar-' || lower(hex(randomblob(2))) ELSE 'academic-calendar' END,
       'Term dates, exams, holidays and admissions.', 'purple', 1, 'list', 1, 0, 'ims', 0,
       strftime('%Y-%m-%d %H:%M:%S', 'now'), strftime('%Y-%m-%d %H:%M:%S', 'now')
WHERE EXISTS (SELECT 1 FROM ims_calendar)
  AND NOT EXISTS (SELECT 1 FROM calendars c WHERE c.app = 'ims');

INSERT INTO calendar_entries (id, calendar_id, title, kind, starts_on, ends_on, summary, created_at, updated_at)
SELECT e.id, c.id, e.title,
       CASE WHEN e.kind IN ('term', 'exam', 'holiday', 'event', 'admission') THEN e.kind ELSE 'event' END,
       e.starts_on, CASE WHEN e.ends_on = e.starts_on THEN '' ELSE e.ends_on END, e.summary, e.created_at, e.updated_at
FROM ims_calendar e
JOIN calendars c ON c.app = 'ims'
WHERE NOT EXISTS (SELECT 1 FROM calendar_entries x WHERE x.id = e.id);

-- ---------------------------------------------------------------------------
-- settings
-- ---------------------------------------------------------------------------

INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'reviews','reviews_collect','anyone','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'reviews','reviews_moderate','visitors','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'reviews','reviews_courses','true','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maps','maps_style','voyager','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maps','maps_pin','red','string',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'maps','maps_scroll_zoom','false','boolean',datetime('now'),datetime('now'));

UPDATE settings SET value = COALESCE((SELECT s.value FROM settings s WHERE s.`key` = 'lms_reviews'), 'true') WHERE `key` = 'reviews_courses';
UPDATE settings SET value = 'all' WHERE `key` = 'reviews_moderate'
  AND EXISTS (SELECT 1 FROM settings s WHERE s.`key` = 'lms_moderate_reviews' AND s.value = 'true');
DELETE FROM settings WHERE `key` IN ('lms_reviews', 'lms_moderate_reviews');

DROP INDEX IF EXISTS lms_reviews_course_idx;
DROP TABLE IF EXISTS lms_reviews;
DROP TABLE IF EXISTS podcast_reviews;
DROP TABLE IF EXISTS portfolio_testimonials;
DROP INDEX IF EXISTS ims_calendar_starts_idx;
DROP TABLE IF EXISTS ims_calendar;

-- legacy: 0080 people 5189
-- ============================================================================
-- 0080_people.sql — Tools → Team & People
-- ============================================================================
--
-- Five apps each kept their own list of people: Booking's staff, Real
-- Estate's agents, the podcast's hosts and guests, the portfolio's team and
-- the Institute's staff. One person — the dentist who also writes for the
-- blog, the agent who hosts the podcast — had to be typed in up to five
-- times. Team & People now holds the profile once, and each app keeps only
-- what is its own (Booking's hours, an agent's licence, a teacher's
-- department).
--
-- people             the profile, the one place it is edited.
--                      title   the job title shown with the name
--                      links   one https:// address per line
--                      status  active | hidden (hidden: kept, not shown)
--
-- booking_staff, property_agents, podcast_people, portfolio_team, ims_staff
--   gain person_id. Their name, slug, title, bio, photo, email, phone,
--   website and links columns stay, as a copy the person's every save
--   refreshes, so every page and theme that reads them keeps working.
--
-- Each existing row becomes a person with the same id. Two rows with the
-- same slug in different apps (the same name) become one person: the first
-- copied wins, in the order Institute, Booking, Real Estate, Portfolio,
-- Podcast.

CREATE TABLE IF NOT EXISTS people (
  id          TEXT PRIMARY KEY,
  slug        TEXT NOT NULL UNIQUE,
  name        TEXT NOT NULL,
  title       TEXT NOT NULL DEFAULT '',
  bio         TEXT NOT NULL DEFAULT '',
  photo       TEXT NOT NULL DEFAULT '',
  email       TEXT NOT NULL DEFAULT '',
  phone       TEXT NOT NULL DEFAULT '',
  website     TEXT NOT NULL DEFAULT '',
  links       TEXT NOT NULL DEFAULT '',
  status      TEXT NOT NULL DEFAULT 'active',
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS people_status_idx ON people(status, sort_order);

ALTER TABLE booking_staff ADD COLUMN person_id TEXT NOT NULL DEFAULT '';
ALTER TABLE property_agents ADD COLUMN person_id TEXT NOT NULL DEFAULT '';
ALTER TABLE podcast_people ADD COLUMN person_id TEXT NOT NULL DEFAULT '';
ALTER TABLE portfolio_team ADD COLUMN person_id TEXT NOT NULL DEFAULT '';
ALTER TABLE ims_staff ADD COLUMN person_id TEXT NOT NULL DEFAULT '';

INSERT OR IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, designation, COALESCE(bio, ''), photo, email, phone, '', '', 'active', sort_order, created_at, updated_at FROM ims_staff;
INSERT OR IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, title, COALESCE(bio, ''), photo, email, phone, '', '', 'active', sort_order, created_at, updated_at FROM booking_staff;
INSERT OR IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, title, COALESCE(bio, ''), photo, email, phone, website, '', 'active', sort_order, created_at, updated_at FROM property_agents;
INSERT OR IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, role, COALESCE(bio, ''), photo, email, '', '', COALESCE(links, ''), 'active', sort_order, created_at, updated_at FROM portfolio_team;
INSERT OR IGNORE INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
SELECT id, slug, name, title, COALESCE(bio, ''), photo, '', '', website, COALESCE(links, ''), 'active', 0, created_at, updated_at FROM podcast_people;

UPDATE ims_staff SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = ims_staff.id), (SELECT p.id FROM people p WHERE p.slug = ims_staff.slug), '');
UPDATE booking_staff SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = booking_staff.id), (SELECT p.id FROM people p WHERE p.slug = booking_staff.slug), '');
UPDATE property_agents SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = property_agents.id), (SELECT p.id FROM people p WHERE p.slug = property_agents.slug), '');
UPDATE portfolio_team SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = portfolio_team.id), (SELECT p.id FROM people p WHERE p.slug = portfolio_team.slug), '');
UPDATE podcast_people SET person_id = COALESCE((SELECT p.id FROM people p WHERE p.id = podcast_people.id), (SELECT p.id FROM people p WHERE p.slug = podcast_people.slug), '');

CREATE INDEX IF NOT EXISTS booking_staff_person_idx ON booking_staff(person_id);
CREATE INDEX IF NOT EXISTS property_agents_person_idx ON property_agents(person_id);
CREATE INDEX IF NOT EXISTS podcast_people_person_idx ON podcast_people(person_id);
CREATE INDEX IF NOT EXISTS portfolio_team_person_idx ON portfolio_team(person_id);
CREATE INDEX IF NOT EXISTS ims_staff_person_idx ON ims_staff(person_id);

-- legacy: 0081 moderation 859
-- Tools → Moderation & Reports: one queue for what readers report in the
-- Forums, Social Networking and the comments.
--
-- Forum and network reports keep their own rows and statuses
-- (forum_reports, community_reports). Ghost's comment_reports is only "who
-- reported which comment", with no status, and stays exactly as Ghost has
-- it (it is exported and imported as Ghost data). What staff decided about
-- a reported comment lives here instead: a report newer than the mark
-- opens it again.
CREATE TABLE IF NOT EXISTS moderation_marks (
  id          TEXT PRIMARY KEY,
  source      TEXT NOT NULL,
  target_id   TEXT NOT NULL,
  status      TEXT NOT NULL DEFAULT 'resolved',
  note        TEXT NOT NULL DEFAULT '',
  updated_at  TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS moderation_marks_target ON moderation_marks (source, target_id);

-- legacy: 0082 members_in_sidebar 407
-- Settings → Membership → "Show Members in the sidebar". Off by default: the
-- members list is reached from Membership settings and Team & People; the
-- Owner can also put it in the admin's sidebar.
INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'members','members_in_sidebar','false','boolean',datetime('now'),datetime('now'));

-- legacy: 0083 apps_in_sidebar 1512
-- Each App's "Show in sidebar" switch, on its settings page (`crate::tools::APP_PINS`).
-- Off by default, like Members (0082).
INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'apps','booking_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','directories_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','ecom_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','events_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','forums_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','ims_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','jobs_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','lms_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','podcast_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','portfolio_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','properties_in_sidebar','false','boolean',datetime('now'),datetime('now')),
(lower(hex(randomblob(12))),'apps','communities_in_sidebar','false','boolean',datetime('now'),datetime('now'));

-- legacy: 0084 calendars_everywhere 1640
-- ============================================================================
-- 0084_calendars_everywhere.sql — Tools → Calendars & Schedules for every app
-- ============================================================================
--
-- Like tags: a calendar is made in the tool or from an app's editor, and an
-- app's entry is filed in one. What is filed in a calendar shows on it.
--
-- * The Events app kept calendars of its own (`event_calendars`) to file
--   events in. They move into `calendars`, keeping their ids, so
--   `events.calendar_id` still points at them. A slug the tool already uses
--   gets `-events` added. The old table is dropped.
-- * A booking is filed in a calendar (`booking_bookings.calendar_id`, '' =
--   none), and a service names the calendar its bookings go in by default
--   (`booking_services.calendar_id`). Only the service and the time show on
--   a calendar, never the customer.
INSERT INTO calendars (id, name, slug, description, tint, public, sort_order, created_at, updated_at)
SELECT e.id, e.name,
       CASE WHEN EXISTS (SELECT 1 FROM calendars c WHERE c.slug = e.slug) THEN e.slug || '-events' ELSE e.slug END,
       e.description, e.tint, e.public, e.sort_order, e.created_at, e.updated_at
FROM event_calendars e
WHERE NOT EXISTS (SELECT 1 FROM calendars c WHERE c.id = e.id);

DROP TABLE IF EXISTS event_calendars;

ALTER TABLE booking_bookings ADD COLUMN calendar_id TEXT NOT NULL DEFAULT '';
ALTER TABLE booking_services ADD COLUMN calendar_id TEXT NOT NULL DEFAULT '';
CREATE INDEX IF NOT EXISTS booking_bookings_calendar_idx ON booking_bookings (calendar_id, starts_at);

-- legacy: 0085 maps_in_apps 1059
-- ============================================================================
-- 0085_maps_in_apps.sql — Tools → Maps for every app's located things
-- ============================================================================
--
-- Like tags: a directory listing, a property or an event venue is put on a
-- map from its editor — one that exists, or a new one named there. It is a
-- place on that map that points at the app's row instead of holding its own
-- position:
--   app      '' (a place of the map's own) | listings | properties | venues
--   item_id  the listing / property / venue id
-- Its pin is read from the app when the map is drawn, so it moves with the
-- listing and leaves the map while the listing is unpublished, has no
-- position, or (a property) hides its address. `title` keeps the name for the
-- admin's list.
ALTER TABLE map_places ADD COLUMN app TEXT NOT NULL DEFAULT '';
ALTER TABLE map_places ADD COLUMN item_id TEXT NOT NULL DEFAULT '';
CREATE INDEX IF NOT EXISTS map_places_item_idx ON map_places (app, item_id);

-- legacy: 0086 calendar_dates_repeat_like_events 610
-- 0086_calendar_dates_repeat_like_events.sql — a calendar's own dates get
-- the same "When" as an event: the full repeat rule (every N days / weeks on
-- chosen weekdays / months / years, until a day or N times), days to skip,
-- and a time zone. `recur` / `recur_until` stay, written alongside, so an
-- older reader still understands the plain cases; the rule is the authority.
ALTER TABLE calendar_entries ADD COLUMN recurrence TEXT NOT NULL DEFAULT '';
ALTER TABLE calendar_entries ADD COLUMN exdates TEXT NOT NULL DEFAULT '';
ALTER TABLE calendar_entries ADD COLUMN timezone TEXT NOT NULL DEFAULT '';

-- legacy: 0087 maps_from_the_apps 446
-- 0087_maps_from_the_apps.sql — Maps & Places makes one map for each app
-- with located things (directory listings, properties, event venues) the
-- first time it is opened. This remembers which it has made, so a map
-- someone deletes is not made again.
INSERT OR IGNORE INTO settings (id,`group`,`key`,value,type,created_at,updated_at) VALUES
(lower(hex(randomblob(12))),'maps','maps_app_maps','','string',datetime('now'),datetime('now'));

-- legacy: 0088 demo_settings 375
-- 0088_demo_settings.sql — demo content records the settings it changes
-- (a mega menu put in place of the main menu, extra menus, theme settings,
-- the directory switched on…) so removing the demo puts them back. The
-- value before and after doesn't fit the 191-character fingerprint, so it
-- goes in its own column.
ALTER TABLE dummy_items ADD COLUMN detail TEXT;

-- legacy: 0089 site_settings 6882
-- ============================================================================
-- 0089_site_settings.sql — table consolidation, phase 1a
-- ============================================================================
--
-- `settings` keeps exactly the 129 keys Ghost 6.73 defines
-- (default-settings.json). Every key vuuut added moves, row for row with its
-- id, to `site_settings`, which has the same columns. Code routes by key
-- through `vuuut_db::settings_store`; readers see both tables as one.
--
-- From here on a migration that adds a vuuut setting inserts it into
-- `site_settings`, not `settings`.
--
-- See docs/table-consolidation.md.

CREATE TABLE IF NOT EXISTS site_settings (
    id TEXT PRIMARY KEY NOT NULL,
    `group` TEXT(50) NOT NULL DEFAULT 'core',
    `key` TEXT(50) NOT NULL UNIQUE,
    value TEXT,
    type TEXT(50) NOT NULL DEFAULT 'string',
    flags TEXT(50),
    created_at TEXT NOT NULL,
    updated_at TEXT
);

INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT id, `group`, `key`, value, type, flags, created_at, updated_at FROM settings
WHERE `key` NOT IN (
  'accent_color', 'active_theme', 'admin_session_secret', 'announcement_background', 'announcement_content', 'announcement_visibility',
  'blocked_email_domains', 'bluesky', 'body_font', 'codeinjection_foot', 'codeinjection_head', 'comments_enabled',
  'cover_image', 'db_hash', 'default_content_visibility', 'default_content_visibility_tiers', 'description', 'donations_currency',
  'donations_suggested_amount', 'editor_default_email_recipients', 'editor_default_email_recipients_filter', 'email_track_clicks', 'email_track_opens', 'email_verification_required',
  'explore_ping', 'explore_ping_growth', 'facebook', 'firstpromoter', 'firstpromoter_id', 'ghost_next_private_key',
  'ghost_previous_public_key', 'ghost_private_key', 'ghost_public_key', 'heading_font', 'icon', 'indexnow_api_key',
  'instagram', 'is_private', 'labs', 'last_mentions_report_email_timestamp', 'linkedin', 'llms_enabled',
  'locale', 'logo', 'machine_payments_amount', 'machine_payments_currency', 'machine_payments_deposit_address', 'machine_payments_enabled',
  'machine_payments_secret', 'machine_payments_stripe_profile_id', 'mailgun_api_key', 'mailgun_base_url', 'mailgun_domain', 'mastodon',
  'members_email_auth_secret', 'members_monthly_price_id', 'members_next_private_key', 'members_otc_secret', 'members_previous_public_key', 'members_private_key',
  'members_public_key', 'members_signup_access', 'members_stripe_webhook_id', 'members_stripe_webhook_secret', 'members_support_address', 'members_track_sources',
  'members_yearly_price_id', 'meta_description', 'meta_title', 'navigation', 'next_update_check', 'notifications',
  'og_description', 'og_image', 'og_title', 'outbound_link_tagging', 'password', 'pintura',
  'pintura_css_url', 'pintura_js_url', 'portal_account_gift_promotion', 'portal_button', 'portal_button_icon', 'portal_button_signup_text',
  'portal_button_style', 'portal_default_plan', 'portal_name', 'portal_plans', 'portal_products', 'portal_signup_checkbox_required',
  'portal_signup_gift_promotion', 'portal_signup_terms_html', 'public_hash', 'recommendations_enabled', 'require_email_mfa', 'secondary_navigation',
  'shared_views', 'site_uuid', 'slack_url', 'slack_username', 'social_web', 'stripe_billing_portal_configuration_id',
  'stripe_connect_account_id', 'stripe_connect_display_name', 'stripe_connect_livemode', 'stripe_connect_publishable_key', 'stripe_connect_secret_key', 'stripe_plans',
  'stripe_publishable_key', 'stripe_secret_key', 'theme_session_secret', 'threads', 'tiktok', 'timezone',
  'title', 'transistor', 'transistor_portal_button_text', 'transistor_portal_description', 'transistor_portal_enabled', 'transistor_portal_heading',
  'transistor_portal_url_template', 'twitter', 'twitter_description', 'twitter_image', 'twitter_title', 'unsplash',
  'version_notifications', 'web_analytics', 'youtube'
);

DELETE FROM settings WHERE `key` NOT IN (
  'accent_color', 'active_theme', 'admin_session_secret', 'announcement_background', 'announcement_content', 'announcement_visibility',
  'blocked_email_domains', 'bluesky', 'body_font', 'codeinjection_foot', 'codeinjection_head', 'comments_enabled',
  'cover_image', 'db_hash', 'default_content_visibility', 'default_content_visibility_tiers', 'description', 'donations_currency',
  'donations_suggested_amount', 'editor_default_email_recipients', 'editor_default_email_recipients_filter', 'email_track_clicks', 'email_track_opens', 'email_verification_required',
  'explore_ping', 'explore_ping_growth', 'facebook', 'firstpromoter', 'firstpromoter_id', 'ghost_next_private_key',
  'ghost_previous_public_key', 'ghost_private_key', 'ghost_public_key', 'heading_font', 'icon', 'indexnow_api_key',
  'instagram', 'is_private', 'labs', 'last_mentions_report_email_timestamp', 'linkedin', 'llms_enabled',
  'locale', 'logo', 'machine_payments_amount', 'machine_payments_currency', 'machine_payments_deposit_address', 'machine_payments_enabled',
  'machine_payments_secret', 'machine_payments_stripe_profile_id', 'mailgun_api_key', 'mailgun_base_url', 'mailgun_domain', 'mastodon',
  'members_email_auth_secret', 'members_monthly_price_id', 'members_next_private_key', 'members_otc_secret', 'members_previous_public_key', 'members_private_key',
  'members_public_key', 'members_signup_access', 'members_stripe_webhook_id', 'members_stripe_webhook_secret', 'members_support_address', 'members_track_sources',
  'members_yearly_price_id', 'meta_description', 'meta_title', 'navigation', 'next_update_check', 'notifications',
  'og_description', 'og_image', 'og_title', 'outbound_link_tagging', 'password', 'pintura',
  'pintura_css_url', 'pintura_js_url', 'portal_account_gift_promotion', 'portal_button', 'portal_button_icon', 'portal_button_signup_text',
  'portal_button_style', 'portal_default_plan', 'portal_name', 'portal_plans', 'portal_products', 'portal_signup_checkbox_required',
  'portal_signup_gift_promotion', 'portal_signup_terms_html', 'public_hash', 'recommendations_enabled', 'require_email_mfa', 'secondary_navigation',
  'shared_views', 'site_uuid', 'slack_url', 'slack_username', 'social_web', 'stripe_billing_portal_configuration_id',
  'stripe_connect_account_id', 'stripe_connect_display_name', 'stripe_connect_livemode', 'stripe_connect_publishable_key', 'stripe_connect_secret_key', 'stripe_plans',
  'stripe_publishable_key', 'stripe_secret_key', 'theme_session_secret', 'threads', 'tiktok', 'timezone',
  'title', 'transistor', 'transistor_portal_button_text', 'transistor_portal_description', 'transistor_portal_enabled', 'transistor_portal_heading',
  'transistor_portal_url_template', 'twitter', 'twitter_description', 'twitter_image', 'twitter_title', 'unsplash',
  'version_notifications', 'web_analytics', 'youtube'
);

-- legacy: 0090 config_tables_to_settings 4698
-- ============================================================================
-- 0090_config_tables_to_settings.sql — table consolidation, phase 1b
-- ============================================================================
--
-- Five one-row config tables become rows of `site_settings`. Their
-- secrets are flagged SECRET, which keeps them out of the settings cache,
-- the Admin API's settings list and themes; each tool's repo reads them by
-- key through `vuuut_db::settings_store`. `click_connection` stays: its
-- triggers on core tables depend on its row lock.
--
-- See docs/table-consolidation.md.

-- Forms
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'forms', 'forms_notify_enabled', CASE WHEN notify_enabled <> 0 THEN 'true' ELSE 'false' END, 'boolean', NULL, datetime('now'), datetime('now') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'forms', 'forms_notify_emails', COALESCE(notify_emails, ''), 'string', NULL, datetime('now'), datetime('now') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'forms', 'forms_store_ip', CASE WHEN store_ip <> 0 THEN 'true' ELSE 'false' END, 'boolean', NULL, datetime('now'), datetime('now') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'forms', 'forms_retention_days', CAST(retention_days AS TEXT), 'number', NULL, datetime('now'), datetime('now') FROM forms_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'forms', 'forms_signing_secret', secret, 'string', 'SECRET', datetime('now'), datetime('now') FROM forms_config WHERE id = 1 AND secret <> '';

-- CRM: the pipeline and scoring table, one JSON document
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'crm', 'crm_config', data, 'object', NULL, datetime('now'), datetime('now') FROM crm_config WHERE id = 1 AND data IS NOT NULL AND data <> '';

-- Podcast: private-feed signing secret and listener-hash salt
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'podcast', 'podcast_feed_secret', secret, 'string', 'SECRET', datetime('now'), datetime('now') FROM podcast_config WHERE id = 1;
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'podcast', 'podcast_listener_salt', salt, 'string', 'SECRET', datetime('now'), datetime('now') FROM podcast_config WHERE id = 1;

-- Portfolio: the secret that signs unlock cookies
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'portfolio', 'portfolio_unlock_secret', secret, 'string', 'SECRET', datetime('now'), datetime('now') FROM portfolio_config WHERE id = 1;

-- Caching: the CDN connection, only if one was made
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'caching', 'cdn_provider', provider, 'string', NULL, datetime('now'), datetime('now') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'caching', 'cdn_zone', zone, 'string', NULL, datetime('now'), datetime('now') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'caching', 'cdn_token', token, 'string', 'SECRET', datetime('now'), datetime('now') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'caching', 'cdn_last_purge', COALESCE(last_purge, ''), 'string', NULL, datetime('now'), datetime('now') FROM cdn_config WHERE id = 'default';
INSERT INTO site_settings (id, `group`, `key`, value, type, flags, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'caching', 'cdn_last_error', COALESCE(last_error, ''), 'string', NULL, datetime('now'), datetime('now') FROM cdn_config WHERE id = 'default';

DROP TABLE forms_config;
DROP TABLE crm_config;
DROP TABLE podcast_config;
DROP TABLE portfolio_config;
DROP TABLE cdn_config;

-- legacy: 0091 one_signing_keys_table 581
-- Table consolidation step 2.1 (docs/table-consolidation.md).
--
-- `signing_keys` and `federation_keys` had the same columns and held one key
-- pair each: 'identity' (tokens, /.well-known/jwks.json) and 'publication'
-- (the ActivityPub identity). They are still two separate key pairs, one row
-- each, read by id, so neither purpose can pick up the other's key. They
-- just live in one table now.
INSERT OR IGNORE INTO signing_keys (id, private_pem, public_pem, created_at)
    SELECT id, private_pem, public_pem, created_at FROM federation_keys;
DROP TABLE federation_keys;

-- legacy: 0092 drop_article_gift_links 617
-- Table consolidation step 2.2 (docs/table-consolidation.md).
--
-- `article_gift_links` held gift links from vuuut's first, native
-- implementation, stored only as a SHA-256 hash. Nothing has written to it
-- since 2026-10-31, when gift links moved to Ghost's own `gift_links` +
-- `post_gift_links`; the table was only still read as a fallback. Every
-- known site was created after that (production from 2026-11-23) and holds
-- no rows, and the portable export never carried it. Its rows can't be
-- moved: only the hash is known, so they could never be shown again as a
-- link.
DROP TABLE article_gift_links;

-- legacy: 0093 gift_jobs 1136
-- Table consolidation step 2.3 (docs/table-consolidation.md).
--
-- Two queues of the same shape, keyed by the same gift token, become one:
-- kind 'deliver' (was scheduled_gift_deliveries: email the gift on its
-- delivery date) and kind 'remind' (was gift_reminders: "your gift ends
-- soon"). `deliver_at` becomes `due_at`, and the deliveries' `last_attempt_at`
-- becomes `claimed_at`: both record when a worker last took the job.
CREATE TABLE gift_jobs (
    token TEXT NOT NULL,
    kind TEXT NOT NULL,
    due_at TEXT NOT NULL,
    sent_at TEXT,
    claimed_at TEXT,
    attempts INTEGER NOT NULL DEFAULT 0,
    last_error TEXT,
    PRIMARY KEY (token, kind)
);
INSERT INTO gift_jobs (token, kind, due_at, sent_at, claimed_at, attempts, last_error)
    SELECT token, 'deliver', deliver_at, sent_at, last_attempt_at, attempts, last_error
    FROM scheduled_gift_deliveries;
INSERT INTO gift_jobs (token, kind, due_at, sent_at, claimed_at, attempts, last_error)
    SELECT token, 'remind', due_at, sent_at, claimed_at, attempts, last_error
    FROM gift_reminders;
DROP TABLE scheduled_gift_deliveries;
DROP TABLE gift_reminders;

-- legacy: 0094 ecom_side_tables 2560
-- Table consolidation step 2.4 (docs/table-consolidation.md).
--
-- Two one-to-one side tables become columns on their parent:
-- * ecom_payment_products (a product's Polar / Gumroad product ids)
--   -> ecom_products.polar_product, gumroad_product
-- * ecom_hosted_payments (an order's hosted-checkout state)
--   -> ecom_orders.hosted_provider, hosted_product_id, hosted_checkout_id,
--      hosted_checkout_url, hosted_receipt_id. The unique (provider,
--      receipt) pair that makes settling a receipt happen once stays, as a
--      unique index; orders that never used a hosted checkout leave both
--      NULL, which a unique index allows on both engines.
--
-- ecom_invoices stays a table on purpose: an invoice outlives its order, so
-- that a deleted order's number is never handed out again.
--
-- Also: ecom_files.stored -> stored_name. `stored` is reserved in MySQL.
ALTER TABLE ecom_products ADD COLUMN polar_product TEXT NOT NULL DEFAULT '';
ALTER TABLE ecom_products ADD COLUMN gumroad_product TEXT NOT NULL DEFAULT '';
UPDATE ecom_products SET
    polar_product = (SELECT p.polar_product FROM ecom_payment_products p WHERE p.product_id = ecom_products.id),
    gumroad_product = (SELECT p.gumroad_product FROM ecom_payment_products p WHERE p.product_id = ecom_products.id)
WHERE id IN (SELECT product_id FROM ecom_payment_products);

ALTER TABLE ecom_orders ADD COLUMN hosted_provider TEXT NULL;
ALTER TABLE ecom_orders ADD COLUMN hosted_product_id TEXT NULL;
ALTER TABLE ecom_orders ADD COLUMN hosted_checkout_id TEXT NOT NULL DEFAULT '';
ALTER TABLE ecom_orders ADD COLUMN hosted_checkout_url TEXT NOT NULL DEFAULT '';
ALTER TABLE ecom_orders ADD COLUMN hosted_receipt_id TEXT NULL;
UPDATE ecom_orders SET
    hosted_provider = (SELECT h.provider FROM ecom_hosted_payments h WHERE h.order_id = ecom_orders.id),
    hosted_product_id = (SELECT h.product_id FROM ecom_hosted_payments h WHERE h.order_id = ecom_orders.id),
    hosted_checkout_id = (SELECT h.checkout_id FROM ecom_hosted_payments h WHERE h.order_id = ecom_orders.id),
    hosted_checkout_url = (SELECT h.checkout_url FROM ecom_hosted_payments h WHERE h.order_id = ecom_orders.id),
    hosted_receipt_id = (SELECT h.receipt_id FROM ecom_hosted_payments h WHERE h.order_id = ecom_orders.id)
WHERE id IN (SELECT order_id FROM ecom_hosted_payments);
CREATE UNIQUE INDEX ecom_orders_hosted_receipt ON ecom_orders (hosted_provider, hosted_receipt_id);

DROP TABLE ecom_payment_products;
DROP TABLE ecom_hosted_payments;

ALTER TABLE ecom_files RENAME COLUMN stored TO stored_name;

-- legacy: 0095 event_ticket_lines 356
-- Table consolidation step 2.5 (docs/table-consolidation.md).
--
-- `lines` is a reserved word in MySQL, so the events repo couldn't read or
-- write registrations there. The column keeps its meaning (JSON: what each
-- registration bought, per ticket type) under a name MySQL accepts.
ALTER TABLE event_registrations RENAME COLUMN lines TO ticket_lines;

-- legacy: 0096 ims_grade_scale_setting 962
-- Table consolidation step 2.6 (docs/table-consolidation.md).
--
-- The institute's grade scale is configuration (a handful of rows edited
-- as one list on the IMS settings screen), so it moves from the
-- `ims_grades` table to one `site_settings` row, `ims_grade_scale`: a JSON
-- array of {letter, min_percent, point, remark}, highest first. No row (or
-- an empty array) still means "the default scale for this kind of
-- institute". Marks store scores, never grade ids, so nothing pointed at
-- the old rows.
INSERT INTO site_settings (id, `group`, `key`, value, type, created_at, updated_at)
SELECT lower(hex(randomblob(12))), 'ims', 'ims_grade_scale',
       json_group_array(json_object('letter', letter, 'min_percent', min_percent, 'point', point, 'remark', remark)),
       'array', datetime('now'), datetime('now')
FROM (SELECT letter, min_percent, point, remark FROM ims_grades ORDER BY min_percent DESC)
HAVING COUNT(*) > 0;
DROP TABLE ims_grades;

-- legacy: 0097 logs_into_actions 1156
-- Table consolidation step 2.8 (docs/table-consolidation.md).
--
-- Two private audit logs move into the site's audit log, Ghost's `actions`
-- table, keeping their ids and times:
-- * workflow_events (a post's editorial history) -> resource_type
--   'workflow', resource_id = the post, event = the kind, context
--   {"detail": …}
-- * permission_events (the Permissions tool's change log) -> resource_type
--   'staff_role', event = the action, context {"actor_name", "subject",
--   "detail"}; the name is kept because the user may since have gone.
INSERT OR IGNORE INTO actions (id, resource_id, resource_type, actor_id, actor_type, event, context, created_at)
    SELECT id, post_id, 'workflow', actor_id, 'user', kind, json_object('detail', detail), created_at
    FROM workflow_events;
INSERT OR IGNORE INTO actions (id, resource_id, resource_type, actor_id, actor_type, event, context, created_at)
    SELECT id, NULL, 'staff_role', actor_id, 'user', action,
           json_object('actor_name', actor_name, 'subject', subject, 'detail', detail), created_at
    FROM permission_events;
DROP TABLE workflow_events;
DROP TABLE permission_events;

-- legacy: 0098 categories 4616
-- Table consolidation step 2.10 (docs/table-consolidation.md).
--
-- Seven per-app category tables had the same shape and meaning, so they
-- become one shared `categories` table with an `app` column:
--   booking_categories -> app 'booking'      directory_categories -> 'directory'
--   job_categories     -> app 'jobs'         lms_categories       -> 'lms'
--   portfolio_categories -> app 'portfolio'  property_types       -> 'properties'
--   notice_categories  -> app 'notices' (the only app with `board_id`: a
--                         notice board's sections are unique per board)
-- Ids are kept, so every category_id / type_id still points at its row. No
-- foreign key pointed at these tables, so dropping them touches no other
-- row. A slug is unique per (app, board); other apps' board_id is ''.
-- Notice categories had no unique constraint, so a duplicate slug within a
-- board (if any) gets its id appended.
-- Demo content records a tool row as `table:id` in dummy_items; those are
-- rewritten to `categories:id` so removing an old demo batch still works.
CREATE TABLE categories (
    id          TEXT PRIMARY KEY,
    app         TEXT NOT NULL,
    board_id    TEXT NOT NULL DEFAULT '',
    name        TEXT NOT NULL,
    slug        TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    tint        TEXT NOT NULL DEFAULT 'blue',
    image       TEXT NOT NULL DEFAULT '',
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE UNIQUE INDEX categories_app_board_slug ON categories (app, board_id, slug);
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'booking', '', name, slug, description, tint, '', sort_order, created_at, updated_at FROM booking_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'directory', '', name, slug, description, tint, image, sort_order, created_at, updated_at FROM directory_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'jobs', '', name, slug, description, tint, '', sort_order, created_at, updated_at FROM job_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'lms', '', name, slug, description, tint, image, sort_order, created_at, updated_at FROM lms_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'portfolio', '', name, slug, description, tint, '', sort_order, created_at, updated_at FROM portfolio_categories;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT id, 'properties', '', name, slug, description, tint, image, sort_order, created_at, updated_at FROM property_types;
INSERT INTO categories (id, app, board_id, name, slug, description, tint, image, sort_order, created_at, updated_at)
    SELECT n.id, 'notices', n.board_id, n.name, CASE WHEN EXISTS (SELECT 1 FROM notice_categories d WHERE d.board_id = n.board_id AND d.slug = n.slug AND d.id < n.id) THEN n.slug || '-' || n.id ELSE n.slug END, n.description, n.tint, '', n.sort_order, n.created_at, n.updated_at
    FROM notice_categories n;
UPDATE dummy_items SET item_id = 'categories:' || substr(item_id, 20) WHERE kind = 'tool_row' AND item_id LIKE 'booking_categories:%';
UPDATE dummy_items SET item_id = 'categories:' || substr(item_id, 22) WHERE kind = 'tool_row' AND item_id LIKE 'directory_categories:%';
UPDATE dummy_items SET item_id = 'categories:' || substr(item_id, 16) WHERE kind = 'tool_row' AND item_id LIKE 'job_categories:%';
UPDATE dummy_items SET item_id = 'categories:' || substr(item_id, 16) WHERE kind = 'tool_row' AND item_id LIKE 'lms_categories:%';
UPDATE dummy_items SET item_id = 'categories:' || substr(item_id, 22) WHERE kind = 'tool_row' AND item_id LIKE 'portfolio_categories:%';
UPDATE dummy_items SET item_id = 'categories:' || substr(item_id, 16) WHERE kind = 'tool_row' AND item_id LIKE 'property_types:%';
UPDATE dummy_items SET item_id = 'categories:' || substr(item_id, 19) WHERE kind = 'tool_row' AND item_id LIKE 'notice_categories:%';
DROP TABLE booking_categories;
DROP TABLE directory_categories;
DROP TABLE job_categories;
DROP TABLE lms_categories;
DROP TABLE portfolio_categories;
DROP TABLE property_types;
DROP TABLE notice_categories;

-- legacy: 0099 community_relations 835
-- Table consolidation step 2.11: community_follows + community_blocks
-- → community_relations. Both were (member, member, created_at); `kind`
-- says which ('follow' | 'block'). See docs/table-consolidation.md.
CREATE TABLE community_relations (
  kind        TEXT NOT NULL,
  from_id     TEXT NOT NULL,
  to_id       TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (kind, from_id, to_id)
);
CREATE INDEX community_relations_to_idx ON community_relations (kind, to_id);

INSERT INTO community_relations (kind, from_id, to_id, created_at)
  SELECT 'follow', follower_id, followed_id, created_at FROM community_follows;
INSERT INTO community_relations (kind, from_id, to_id, created_at)
  SELECT 'block', blocker_id, blocked_id, created_at FROM community_blocks;

DROP TABLE community_follows;
DROP TABLE community_blocks;

-- legacy: 0100 federation_relations 1368
-- Table consolidation step 2.12: federation_followers, federation_following
-- and federation_blocks → federation_relations. All three key on the remote
-- `actor`; `kind` says which list a row is on:
--   'follower'  somebody follows this site     (inbox, follow_id)
--   'following' this site follows somebody      (inbox, follow_id, accepted)
--   'block'     this site blocked somebody
-- See docs/table-consolidation.md.
CREATE TABLE federation_relations (
  kind        TEXT NOT NULL,
  actor       TEXT NOT NULL,
  inbox       TEXT NOT NULL DEFAULT '',
  follow_id   TEXT NOT NULL DEFAULT '',
  accepted    INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (kind, actor)
);
CREATE INDEX federation_relations_created_idx ON federation_relations (kind, created_at);

INSERT INTO federation_relations (kind, actor, inbox, follow_id, accepted, created_at)
  SELECT 'follower', actor, inbox, follow_id, 1, created_at FROM federation_followers;
INSERT INTO federation_relations (kind, actor, inbox, follow_id, accepted, created_at)
  SELECT 'following', actor, inbox, follow_id, accepted, created_at FROM federation_following;
INSERT INTO federation_relations (kind, actor, created_at)
  SELECT 'block', actor, created_at FROM federation_blocks;

DROP TABLE federation_followers;
DROP TABLE federation_following;
DROP TABLE federation_blocks;

-- legacy: 0101 network_tables 2995
-- Table consolidation step 2.13 (docs/table-consolidation.md).
--
-- Likes, reports and notifications meant the same thing in the Social
-- network app and in Forums, so each pair becomes one shared `network_*`
-- table with an `app` column ('community' | 'forums'). Ids are kept.
-- A forum report is target_kind 'post', target_id = the forum post.

CREATE TABLE network_likes (
  app         TEXT NOT NULL,
  post_id     TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (app, post_id, member_id)
);
CREATE INDEX network_likes_member_idx ON network_likes (member_id);

CREATE TABLE network_reports (
  id           TEXT PRIMARY KEY,
  app          TEXT NOT NULL,
  reporter_id  TEXT NOT NULL,
  target_kind  TEXT NOT NULL,
  target_id    TEXT NOT NULL,
  reason       TEXT NOT NULL DEFAULT '',
  status       TEXT NOT NULL DEFAULT 'open',
  note         TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  resolved_at  TEXT
);
CREATE INDEX network_reports_status_idx ON network_reports (app, status, created_at);
CREATE INDEX network_reports_target_idx ON network_reports (app, target_kind, target_id);

CREATE TABLE network_notifications (
  id          TEXT PRIMARY KEY,
  app         TEXT NOT NULL,
  member_id   TEXT NOT NULL,
  actor_id    TEXT,
  kind        TEXT NOT NULL,
  post_id     TEXT,
  topic_id    TEXT,
  group_id    TEXT,
  thread_id   TEXT,
  read_at     TEXT,
  created_at  TEXT NOT NULL
);
CREATE INDEX network_notifications_member_idx ON network_notifications (app, member_id, read_at, created_at);

INSERT INTO network_likes (app, post_id, member_id, created_at)
  SELECT 'community', post_id, member_id, created_at FROM community_likes;
INSERT INTO network_likes (app, post_id, member_id, created_at)
  SELECT 'forums', post_id, member_id, created_at FROM forum_likes;

INSERT INTO network_reports (id, app, reporter_id, target_kind, target_id, reason, status, note, created_at, resolved_at)
  SELECT id, 'community', reporter_id, target_kind, target_id, reason, status, note, created_at, resolved_at FROM community_reports;
INSERT INTO network_reports (id, app, reporter_id, target_kind, target_id, reason, status, note, created_at, resolved_at)
  SELECT id, 'forums', reporter_id, 'post', post_id, reason, status, note, created_at, resolved_at FROM forum_reports;

INSERT INTO network_notifications (id, app, member_id, actor_id, kind, post_id, group_id, thread_id, read_at, created_at)
  SELECT id, 'community', member_id, actor_id, kind, post_id, group_id, thread_id, read_at, created_at FROM community_notifications;
INSERT INTO network_notifications (id, app, member_id, actor_id, kind, post_id, topic_id, read_at, created_at)
  SELECT id, 'forums', member_id, actor_id, kind, post_id, topic_id, read_at, created_at FROM forum_notifications;

DROP TABLE community_likes;
DROP TABLE forum_likes;
DROP TABLE community_reports;
DROP TABLE forum_reports;
DROP TABLE community_notifications;
DROP TABLE forum_notifications;

-- legacy: 0102 network_profiles 2697
-- Table consolidation step 2.16 (docs/table-consolidation.md).
--
-- community_profiles + forum_profiles -> network_profiles, one row per app
-- per member: key (app, member_id), app 'community' | 'forums'. A member's
-- status (a suspension), public handle and counters stay per app; only the
-- shape is shared. forum username -> handle, last_seen_at -> last_active_at.
-- Columns only one app uses keep their defaults in the other app's rows.

CREATE TABLE network_profiles (
  app             TEXT NOT NULL,
  member_id       TEXT NOT NULL,
  handle          TEXT NOT NULL,
  display_name    TEXT NOT NULL,
  avatar          TEXT NOT NULL DEFAULT '',
  status          TEXT NOT NULL DEFAULT 'active',
  post_count      INTEGER NOT NULL DEFAULT 0,
  last_active_at  TEXT,
  -- Social network
  headline        TEXT NOT NULL DEFAULT '',
  bio             TEXT NOT NULL DEFAULT '',
  cover           TEXT NOT NULL DEFAULT '',
  location        TEXT NOT NULL DEFAULT '',
  website         TEXT NOT NULL DEFAULT '',
  fields          TEXT NOT NULL DEFAULT '',
  messages        TEXT NOT NULL DEFAULT 'everyone',
  follower_count  INTEGER NOT NULL DEFAULT 0,
  following_count INTEGER NOT NULL DEFAULT 0,
  -- Forums
  title           TEXT NOT NULL DEFAULT '',
  signature       TEXT,
  role            TEXT NOT NULL DEFAULT 'member',
  email_replies   INTEGER NOT NULL DEFAULT 1,
  topic_count     INTEGER NOT NULL DEFAULT 0,
  likes_received  INTEGER NOT NULL DEFAULT 0,
  solutions       INTEGER NOT NULL DEFAULT 0,
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL,
  PRIMARY KEY (app, member_id),
  UNIQUE (app, handle)
);
CREATE INDEX network_profiles_member_idx ON network_profiles (member_id);

INSERT INTO network_profiles (app, member_id, handle, display_name, avatar, status, post_count, last_active_at,
    headline, bio, cover, location, website, fields, messages, follower_count, following_count, created_at, updated_at)
  SELECT 'community', member_id, handle, display_name, avatar, status, post_count, last_active_at,
    headline, bio, cover, location, website, fields, messages, follower_count, following_count, created_at, updated_at
  FROM community_profiles;
INSERT INTO network_profiles (app, member_id, handle, display_name, avatar, status, post_count, last_active_at,
    title, signature, role, email_replies, topic_count, likes_received, solutions, created_at, updated_at)
  SELECT 'forums', member_id, username, display_name, avatar, status, post_count, last_seen_at,
    title, signature, role, email_replies, topic_count, likes_received, solutions, created_at, updated_at
  FROM forum_profiles;

DROP TABLE community_profiles;
DROP TABLE forum_profiles;

-- legacy: 0103 people_roles 7537
-- Table consolidation step 2.17 (docs/table-consolidation.md).
--
-- `people` becomes the only profile. booking_staff, ims_staff,
-- podcast_people, portfolio_team and property_agents each kept a copy of the
-- person's profile (name, slug, title, bio, photo, email, phone, website,
-- links), kept in step by repos/people.rs ("mirror"). They become rows of
-- people_roles: what only the app knows, linked by person_id. Each role keeps
-- its old app row's id, so booking_bookings.staff_id, ims_*.teacher_id,
-- properties.agent_id, podcast_credits.person_id ... keep working.
--
-- Where the copy and `people` differ, `people` wins (it was the source the
-- mirror copied from). App rows never linked to a person get one first.
-- App-only fields that nothing filters on go in `data` (JSON).

CREATE TABLE people_roles (
  id             TEXT PRIMARY KEY,
  person_id      TEXT NOT NULL,
  app            TEXT NOT NULL,
  status         TEXT NOT NULL DEFAULT 'active',
  sort_order     INTEGER NOT NULL DEFAULT 0,
  -- IMS: the department, and teaching / non-teaching (both filtered on).
  department_id  TEXT,
  kind           TEXT NOT NULL DEFAULT '',
  -- What only the app uses: booking {tint, hours}, properties {agency,
  -- mobile, license, languages}, ims {qualifications, specialisation,
  -- joined_on, public}.
  data           TEXT NOT NULL DEFAULT '{}',
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE INDEX people_roles_person_idx ON people_roles (person_id);
CREATE INDEX people_roles_app_idx ON people_roles (app, status, sort_order);
CREATE INDEX people_roles_department_idx ON people_roles (department_id);

-- 1. Every app row gets a person. An unlinked row (or one linked to a
--    person that no longer exists) becomes a person with the row's id;
--    its slug gets the id appended if `people` already uses it.
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN a.slug || '-' || a.id ELSE a.slug END,
         a.name, a.title, COALESCE(a.bio, ''), a.photo, LOWER(a.email), a.phone, '', '',
         'active', 0, a.created_at, a.updated_at
  FROM booking_staff a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE booking_staff SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN a.slug || '-' || a.id ELSE a.slug END,
         a.name, a.title, COALESCE(a.bio, ''), a.photo, LOWER(a.email), a.phone, a.website, '',
         'active', 0, a.created_at, a.updated_at
  FROM property_agents a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE property_agents SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN a.slug || '-' || a.id ELSE a.slug END,
         a.name, a.title, COALESCE(a.bio, ''), a.photo, '', '', a.website, COALESCE(a.links, ''),
         'active', 0, a.created_at, a.updated_at
  FROM podcast_people a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE podcast_people SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN a.slug || '-' || a.id ELSE a.slug END,
         a.name, a.role, COALESCE(a.bio, ''), a.photo, LOWER(a.email), '', '', COALESCE(a.links, ''),
         'active', 0, a.created_at, a.updated_at
  FROM portfolio_team a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE portfolio_team SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);
INSERT INTO people (id, slug, name, title, bio, photo, email, phone, website, links, status, sort_order, created_at, updated_at)
  SELECT a.id,
         CASE WHEN EXISTS (SELECT 1 FROM people y WHERE y.slug = a.slug) THEN a.slug || '-' || a.id ELSE a.slug END,
         a.name, a.designation, COALESCE(a.bio, ''), a.photo, LOWER(a.email), a.phone, '', '',
         'active', 0, a.created_at, a.updated_at
  FROM ims_staff a WHERE (a.person_id = '' OR a.person_id IS NULL OR NOT EXISTS (SELECT 1 FROM people x WHERE x.id = a.person_id));
UPDATE ims_staff SET person_id = id
  WHERE person_id = '' OR person_id IS NULL OR person_id NOT IN (SELECT id FROM people);

-- 2. One role per app row, with the old row's id.
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'booking', status, sort_order, NULL, '', json_object('tint', tint, 'hours', COALESCE(hours, '')), created_at, updated_at FROM booking_staff;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'properties', status, sort_order, NULL, '', json_object('agency', agency, 'mobile', mobile, 'license', license, 'languages', languages), created_at, updated_at FROM property_agents;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'podcast', 'active', 0, NULL, '', '{}', created_at, updated_at FROM podcast_people;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'portfolio', status, sort_order, NULL, '', '{}', created_at, updated_at FROM portfolio_team;
INSERT INTO people_roles (id, person_id, app, status, sort_order, department_id, kind, data, created_at, updated_at)
  SELECT id, person_id, 'ims', status, sort_order, department_id, kind, json_object('qualifications', qualifications, 'specialisation', specialisation, 'joined_on', joined_on, 'public', public), created_at, updated_at FROM ims_staff;

-- 3. The copies go. Demo-content ledger rows follow the ids.
UPDATE dummy_items SET item_id = 'people_roles:' || SUBSTR(item_id, 15) WHERE kind = 'tool_row' AND item_id LIKE 'booking_staff:%';
UPDATE dummy_items SET item_id = 'people_roles:' || SUBSTR(item_id, 17) WHERE kind = 'tool_row' AND item_id LIKE 'property_agents:%';
UPDATE dummy_items SET item_id = 'people_roles:' || SUBSTR(item_id, 16) WHERE kind = 'tool_row' AND item_id LIKE 'podcast_people:%';
UPDATE dummy_items SET item_id = 'people_roles:' || SUBSTR(item_id, 16) WHERE kind = 'tool_row' AND item_id LIKE 'portfolio_team:%';
UPDATE dummy_items SET item_id = 'people_roles:' || SUBSTR(item_id, 11) WHERE kind = 'tool_row' AND item_id LIKE 'ims_staff:%';
DROP TABLE booking_staff;
DROP TABLE property_agents;
DROP TABLE podcast_people;
DROP TABLE portfolio_team;
DROP TABLE ims_staff;

-- legacy: 0104 vuuut_integrations 651
-- Step 2.18 (docs/table-consolidation.md): the four built-in integrations
-- carry Vuuut's name. Code finds them by slug
-- (repos::integrations::BUILTIN_RENAMES does the same after a restore).
UPDATE integrations SET slug = 'vuuut-internal-frontend', name = 'Vuuut Internal Frontend' WHERE slug = 'ghost-internal-frontend';
UPDATE integrations SET slug = 'vuuut-core-content', name = 'Vuuut Core Content API' WHERE slug = 'ghost-core-content';
UPDATE integrations SET slug = 'vuuut-scheduler', name = 'Vuuut Scheduler' WHERE slug = 'ghost-scheduler';
UPDATE integrations SET slug = 'vuuut-backup', name = 'Vuuut Backup' WHERE slug = 'ghost-backup';

-- legacy: 0105 vuuut_settings_defaults 515
-- Vuuut is its own CMS: seeded settings stop pointing at Ghost's accounts
-- and CDN. Only rows still holding the old seed value change.
UPDATE settings SET value = '' WHERE `key` = 'cover_image' AND value = 'https://static.ghost.org/v5.0.0/images/publication-cover.jpg';
UPDATE settings SET value = '' WHERE `key` = 'facebook' AND value = 'ghost';
UPDATE settings SET value = '' WHERE `key` = 'twitter' AND value = '@ghost';
UPDATE settings SET value = 'Vuuut' WHERE `key` = 'slack_username' AND value = 'Ghost';


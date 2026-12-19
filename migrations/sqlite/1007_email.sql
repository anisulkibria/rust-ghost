-- email: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE newsletters (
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
, title_font_category TEXT(191) NOT NULL DEFAULT 'sans_serif', title_alignment TEXT(191) NOT NULL DEFAULT 'center', title_font_weight TEXT(50) NOT NULL DEFAULT 'bold', body_font_category TEXT(191) NOT NULL DEFAULT 'sans_serif', link_style TEXT(50) NOT NULL DEFAULT 'underline', button_style TEXT(50) NOT NULL DEFAULT 'fill', button_corners TEXT(50) NOT NULL DEFAULT 'rounded', image_corners TEXT(50) NOT NULL DEFAULT 'square');

CREATE TABLE members_newsletters (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    newsletter_id TEXT(24) NOT NULL REFERENCES newsletters(id) ON DELETE CASCADE,
    status TEXT(50) NOT NULL DEFAULT 'confirmed'
);

CREATE TABLE emails (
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
, uuid TEXT(36), source_type TEXT(50), candidate_count INTEGER UNSIGNED, preflight_email_count INTEGER UNSIGNED, preparation_excluded_count INTEGER UNSIGNED, prepared_at TEXT);

CREATE TABLE email_batches (
    id TEXT PRIMARY KEY NOT NULL,
    email_id TEXT(24) NOT NULL REFERENCES emails(id) ON DELETE CASCADE,
    provider_id TEXT(191),
    status TEXT(50) NOT NULL DEFAULT 'submitted',
    created_at TEXT NOT NULL,
    updated_at TEXT
, member_segment TEXT(2000), recipient_count INTEGER UNSIGNED NOT NULL DEFAULT 0, submitted_count INTEGER UNSIGNED NOT NULL DEFAULT 0, error_status_code INTEGER, error_message TEXT(2000));
CREATE INDEX email_batches_email_idx ON email_batches (email_id);

CREATE TABLE email_recipients (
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
, member_uuid TEXT(36), mailgun_message_id TEXT(191));
CREATE INDEX email_recipients_email_member_idx ON email_recipients (email_id, member_id);
CREATE INDEX email_recipients_uuid_idx ON email_recipients (email_id, member_uuid);
CREATE INDEX email_recipients_provider_idx ON email_recipients (mailgun_message_id);
CREATE INDEX email_recipients_batch_idx ON email_recipients (batch_id);

CREATE TABLE email_recipient_failures (
    id TEXT PRIMARY KEY NOT NULL,
    email_id TEXT(24) NOT NULL REFERENCES emails(id) ON DELETE CASCADE,
    email_recipient_id TEXT(24),
    member_id TEXT(24),
    message TEXT(2000),
    failed_at TEXT
, batch_id TEXT(24), code INTEGER, enhanced_code TEXT(50), severity TEXT(50), event_id TEXT(191));
CREATE INDEX email_recipient_failures_email_idx ON email_recipient_failures (email_id);
CREATE UNIQUE INDEX email_recipient_failures_event_idx ON email_recipient_failures (event_id);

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
, email_id VARCHAR(24));
CREATE INDEX newsletter_clicks_link ON newsletter_clicks(link_id, created_at);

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

CREATE TABLE email_design_settings (
    id TEXT PRIMARY KEY,
    settings TEXT NOT NULL,
    created_at TEXT NOT NULL
);

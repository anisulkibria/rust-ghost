-- members: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE members (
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
, offer_id TEXT(24) REFERENCES offers(id) ON DELETE SET NULL);
CREATE INDEX members_created_at_idx ON members (created_at, id);
CREATE INDEX members_email_disabled_idx ON members (email_disabled);
CREATE INDEX members_offer_id_index ON members (offer_id);

CREATE TABLE labels (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(191) NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT
, slug TEXT);
CREATE UNIQUE INDEX labels_name_unique ON labels (name);
CREATE TRIGGER labels_slug_on_insert AFTER INSERT ON labels WHEN NEW.slug IS NULL
BEGIN UPDATE labels SET slug=lower(replace(NEW.name,' ','-')) WHERE id=NEW.id; END;

CREATE TABLE members_labels (
    id TEXT PRIMARY KEY NOT NULL,
    label_id TEXT(24) NOT NULL REFERENCES labels(id) ON DELETE CASCADE,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX members_labels_unique ON members_labels (member_id, label_id);

CREATE TABLE members_created_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL,
    source TEXT(50) NOT NULL DEFAULT 'admin',
    created_at TEXT NOT NULL
, attribution_id TEXT(24), attribution_type TEXT(50), attribution_url TEXT(2000), referrer_source TEXT(191), referrer_medium TEXT(191), referrer_url TEXT(2000), utm_source TEXT(191), utm_medium TEXT(191), utm_campaign TEXT(191), utm_term TEXT(191), utm_content TEXT(191));
CREATE INDEX members_created_events_idx ON members_created_events (member_id, source);
CREATE INDEX members_created_events_attribution_idx
    ON members_created_events (attribution_type, attribution_id);

CREATE TABLE members_stripe_customers (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    customer_id TEXT(191) NOT NULL UNIQUE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE members_metafields (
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

CREATE TABLE members_metafield_values (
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
CREATE UNIQUE INDEX members_metafield_values_leaf_unique
    ON members_metafield_values (member_id, metafield_key, path);
CREATE INDEX members_metafield_values_key_path_index
    ON members_metafield_values (metafield_key, path);

CREATE TABLE members_metafield_bindings (
    id TEXT(24) PRIMARY KEY NOT NULL,
    port TEXT(191) NOT NULL UNIQUE,
    metafield_key TEXT(191) NOT NULL REFERENCES members_metafields(key) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE INDEX members_metafield_bindings_key_index
    ON members_metafield_bindings (metafield_key);

CREATE TABLE members_metafield_change_events (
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
CREATE INDEX members_metafield_change_events_member_id_index
    ON members_metafield_change_events (member_id);

CREATE TABLE members_feedback (
    id TEXT PRIMARY KEY NOT NULL,
    score INTEGER UNSIGNED NOT NULL DEFAULT 0,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    post_id TEXT(24) NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);
CREATE UNIQUE INDEX members_feedback_member_post_idx
    ON members_feedback (member_id, post_id);

CREATE TABLE members_login_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL
);
CREATE INDEX members_login_events_member_idx ON members_login_events (member_id, created_at);

CREATE TABLE members_status_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    from_status TEXT(50),
    to_status TEXT(50) NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX members_status_events_member_idx ON members_status_events (member_id, created_at);

CREATE TABLE members_email_change_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    from_email TEXT(191),
    to_email TEXT(191) NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX members_email_change_events_member_idx ON members_email_change_events (member_id, created_at);

CREATE TABLE members_subscribe_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    newsletter_id TEXT(24),
    subscribed INTEGER NOT NULL DEFAULT 1,
    source TEXT(50),
    created_at TEXT NOT NULL
);
CREATE INDEX members_subscribe_events_member_idx ON members_subscribe_events (member_id, created_at);

CREATE TABLE members_subscription_created_events (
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
CREATE INDEX members_subscription_created_events_member_idx
    ON members_subscription_created_events (member_id, created_at);
CREATE INDEX members_subscription_created_events_attribution_idx
    ON members_subscription_created_events (attribution_type, attribution_id);

CREATE TABLE members_paid_subscription_events (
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
CREATE INDEX members_paid_subscription_events_member_idx
    ON members_paid_subscription_events (member_id, created_at);
CREATE INDEX members_paid_subscription_events_created_idx
    ON members_paid_subscription_events (created_at);

CREATE TABLE members_payment_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    amount INTEGER NOT NULL DEFAULT 0,
    currency TEXT(3),
    source TEXT(50),
    created_at TEXT NOT NULL
);
CREATE INDEX members_payment_events_member_idx ON members_payment_events (member_id, created_at);

CREATE TABLE members_product_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    product_id TEXT(24),
    action TEXT(50) NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX members_product_events_member_idx ON members_product_events (member_id, created_at);

CREATE TABLE members_cancel_events (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    subscription_id TEXT(24),
    from_plan TEXT(191),
    created_at TEXT NOT NULL
);
CREATE INDEX members_cancel_events_member_idx ON members_cancel_events (member_id, created_at);

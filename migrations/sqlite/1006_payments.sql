-- payments: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

CREATE TABLE products (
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

CREATE TABLE members_products (
    id TEXT PRIMARY KEY NOT NULL,
    member_id TEXT(24) NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    product_id TEXT(24) NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0,
    expiry_at TEXT
, subscription_id TEXT);
CREATE INDEX members_products_subscription ON members_products(subscription_id);

CREATE TABLE posts_products (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT(24) NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    product_id TEXT(24) NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0
);

CREATE TABLE benefits (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT(191) NOT NULL,
    slug TEXT(191) NOT NULL UNIQUE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE products_benefits (
    id TEXT PRIMARY KEY NOT NULL,
    product_id TEXT(24) NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    benefit_id TEXT(24) NOT NULL REFERENCES benefits(id) ON DELETE CASCADE,
    sort_order INTEGER UNSIGNED NOT NULL DEFAULT 0
);

CREATE TABLE offers (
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

CREATE TABLE subscriptions (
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

CREATE TABLE stripe_products (
    id TEXT PRIMARY KEY NOT NULL,
    stripe_product_id TEXT(255) NOT NULL UNIQUE,
    product_id TEXT(24) NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT
);

CREATE TABLE stripe_prices (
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

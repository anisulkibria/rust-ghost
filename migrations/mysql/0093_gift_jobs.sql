-- Table consolidation step 2.3 (docs/table-consolidation.md).
--
-- Two queues of the same shape, keyed by the same gift token, become one:
-- kind 'deliver' (was scheduled_gift_deliveries: email the gift on its
-- delivery date) and kind 'remind' (was gift_reminders: "your gift ends
-- soon"). `deliver_at` becomes `due_at`, and the deliveries' `last_attempt_at`
-- becomes `claimed_at`: both record when a worker last took the job.
CREATE TABLE gift_jobs (
    `token` VARCHAR(191) NOT NULL,
    `kind` VARCHAR(16) NOT NULL,
    `due_at` VARCHAR(32) NOT NULL,
    `sent_at` VARCHAR(32),
    `claimed_at` VARCHAR(32),
    `attempts` BIGINT NOT NULL DEFAULT 0,
    `last_error` VARCHAR(1000),
    PRIMARY KEY (`token`, `kind`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT INTO gift_jobs (`token`, `kind`, `due_at`, `sent_at`, `claimed_at`, `attempts`, `last_error`)
    SELECT `token`, 'deliver', `deliver_at`, `sent_at`, `last_attempt_at`, `attempts`, `last_error`
    FROM scheduled_gift_deliveries;
INSERT INTO gift_jobs (`token`, `kind`, `due_at`, `sent_at`, `claimed_at`, `attempts`, `last_error`)
    SELECT `token`, 'remind', `due_at`, `sent_at`, `claimed_at`, `attempts`, `last_error`
    FROM gift_reminders;
DROP TABLE scheduled_gift_deliveries;
DROP TABLE gift_reminders;

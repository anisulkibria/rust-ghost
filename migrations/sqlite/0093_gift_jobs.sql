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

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
INSERT IGNORE INTO actions (`id`, `resource_id`, `resource_type`, `actor_id`, `actor_type`, `event`, `context`, `created_at`)
    SELECT id, post_id, 'workflow', actor_id, 'user', kind, CAST(JSON_OBJECT('detail', detail) AS CHAR), created_at
    FROM workflow_events;
INSERT IGNORE INTO actions (`id`, `resource_id`, `resource_type`, `actor_id`, `actor_type`, `event`, `context`, `created_at`)
    SELECT id, NULL, 'staff_role', actor_id, 'user', action,
           CAST(JSON_OBJECT('actor_name', actor_name, 'subject', subject, 'detail', detail) AS CHAR), created_at
    FROM permission_events;
DROP TABLE workflow_events;
DROP TABLE permission_events;

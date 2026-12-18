-- Table consolidation step 2.1 (docs/table-consolidation.md).
--
-- `signing_keys` and `federation_keys` had the same columns and held one key
-- pair each: 'identity' (tokens, /.well-known/jwks.json) and 'publication'
-- (the ActivityPub identity). They are still two separate key pairs, one row
-- each, read by id, so neither purpose can pick up the other's key. They
-- just live in one table now.
INSERT IGNORE INTO signing_keys (`id`, `private_pem`, `public_pem`, `created_at`)
    SELECT `id`, `private_pem`, `public_pem`, `created_at` FROM federation_keys;
DROP TABLE federation_keys;

-- media: generated from the legacy migrations by crates/vuuut-db/tests/squash.rs.
-- Do not edit; add a new migration instead.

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
CREATE INDEX media_meta_kind ON media_meta(kind);

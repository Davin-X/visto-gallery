-- Opt-in, on-device recognition results that library search also matches.
-- A row means "tried"; media_size changing means the file needs another pass.
CREATE TABLE IF NOT EXISTS media_search_index (
    media_id TEXT PRIMARY KEY REFERENCES media_items (id) ON DELETE CASCADE,
    text TEXT NOT NULL,     -- words read in the picture
    labels TEXT NOT NULL,   -- what the picture shows
    failed INTEGER NOT NULL,
    media_size INTEGER NOT NULL
);

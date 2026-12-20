-- Saved states of a photo's edit recipe, so an earlier look can be brought back.
-- media_size is the file's size when saved: a different size means the pixels changed.
CREATE TABLE IF NOT EXISTS edit_versions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    media_id TEXT NOT NULL REFERENCES media_items (id) ON DELETE CASCADE,
    edits TEXT NOT NULL,        -- JSON EditValues
    crop TEXT,                  -- JSON CropState (nullable)
    media_size INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_edit_versions_media ON edit_versions (media_id);

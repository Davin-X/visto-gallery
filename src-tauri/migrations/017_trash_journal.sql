-- Catalog rows of items moved to the Trash, kept so Undo can put back their
-- albums, tags, ratings and edit history along with the file. One row per
-- source row; `row_json` holds its columns. Entries expire after 30 days.
CREATE TABLE IF NOT EXISTS trash_journal (
    media_id TEXT NOT NULL,
    path TEXT NOT NULL,
    tbl TEXT NOT NULL,
    row_json TEXT NOT NULL,
    trashed_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_trash_journal_path ON trash_journal (path);
CREATE INDEX IF NOT EXISTS idx_trash_journal_trashed_at ON trash_journal (trashed_at);

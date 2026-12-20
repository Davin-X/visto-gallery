-- NULL: not read yet. 0: read, but the container does not say.
ALTER TABLE media_items ADD COLUMN duration_ms INTEGER;

-- A rewritten file must be read again.
CREATE TRIGGER media_items_duration_stale
AFTER UPDATE OF size, modified_at ON media_items
WHEN OLD.size IS NOT NEW.size OR OLD.modified_at IS NOT NEW.modified_at
BEGIN
    UPDATE media_items SET duration_ms = NULL WHERE id = NEW.id;
END;

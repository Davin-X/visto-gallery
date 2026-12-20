-- When each source was last walked completely. NULL until its next scan.
ALTER TABLE library_folders ADD COLUMN last_scanned_at INTEGER;

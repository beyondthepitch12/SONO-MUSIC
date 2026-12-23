-- SONO schema, version 2: local library metadata.
--
-- Forward-only. Version 1 created the library tables with the minimum columns the
-- shell needed; this migration adds the metadata that real files carry, plus the
-- bookkeeping needed for rescanning and for reporting missing files without
-- deleting the user's records.
--
-- Artwork is stored as files next to the database and referenced by relative
-- name in `artwork_path`, so the database never holds image blobs.

ALTER TABLE tracks ADD COLUMN album_artist TEXT;
ALTER TABLE tracks ADD COLUMN disc_number INTEGER;
ALTER TABLE tracks ADD COLUMN genre TEXT;
ALTER TABLE tracks ADD COLUMN release_year INTEGER;
ALTER TABLE tracks ADD COLUMN format TEXT;
ALTER TABLE tracks ADD COLUMN bitrate_kbps INTEGER;
ALTER TABLE tracks ADD COLUMN sample_rate_hz INTEGER;
ALTER TABLE tracks ADD COLUMN artwork_mime TEXT;
ALTER TABLE tracks ADD COLUMN file_size_bytes INTEGER;
ALTER TABLE tracks ADD COLUMN file_modified_ms INTEGER;
-- NULL means the file was present at the last scan; a timestamp marks a file that
-- has gone missing. Records are never deleted automatically.
ALTER TABLE tracks ADD COLUMN missing_since INTEGER;
ALTER TABLE tracks ADD COLUMN updated_at INTEGER;

CREATE INDEX idx_tracks_title ON tracks (title);
CREATE INDEX idx_tracks_album_artist ON tracks (album_artist);
CREATE INDEX idx_tracks_missing_since ON tracks (missing_since);

ALTER TABLE library_folders ADD COLUMN last_scanned_at INTEGER;
ALTER TABLE library_folders ADD COLUMN is_missing INTEGER NOT NULL DEFAULT 0;

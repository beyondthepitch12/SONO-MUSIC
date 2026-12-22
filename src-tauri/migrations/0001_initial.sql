-- SONO schema, version 1.
--
-- Foundation schema only: it defines the shapes the library, playlist, download,
-- and preference modules will use. No rows are inserted by the application yet,
-- and the schema version is tracked in PRAGMA user_version by the migration runner.

CREATE TABLE tracks (
    id           TEXT PRIMARY KEY,
    title        TEXT NOT NULL,
    artist_name  TEXT NOT NULL DEFAULT '',
    album_title  TEXT,
    duration_ms  INTEGER,
    file_path    TEXT NOT NULL UNIQUE,
    artwork_path TEXT,
    track_number INTEGER,
    added_at     INTEGER NOT NULL,
    provider_id  TEXT NOT NULL DEFAULT 'local'
);

CREATE INDEX idx_tracks_artist_name ON tracks (artist_name);
CREATE INDEX idx_tracks_album_title ON tracks (album_title);
CREATE INDEX idx_tracks_added_at ON tracks (added_at);

CREATE TABLE playlists (
    id           TEXT PRIMARY KEY,
    name         TEXT NOT NULL,
    description  TEXT,
    artwork_kind TEXT NOT NULL DEFAULT 'none'
                 CHECK (artwork_kind IN ('none', 'custom', 'default')),
    artwork_path TEXT,
    created_at   INTEGER NOT NULL,
    updated_at   INTEGER NOT NULL,
    CHECK (artwork_kind <> 'custom' OR artwork_path IS NOT NULL)
);

CREATE TABLE playlist_tracks (
    playlist_id TEXT NOT NULL REFERENCES playlists (id) ON DELETE CASCADE,
    track_id    TEXT NOT NULL REFERENCES tracks (id) ON DELETE CASCADE,
    position    INTEGER NOT NULL,
    added_at    INTEGER NOT NULL,
    PRIMARY KEY (playlist_id, track_id)
);

CREATE INDEX idx_playlist_tracks_position ON playlist_tracks (playlist_id, position);

CREATE TABLE downloads (
    id             TEXT PRIMARY KEY,
    track_id       TEXT NOT NULL,
    provider_id    TEXT NOT NULL,
    status         TEXT NOT NULL
                   CHECK (status IN ('queued', 'running', 'paused', 'completed', 'failed', 'cancelled')),
    bytes_received INTEGER,
    bytes_total    INTEGER,
    error_message  TEXT,
    created_at     INTEGER NOT NULL,
    completed_at   INTEGER
);

CREATE TABLE preferences (
    key        TEXT PRIMARY KEY,
    value      TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE library_folders (
    path     TEXT PRIMARY KEY,
    added_at INTEGER NOT NULL
);

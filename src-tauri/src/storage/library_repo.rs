//! Track repository: every statement that touches the library tables lives here.
//!
//! All values are bound as parameters. The only text spliced into a statement is
//! the `ORDER BY` fragment, which comes from `TrackSortField::order_by` and
//! `SortDirection::as_sql` — fixed string literals, never user input.

use std::collections::HashSet;

use rusqlite::{params, Connection, OptionalExtension, Row};
use uuid::Uuid;

use super::StorageError;
use crate::models::{Album, Artist, LibraryFolder, Track, TrackQuery};

const TRACK_COLUMNS: &str = "id, title, artist_name, album_title, album_artist, duration_ms, \
     track_number, disc_number, genre, release_year, format, bitrate_kbps, sample_rate_hz, \
     file_path, artwork_path, artwork_mime, missing_since, added_at";

/// What the importer needs to know about a row that already exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackState {
    pub id: String,
    pub file_size_bytes: Option<i64>,
    pub file_modified_ms: Option<i64>,
    pub artwork_path: Option<String>,
    pub missing_since: Option<i64>,
}

/// Metadata for one file, produced by the importer and written by the repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackInput {
    pub title: String,
    pub artist_name: Option<String>,
    pub album_title: Option<String>,
    pub album_artist: Option<String>,
    pub duration_ms: Option<i64>,
    pub track_number: Option<i64>,
    pub disc_number: Option<i64>,
    pub genre: Option<String>,
    pub release_year: Option<i64>,
    pub format: Option<String>,
    pub bitrate_kbps: Option<i64>,
    pub sample_rate_hz: Option<i64>,
    pub file_path: String,
    pub file_size_bytes: i64,
    pub file_modified_ms: i64,
    pub artwork_path: Option<String>,
    pub artwork_mime: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpsertOutcome {
    Inserted,
    Updated,
}

fn track_from_row(row: &Row<'_>) -> rusqlite::Result<Track> {
    let artwork_path: Option<String> = row.get(14)?;
    let missing_since: Option<i64> = row.get(16)?;
    // `artist_name` is NOT NULL in schema v1; an empty string means "unknown".
    let artist_name: String = row.get(2)?;

    Ok(Track {
        id: row.get(0)?,
        title: row.get(1)?,
        artist_name: (!artist_name.is_empty()).then_some(artist_name),
        album_title: row.get(3)?,
        album_artist: row.get(4)?,
        duration_ms: row.get(5)?,
        track_number: row.get(6)?,
        disc_number: row.get(7)?,
        genre: row.get(8)?,
        release_year: row.get(9)?,
        format: row.get(10)?,
        bitrate_kbps: row.get(11)?,
        sample_rate_hz: row.get(12)?,
        file_path: row.get(13)?,
        artwork_mime: row.get(15)?,
        has_artwork: artwork_path.is_some(),
        is_missing: missing_since.is_some(),
        added_at: row.get(17)?,
    })
}

/// Escapes the wildcards SQLite treats specially so a search for "100%" is literal.
/// Empty text in the database means "unknown" to the UI.
fn optional_text(value: Option<String>) -> Option<String> {
    value.filter(|text| !text.is_empty())
}

fn like_pattern(search: &str) -> String {
    let escaped = search
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

fn search_clause(search: Option<&str>) -> (String, Vec<String>) {
    match search.map(str::trim).filter(|value| !value.is_empty()) {
        Some(term) => (
            "WHERE (title LIKE ? ESCAPE '\\' \
             OR IFNULL(artist_name, '') LIKE ? ESCAPE '\\' \
             OR IFNULL(album_title, '') LIKE ? ESCAPE '\\' \
             OR IFNULL(album_artist, '') LIKE ? ESCAPE '\\')"
                .to_string(),
            vec![
                like_pattern(term),
                like_pattern(term),
                like_pattern(term),
                like_pattern(term),
            ],
        ),
        None => (String::new(), Vec::new()),
    }
}

pub fn find_track_state(
    conn: &Connection,
    file_path: &str,
) -> Result<Option<TrackState>, StorageError> {
    let state = conn
        .query_row(
            "SELECT id, file_size_bytes, file_modified_ms, artwork_path, missing_since
             FROM tracks WHERE file_path = ?1",
            params![file_path],
            |row| {
                Ok(TrackState {
                    id: row.get(0)?,
                    file_size_bytes: row.get(1)?,
                    file_modified_ms: row.get(2)?,
                    artwork_path: row.get(3)?,
                    missing_since: row.get(4)?,
                })
            },
        )
        .optional()?;

    Ok(state)
}

pub fn upsert_track(
    conn: &Connection,
    existing: Option<&TrackState>,
    input: &TrackInput,
    now_ms: i64,
) -> Result<UpsertOutcome, StorageError> {
    match existing {
        Some(state) => {
            conn.execute(
                "UPDATE tracks SET
                    title = ?1, artist_name = IFNULL(?2, ''), album_title = ?3, album_artist = ?4,
                    duration_ms = ?5, track_number = ?6, disc_number = ?7, genre = ?8,
                    release_year = ?9, format = ?10, bitrate_kbps = ?11, sample_rate_hz = ?12,
                    file_path = ?13, artwork_path = ?14, artwork_mime = ?15,
                    file_size_bytes = ?16, file_modified_ms = ?17, missing_since = NULL,
                    updated_at = ?18
                 WHERE id = ?19",
                params![
                    input.title,
                    input.artist_name,
                    input.album_title,
                    input.album_artist,
                    input.duration_ms,
                    input.track_number,
                    input.disc_number,
                    input.genre,
                    input.release_year,
                    input.format,
                    input.bitrate_kbps,
                    input.sample_rate_hz,
                    input.file_path,
                    input.artwork_path,
                    input.artwork_mime,
                    input.file_size_bytes,
                    input.file_modified_ms,
                    now_ms,
                    state.id,
                ],
            )?;
            Ok(UpsertOutcome::Updated)
        }
        None => {
            conn.execute(
                "INSERT INTO tracks (
                    id, title, artist_name, album_title, album_artist, duration_ms,
                    track_number, disc_number, genre, release_year, format, bitrate_kbps,
                    sample_rate_hz, file_path, artwork_path, artwork_mime, file_size_bytes,
                    file_modified_ms, added_at, updated_at, provider_id
                 ) VALUES (
                    ?1, ?2, IFNULL(?3, ''), ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                    ?16, ?17, ?18, ?19, ?19, 'local'
                 )",
                params![
                    Uuid::new_v4().to_string(),
                    input.title,
                    input.artist_name,
                    input.album_title,
                    input.album_artist,
                    input.duration_ms,
                    input.track_number,
                    input.disc_number,
                    input.genre,
                    input.release_year,
                    input.format,
                    input.bitrate_kbps,
                    input.sample_rate_hz,
                    input.file_path,
                    input.artwork_path,
                    input.artwork_mime,
                    input.file_size_bytes,
                    input.file_modified_ms,
                    now_ms,
                ],
            )?;
            Ok(UpsertOutcome::Inserted)
        }
    }
}

/// Clears the missing marker for a track whose file is present again.
pub fn mark_track_present(conn: &Connection, id: &str, now_ms: i64) -> Result<(), StorageError> {
    conn.execute(
        "UPDATE tracks SET missing_since = NULL, updated_at = ?1
         WHERE id = ?2 AND missing_since IS NOT NULL",
        params![now_ms, id],
    )?;
    Ok(())
}

/// One track by id. Used by playback to resolve a playable file from the library.
pub fn track_by_id(conn: &Connection, id: &str) -> Result<Option<Track>, StorageError> {
    let sql = format!("SELECT {TRACK_COLUMNS} FROM tracks WHERE id = ?1");
    let track = conn
        .query_row(&sql, params![id], track_from_row)
        .optional()?;
    Ok(track)
}

pub fn list_tracks(
    conn: &Connection,
    query: &TrackQuery,
) -> Result<(Vec<Track>, i64), StorageError> {
    let (clause, patterns) = search_clause(query.search.as_deref());

    let total: i64 = match patterns.is_empty() {
        true => conn.query_row("SELECT COUNT(*) FROM tracks", [], |row| row.get(0))?,
        false => conn.query_row(
            &format!("SELECT COUNT(*) FROM tracks {clause}"),
            rusqlite::params_from_iter(patterns.iter()),
            |row| row.get(0),
        )?,
    };

    let sql = format!(
        "SELECT {TRACK_COLUMNS} FROM tracks {clause} ORDER BY {} {}, id ASC LIMIT ? OFFSET ?",
        query.order_by(),
        query.direction()
    );

    let mut statement = conn.prepare(&sql)?;
    let mut bound: Vec<String> = patterns;
    bound.push(query.page_size().to_string());
    bound.push(query.offset().to_string());

    let mut tracks = Vec::new();
    let mut rows = statement.query(rusqlite::params_from_iter(bound.iter()))?;
    while let Some(row) = rows.next()? {
        tracks.push(track_from_row(row)?);
    }

    Ok((tracks, total))
}

pub fn list_albums(
    conn: &Connection,
    search: Option<&str>,
    limit: u32,
) -> Result<Vec<Album>, StorageError> {
    let term = search
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(like_pattern);
    let sql = "SELECT
            album_title,
            owner,
            COUNT(*) AS track_count,
            MIN(release_year) AS release_year,
            (SELECT t2.id FROM tracks t2
              WHERE IFNULL(t2.album_title, '') = IFNULL(t1.album_title, '')
                AND IFNULL(COALESCE(t2.album_artist, t2.artist_name), '') =
                    IFNULL(COALESCE(t1.album_artist, t1.artist_name), '')
                AND t2.artwork_path IS NOT NULL
              LIMIT 1) AS artwork_track_id,
            (SELECT t2.artwork_mime FROM tracks t2
              WHERE IFNULL(t2.album_title, '') = IFNULL(t1.album_title, '')
                AND IFNULL(COALESCE(t2.album_artist, t2.artist_name), '') =
                    IFNULL(COALESCE(t1.album_artist, t1.artist_name), '')
                AND t2.artwork_path IS NOT NULL
              LIMIT 1) AS artwork_mime
         FROM (
            SELECT *, COALESCE(album_artist, artist_name) AS owner FROM tracks
         ) AS t1
         WHERE (?1 IS NULL
                OR IFNULL(album_title, '') LIKE ?1 ESCAPE '\\'
                OR IFNULL(owner, '') LIKE ?1 ESCAPE '\\')
         GROUP BY IFNULL(album_title, ''), IFNULL(owner, '')
         ORDER BY IFNULL(album_title, '') COLLATE NOCASE ASC, IFNULL(owner, '') COLLATE NOCASE ASC
         LIMIT ?2"
        .to_string();

    let mut statement = conn.prepare(&sql)?;
    let mut rows = statement.query(params![term, limit])?;
    let mut albums = Vec::new();
    while let Some(row) = rows.next()? {
        let artwork_track_id: Option<String> = row.get(4)?;
        albums.push(Album {
            title: optional_text(row.get::<_, Option<String>>(0)?),
            artist_name: optional_text(row.get::<_, Option<String>>(1)?),
            track_count: row.get(2)?,
            year: row.get(3)?,
            has_artwork: artwork_track_id.is_some(),
            artwork_track_id,
            artwork_mime: row.get(5)?,
        });
    }

    Ok(albums)
}

pub fn list_artists(
    conn: &Connection,
    search: Option<&str>,
    limit: u32,
) -> Result<Vec<Artist>, StorageError> {
    let term = search
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(like_pattern);
    let sql = "SELECT
            artist_name,
            COUNT(*) AS track_count,
            COUNT(DISTINCT IFNULL(album_title, '')) AS album_count
         FROM tracks
         WHERE (?1 IS NULL
                OR IFNULL(artist_name, '') LIKE ?1 ESCAPE '\\'
                OR IFNULL(album_title, '') LIKE ?1 ESCAPE '\\')
         GROUP BY IFNULL(artist_name, '')
         ORDER BY IFNULL(artist_name, '') COLLATE NOCASE ASC
         LIMIT ?2";

    let mut statement = conn.prepare(sql)?;
    let mut rows = statement.query(params![term, limit])?;
    let mut artists = Vec::new();
    while let Some(row) = rows.next()? {
        artists.push(Artist {
            name: optional_text(row.get::<_, Option<String>>(0)?),
            track_count: row.get(1)?,
            album_count: row.get(2)?,
        });
    }

    Ok(artists)
}

/// `path` plus a separator, used for "is this track inside this folder" tests.
fn is_under(conn: &Connection, path: &str) -> Result<Vec<(String, String)>, StorageError> {
    let mut statement = conn.prepare(
        "SELECT id, file_path FROM tracks
         WHERE substr(file_path, 1, length(?1)) = ?1
           AND length(file_path) > length(?1)",
    )?;
    let mut rows = statement.query(params![path])?;
    let mut inside = Vec::new();
    while let Some(row) = rows.next()? {
        inside.push((row.get(0)?, row.get(1)?));
    }
    Ok(inside)
}

/// Marks tracks under `folder` that were not part of the latest scan as missing.
///
/// Returns the identifiers that were newly marked so the caller can report them.
pub fn mark_missing_in_folder(
    conn: &Connection,
    folder: &str,
    seen: &HashSet<String>,
    now_ms: i64,
) -> Result<Vec<String>, StorageError> {
    let separator = std::path::MAIN_SEPARATOR.to_string();
    let mut newly_missing = Vec::new();

    for (id, file_path) in is_under(conn, folder)? {
        if seen.contains(&file_path) {
            continue;
        }
        let is_direct_child = file_path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with(&separator) || rest.starts_with('/'));

        if !is_direct_child {
            continue;
        }

        let changed = conn.execute(
            "UPDATE tracks SET missing_since = COALESCE(missing_since, ?1)
             WHERE id = ?2 AND missing_since IS NULL",
            params![now_ms, id],
        )?;
        if changed > 0 {
            newly_missing.push(file_path);
        }
    }

    Ok(newly_missing)
}

pub fn upsert_folder(
    conn: &Connection,
    path: &str,
    now_ms: i64,
) -> Result<LibraryFolder, StorageError> {
    conn.execute(
        "INSERT INTO library_folders (path, added_at, last_scanned_at, is_missing)
         VALUES (?1, ?2, NULL, 0)
         ON CONFLICT (path) DO UPDATE SET is_missing = 0",
        params![path, now_ms],
    )?;

    folder_by_path(conn, path)?
        .ok_or_else(|| StorageError::from(rusqlite::Error::QueryReturnedNoRows))
}

fn folder_by_path(conn: &Connection, path: &str) -> Result<Option<LibraryFolder>, StorageError> {
    let folder = conn
        .query_row(
            "SELECT path, added_at, last_scanned_at, is_missing FROM library_folders WHERE path = ?1",
            params![path],
            |row| {
                Ok(LibraryFolder {
                    path: row.get(0)?,
                    added_at: row.get(1)?,
                    last_scanned_at: row.get(2)?,
                    is_missing: row.get::<_, i64>(3)? != 0,
                    track_count: 0,
                })
            },
        )
        .optional()?;

    Ok(folder)
}

pub fn list_folders(conn: &Connection) -> Result<Vec<LibraryFolder>, StorageError> {
    let mut statement = conn.prepare(
        "SELECT path, added_at, last_scanned_at, is_missing FROM library_folders
         ORDER BY path COLLATE NOCASE ASC",
    )?;

    let mut folders = Vec::new();
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let path: String = row.get(0)?;
        let track_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM tracks
             WHERE substr(file_path, 1, length(?1)) = ?1
               AND length(file_path) > length(?1)
               AND substr(file_path, length(?1) + 1, 1) IN ('/', '\\')",
            params![path],
            |count_row| count_row.get(0),
        )?;

        folders.push(LibraryFolder {
            path,
            added_at: row.get(1)?,
            last_scanned_at: row.get(2)?,
            is_missing: row.get::<_, i64>(3)? != 0,
            track_count,
        });
    }

    Ok(folders)
}

pub fn remove_folder(conn: &Connection, path: &str) -> Result<bool, StorageError> {
    let removed = conn.execute("DELETE FROM library_folders WHERE path = ?1", params![path])?;
    Ok(removed > 0)
}

pub fn mark_folder_scanned(
    conn: &Connection,
    path: &str,
    now_ms: i64,
    is_missing: bool,
) -> Result<(), StorageError> {
    conn.execute(
        "UPDATE library_folders SET last_scanned_at = ?1, is_missing = ?2 WHERE path = ?3",
        params![now_ms, i64::from(is_missing), path],
    )?;
    Ok(())
}

/// How many tracks still point at an artwork file. Used before deleting it.
pub fn artwork_reference_count(conn: &Connection, artwork_path: &str) -> Result<i64, StorageError> {
    let count = conn.query_row(
        "SELECT COUNT(*) FROM tracks WHERE artwork_path = ?1",
        params![artwork_path],
        |row| row.get(0),
    )?;
    Ok(count)
}

pub fn artwork_path_for_track(
    conn: &Connection,
    track_id: &str,
) -> Result<Option<String>, StorageError> {
    let path = conn
        .query_row(
            "SELECT artwork_path FROM tracks WHERE id = ?1",
            params![track_id],
            |row| row.get::<_, Option<String>>(0),
        )
        .optional()?
        .flatten();
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{SortDirection, TrackSortField};
    use crate::storage::Storage;

    fn storage() -> Storage {
        Storage::open_in_memory().expect("open in-memory storage")
    }

    fn input(
        file_name: &str,
        title: &str,
        artist: Option<&str>,
        album: Option<&str>,
    ) -> TrackInput {
        TrackInput {
            title: title.to_owned(),
            artist_name: artist.map(str::to_owned),
            album_title: album.map(str::to_owned),
            album_artist: None,
            duration_ms: Some(180_000),
            track_number: Some(1),
            disc_number: None,
            genre: None,
            release_year: Some(2020),
            format: Some("FLAC".to_owned()),
            bitrate_kbps: Some(900),
            sample_rate_hz: Some(44_100),
            file_path: format!("/music/{file_name}"),
            file_size_bytes: 1024,
            file_modified_ms: 1_600_000_000_000,
            artwork_path: None,
            artwork_mime: None,
        }
    }

    fn insert(storage: &Storage, track: &TrackInput, now: i64) -> String {
        upsert_track(storage.connection(), None, track, now).expect("insert track");
        find_track_state(storage.connection(), &track.file_path)
            .expect("read state")
            .expect("track exists")
            .id
    }

    #[test]
    fn inserted_tracks_can_be_read_back_by_id() {
        let storage = storage();
        let id = insert(
            &storage,
            &input("a.flac", "Aurora", Some("Nova Lane"), Some("Night Signals")),
            1,
        );

        let track = track_by_id(storage.connection(), &id)
            .expect("query")
            .expect("track found");

        assert_eq!(track.title, "Aurora");
        assert_eq!(track.artist_name.as_deref(), Some("Nova Lane"));
        assert_eq!(track.album_title.as_deref(), Some("Night Signals"));
        assert_eq!(track.duration_ms, Some(180_000));
        assert_eq!(track.added_at, 1);
        assert!(!track.has_artwork);
        assert!(!track.is_missing);
    }

    #[test]
    fn unknown_artists_are_stored_as_empty_and_reported_as_none() {
        let storage = storage();
        let id = insert(&storage, &input("b.flac", "Untitled", None, None), 1);

        let track = track_by_id(storage.connection(), &id)
            .expect("query")
            .expect("track found");

        assert_eq!(track.artist_name, None);
        assert_eq!(track.album_title, None);
    }

    #[test]
    fn updating_an_existing_path_keeps_the_row_and_its_identity() {
        let storage = storage();
        let first = input("c.flac", "First", Some("Nova Lane"), None);
        let id = insert(&storage, &first, 1);

        let mut changed = first.clone();
        changed.title = "Second".to_owned();
        let state = find_track_state(storage.connection(), &changed.file_path)
            .expect("read state")
            .expect("track exists");
        let outcome =
            upsert_track(storage.connection(), Some(&state), &changed, 2).expect("update");

        assert_eq!(outcome, UpsertOutcome::Updated);
        let (tracks, total) =
            list_tracks(storage.connection(), &TrackQuery::default()).expect("list");
        assert_eq!(total, 1);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].id, id);
        assert_eq!(tracks[0].title, "Second");
    }

    #[test]
    fn search_matches_title_artist_and_album_case_insensitively() {
        let storage = storage();
        insert(
            &storage,
            &input("1.flac", "Aurora", Some("Nova Lane"), Some("Night Signals")),
            1,
        );
        insert(
            &storage,
            &input(
                "2.flac",
                "Glasshouse",
                Some("Other Artist"),
                Some("Daylight"),
            ),
            2,
        );

        let query = |term: &str| TrackQuery {
            search: Some(term.to_owned()),
            ..TrackQuery::default()
        };

        let (by_title, total) = list_tracks(storage.connection(), &query("aurora")).expect("list");
        assert_eq!(total, 1);
        assert_eq!(by_title[0].title, "Aurora");

        let (by_artist, _) = list_tracks(storage.connection(), &query("NOVA")).expect("list");
        assert_eq!(by_artist.len(), 1);

        let (by_album, _) = list_tracks(storage.connection(), &query("daylight")).expect("list");
        assert_eq!(by_album[0].title, "Glasshouse");

        let (none, total) =
            list_tracks(storage.connection(), &query("nothing here")).expect("list");
        assert!(none.is_empty());
        assert_eq!(total, 0);
    }

    #[test]
    fn search_treats_wildcards_literally() {
        let storage = storage();
        insert(
            &storage,
            &input("1.flac", "100% Pure", Some("Nova Lane"), None),
            1,
        );
        insert(
            &storage,
            &input("2.flac", "1000 Miles", Some("Nova Lane"), None),
            2,
        );

        let query = TrackQuery {
            search: Some("100%".to_owned()),
            ..TrackQuery::default()
        };
        let (tracks, total) = list_tracks(storage.connection(), &query).expect("list");

        assert_eq!(total, 1);
        assert_eq!(tracks[0].title, "100% Pure");
    }

    #[test]
    fn sorting_and_paging_are_stable() {
        let storage = storage();
        for (index, title) in ["Delta", "Alpha", "Charlie", "Bravo"].iter().enumerate() {
            insert(
                &storage,
                &input(&format!("{index}.flac"), title, Some("Nova Lane"), None),
                index as i64,
            );
        }

        let query = TrackQuery {
            sort_by: Some(TrackSortField::Title),
            direction: Some(SortDirection::Desc),
            limit: Some(2),
            offset: Some(1),
            ..TrackQuery::default()
        };
        let (page, total) = list_tracks(storage.connection(), &query).expect("list");

        assert_eq!(total, 4);
        assert_eq!(page.len(), 2);
        assert_eq!(page[0].title, "Charlie");
        assert_eq!(page[1].title, "Bravo");
    }

    #[test]
    fn albums_group_by_title_and_owner_including_unknowns() {
        let storage = storage();
        insert(
            &storage,
            &input("1.flac", "A", Some("Nova Lane"), Some("Night Signals")),
            1,
        );
        insert(
            &storage,
            &input("2.flac", "B", Some("Nova Lane"), Some("Night Signals")),
            2,
        );
        insert(&storage, &input("3.flac", "C", Some("Nova Lane"), None), 3);

        let albums = list_albums(storage.connection(), None, 50).expect("albums");

        assert_eq!(albums.len(), 2);
        let night = albums
            .iter()
            .find(|album| album.title.as_deref() == Some("Night Signals"))
            .expect("album present");
        assert_eq!(night.track_count, 2);
        assert_eq!(night.artist_name.as_deref(), Some("Nova Lane"));
        assert!(albums.iter().any(|album| album.title.is_none()));
    }

    #[test]
    fn album_search_filters_results() {
        let storage = storage();
        insert(
            &storage,
            &input("1.flac", "A", Some("Nova Lane"), Some("Night Signals")),
            1,
        );
        insert(
            &storage,
            &input("2.flac", "B", Some("Other"), Some("Daylight")),
            2,
        );

        let albums = list_albums(storage.connection(), Some("night"), 50).expect("albums");

        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].title.as_deref(), Some("Night Signals"));
    }

    #[test]
    fn artists_group_tracks_and_count_albums() {
        let storage = storage();
        insert(
            &storage,
            &input("1.flac", "A", Some("Nova Lane"), Some("Night Signals")),
            1,
        );
        insert(
            &storage,
            &input("2.flac", "B", Some("Nova Lane"), Some("Daylight")),
            2,
        );
        insert(&storage, &input("3.flac", "C", None, None), 3);

        let artists = list_artists(storage.connection(), None, 50).expect("artists");

        assert_eq!(artists.len(), 2);
        let nova = artists
            .iter()
            .find(|artist| artist.name.as_deref() == Some("Nova Lane"))
            .expect("artist present");
        assert_eq!(nova.track_count, 2);
        assert_eq!(nova.album_count, 2);
        assert!(artists.iter().any(|artist| artist.name.is_none()));
    }

    #[test]
    fn folders_are_listed_with_their_track_counts() {
        let storage = storage();
        upsert_folder(storage.connection(), "/music/albums", 100).expect("add folder");
        upsert_folder(storage.connection(), "/music/singles", 100).expect("add folder");

        let mut album_track = input("albums/1.flac", "A", Some("Nova Lane"), None);
        album_track.file_path = "/music/albums/1.flac".to_owned();
        insert(&storage, &album_track, 1);
        let mut single_track = input("singles/2.flac", "B", Some("Nova Lane"), None);
        single_track.file_path = "/music/singles/deep/2.flac".to_owned();
        insert(&storage, &single_track, 2);

        let folders = list_folders(storage.connection()).expect("folders");

        assert_eq!(folders.len(), 2);
        assert_eq!(folders[0].path, "/music/albums");
        assert_eq!(folders[0].track_count, 1);
        assert_eq!(folders[1].track_count, 1);
        assert_eq!(folders[0].last_scanned_at, None);
        assert!(!folders[0].is_missing);
    }

    #[test]
    fn paths_that_only_share_a_prefix_are_not_counted_as_inside_a_folder() {
        let storage = storage();
        upsert_folder(storage.connection(), "/music/rock", 1).expect("add folder");
        let mut sibling = input("rockabilly.flac", "A", Some("Nova Lane"), None);
        sibling.file_path = "/music/rockabilly.flac".to_owned();
        insert(&storage, &sibling, 1);

        let folders = list_folders(storage.connection()).expect("folders");

        assert_eq!(folders[0].track_count, 0);
    }

    #[test]
    fn rescanning_marks_unseen_files_in_that_folder_only() {
        let storage = storage();
        let mut inside = input("one.flac", "A", Some("Nova Lane"), None);
        inside.file_path = "/music/library/one.flac".to_owned();
        let inside_id = insert(&storage, &inside, 1);
        let mut outside = input("two.flac", "B", Some("Nova Lane"), None);
        outside.file_path = "/other/two.flac".to_owned();
        let outside_id = insert(&storage, &outside, 1);

        let missing =
            mark_missing_in_folder(storage.connection(), "/music/library", &HashSet::new(), 99)
                .expect("mark missing");

        assert_eq!(missing.len(), 1);
        assert!(
            track_by_id(storage.connection(), &inside_id)
                .expect("query")
                .expect("track")
                .is_missing
        );
        assert!(
            !track_by_id(storage.connection(), &outside_id)
                .expect("query")
                .expect("track")
                .is_missing
        );
    }

    #[test]
    fn artwork_references_are_counted_before_deletion() {
        let storage = storage();
        let mut track = input("one.flac", "A", Some("Nova Lane"), None);
        track.artwork_path = Some("abc.png".to_owned());
        track.artwork_mime = Some("image/png".to_owned());
        let id = insert(&storage, &track, 1);

        assert_eq!(
            artwork_reference_count(storage.connection(), "abc.png").expect("count"),
            1
        );
        assert_eq!(
            artwork_path_for_track(storage.connection(), &id)
                .expect("path")
                .as_deref(),
            Some("abc.png")
        );
        assert_eq!(
            artwork_reference_count(storage.connection(), "other.png").expect("count"),
            0
        );
    }
}

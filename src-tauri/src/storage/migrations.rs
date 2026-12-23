//! Forward-only schema migrations.
//!
//! The applied version lives in SQLite's `PRAGMA user_version`, so the database
//! file is self-describing and no bookkeeping table is required. Each migration
//! runs inside a transaction: a failure leaves the database at its previous
//! version instead of half-migrated.

use rusqlite::Connection;

use super::StorageError;

pub struct Migration {
    pub version: i64,
    /// Human-readable name, surfaced in diagnostics once migration logging lands.
    #[allow(dead_code)]
    pub name: &'static str,
    pub sql: &'static str,
}

pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "initial",
        sql: include_str!("../../migrations/0001_initial.sql"),
    },
    Migration {
        version: 2,
        name: "library_metadata",
        sql: include_str!("../../migrations/0002_library_metadata.sql"),
    },
];

pub fn latest_version() -> i64 {
    MIGRATIONS.last().map_or(0, |migration| migration.version)
}

pub fn current_version(conn: &Connection) -> Result<i64, StorageError> {
    let version = conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))?;
    Ok(version)
}

/// Applies every pending migration and returns the resulting schema version.
pub fn apply(conn: &Connection) -> Result<i64, StorageError> {
    let mut version = current_version(conn)?;
    let latest = latest_version();

    if version > latest {
        return Err(StorageError::UnsupportedSchema {
            found: version,
            supported: latest,
        });
    }

    let pending: Vec<&Migration> = MIGRATIONS
        .iter()
        .filter(|migration| migration.version > version)
        .collect();

    for migration in pending {
        let transaction = conn.unchecked_transaction()?;
        transaction.execute_batch(migration.sql)?;
        transaction.pragma_update(None, "user_version", migration.version)?;
        transaction.commit()?;
        version = migration.version;
    }

    Ok(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory_connection() -> Connection {
        let conn = Connection::open_in_memory().expect("open in-memory database");
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign keys");
        conn
    }

    #[test]
    fn migration_versions_are_positive_and_strictly_increasing() {
        let mut previous = 0;
        for migration in MIGRATIONS {
            assert!(
                migration.version > previous,
                "migration versions must increase"
            );
            assert!(!migration.name.is_empty(), "every migration needs a name");
            assert!(
                !migration.sql.trim().is_empty(),
                "every migration needs SQL"
            );
            previous = migration.version;
        }
    }

    #[test]
    fn fresh_database_is_migrated_to_latest() {
        let conn = memory_connection();

        let version = apply(&conn).expect("apply migrations");

        assert_eq!(version, latest_version());
        assert_eq!(
            current_version(&conn).expect("read version"),
            latest_version()
        );
    }

    #[test]
    fn applying_twice_is_a_no_op() {
        let conn = memory_connection();

        apply(&conn).expect("first apply");
        let version = apply(&conn).expect("second apply");

        assert_eq!(version, latest_version());
    }

    #[test]
    fn initial_schema_creates_expected_tables() {
        let conn = memory_connection();
        apply(&conn).expect("apply migrations");

        let mut statement = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .expect("prepare query");
        let tables: Vec<String> = statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("query tables")
            .collect::<Result<Vec<_>, _>>()
            .expect("collect tables");

        for expected in [
            "tracks",
            "playlists",
            "playlist_tracks",
            "downloads",
            "preferences",
            "library_folders",
        ] {
            assert!(
                tables.iter().any(|table| table == expected),
                "missing table: {expected}"
            );
        }
    }

    #[test]
    fn foreign_keys_are_enforced() {
        let conn = memory_connection();
        apply(&conn).expect("apply migrations");

        let result = conn.execute(
            "INSERT INTO playlist_tracks (playlist_id, track_id, position, added_at) VALUES ('missing', 'missing', 0, 0)",
            [],
        );

        assert!(result.is_err(), "orphan playlist entries must be rejected");
    }

    #[test]
    fn custom_artwork_requires_a_path() {
        let conn = memory_connection();
        apply(&conn).expect("apply migrations");

        let result = conn.execute(
            "INSERT INTO playlists (id, name, artwork_kind, created_at, updated_at) VALUES ('p1', 'Mix', 'custom', 0, 0)",
            [],
        );

        assert!(
            result.is_err(),
            "custom artwork without a path must be rejected"
        );
    }

    #[test]
    fn upgrading_from_version_one_preserves_existing_rows() {
        let conn = memory_connection();
        let first = &MIGRATIONS[0];
        conn.execute_batch(first.sql).expect("apply version 1 only");
        conn.pragma_update(None, "user_version", first.version)
            .expect("mark version 1");
        conn.execute(
            "INSERT INTO tracks (id, title, artist_name, duration_ms, file_path, added_at)
             VALUES ('t1', 'Old Track', 'Old Artist', 1000, '/music/old.mp3', 5)",
            [],
        )
        .expect("insert a version 1 row");

        let version = apply(&conn).expect("upgrade to latest");

        assert_eq!(version, latest_version());
        let (title, album_artist, missing_since): (String, Option<String>, Option<i64>) = conn
            .query_row(
                "SELECT title, album_artist, missing_since FROM tracks WHERE id = 't1'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .expect("row survives the upgrade");
        assert_eq!(title, "Old Track");
        assert_eq!(album_artist, None);
        assert_eq!(missing_since, None);

        conn.execute(
            "UPDATE tracks SET album_artist = 'New Artist', missing_since = 1 WHERE id = 't1'",
            [],
        )
        .expect("new columns are writable");
    }

    #[test]
    fn databases_from_a_newer_schema_are_rejected() {
        let conn = memory_connection();
        apply(&conn).expect("apply migrations");
        conn.pragma_update(None, "user_version", latest_version() + 1)
            .expect("simulate newer schema");

        let error = apply(&conn).expect_err("newer schema must be rejected");

        assert!(matches!(error, StorageError::UnsupportedSchema { .. }));
    }
}

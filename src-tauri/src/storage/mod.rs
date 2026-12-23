//! SQLite storage owned by the Rust core.
//!
//! The frontend never opens the database file. It asks for health information
//! through the `runtime_info` command and otherwise uses narrow library commands.
//! Artwork lives in a managed directory next to the database; the database only
//! stores the file name, never an image blob.

pub mod library_repo;
mod migrations;

use std::fmt;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

#[cfg(test)]
pub use migrations::latest_version;

#[derive(Debug)]
pub enum StorageError {
    Sqlite(rusqlite::Error),
    Io(std::io::Error),
    UnsupportedSchema { found: i64, supported: i64 },
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageError::Sqlite(error) => write!(formatter, "database error: {error}"),
            StorageError::Io(error) => write!(formatter, "file system error: {error}"),
            StorageError::UnsupportedSchema { found, supported } => write!(
                formatter,
                "database schema v{found} is newer than this build supports (v{supported})"
            ),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<rusqlite::Error> for StorageError {
    fn from(error: rusqlite::Error) -> Self {
        StorageError::Sqlite(error)
    }
}

impl From<std::io::Error> for StorageError {
    fn from(error: std::io::Error) -> Self {
        StorageError::Io(error)
    }
}

pub struct Storage {
    conn: Connection,
    path: PathBuf,
    artwork_dir: PathBuf,
    schema_version: i64,
}

/// Directory name for managed artwork, created next to the database file.
const ARTWORK_DIR_NAME: &str = "artwork";

impl Storage {
    /// Opens (or creates) the database file and brings the schema up to date.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, StorageError> {
        let path = path.into();

        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        let conn = Connection::open(&path)?;
        Self::prepare(conn, path)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        Self::prepare(conn, PathBuf::from(":memory:"))
    }

    /// Opens an in-memory database that still keeps artwork in `artwork_dir`.
    #[cfg(test)]
    pub fn open_in_memory_with_artwork(
        artwork_dir: impl Into<PathBuf>,
    ) -> Result<Self, StorageError> {
        let mut storage = Self::prepare(Connection::open_in_memory()?, PathBuf::from(":memory:"))?;
        storage.artwork_dir = artwork_dir.into();
        std::fs::create_dir_all(&storage.artwork_dir)?;
        Ok(storage)
    }

    fn prepare(conn: Connection, path: PathBuf) -> Result<Self, StorageError> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             PRAGMA synchronous = NORMAL;",
        )?;

        let schema_version = migrations::apply(&conn)?;

        let artwork_dir = match path.parent() {
            Some(parent) => parent.join(ARTWORK_DIR_NAME),
            None => PathBuf::from(ARTWORK_DIR_NAME),
        };
        if path != Path::new(":memory:") {
            std::fs::create_dir_all(&artwork_dir)?;
        }

        Ok(Self {
            conn,
            path,
            artwork_dir,
            schema_version,
        })
    }

    pub fn schema_version(&self) -> i64 {
        self.schema_version
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Managed artwork directory. Files in here are referenced by name from
    /// `tracks.artwork_path`.
    pub fn artwork_dir(&self) -> &Path {
        &self.artwork_dir
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_memory_storage_reports_latest_schema() {
        let storage = Storage::open_in_memory().expect("open storage");

        assert_eq!(storage.schema_version(), latest_version());
        assert_eq!(storage.path(), Path::new(":memory:"));
    }

    #[test]
    fn opening_a_file_creates_missing_directories() {
        let directory =
            std::env::temp_dir().join(format!("sono-storage-test-{}", std::process::id()));
        let path = directory.join("nested").join("sono.sqlite3");

        let storage = Storage::open(&path).expect("open file storage");
        assert_eq!(storage.schema_version(), latest_version());
        assert!(path.exists(), "database file should exist");

        drop(storage);
        std::fs::remove_dir_all(&directory).expect("clean up test directory");
    }

    #[test]
    fn reopening_a_database_keeps_its_schema_version() {
        let directory =
            std::env::temp_dir().join(format!("sono-reopen-test-{}", std::process::id()));
        let path = directory.join("sono.sqlite3");

        let first = Storage::open(&path).expect("first open");
        assert_eq!(first.schema_version(), latest_version());
        drop(first);

        let second = Storage::open(&path).expect("second open");
        assert_eq!(second.schema_version(), latest_version());

        drop(second);
        std::fs::remove_dir_all(&directory).expect("clean up test directory");
    }
}

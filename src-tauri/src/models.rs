//! Data transfer objects shared by the library commands.
//!
//! Field names are camelCase on the wire to match the TypeScript contracts in
//! `src/library`. Optional fields are `null` when the file genuinely lacks the
//! information — the UI decides how to describe that, and never guesses a value.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: String,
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
    pub artwork_mime: Option<String>,
    pub has_artwork: bool,
    pub is_missing: bool,
    pub added_at: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TrackPage {
    pub tracks: Vec<Track>,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Album {
    pub title: Option<String>,
    pub artist_name: Option<String>,
    pub track_count: i64,
    pub year: Option<i64>,
    pub artwork_track_id: Option<String>,
    pub has_artwork: bool,
    pub artwork_mime: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Artist {
    pub name: Option<String>,
    pub track_count: i64,
    pub album_count: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFolder {
    pub path: String,
    pub added_at: i64,
    pub last_scanned_at: Option<i64>,
    pub is_missing: bool,
    pub track_count: i64,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TrackSortField {
    Title,
    Artist,
    Album,
    AddedAt,
    Duration,
}

impl TrackSortField {
    /// Fixed column mapping: sort fields never reach SQL as raw text.
    pub fn order_by(self) -> &'static str {
        match self {
            TrackSortField::Title => "title COLLATE NOCASE",
            TrackSortField::Artist => "artist_name COLLATE NOCASE",
            TrackSortField::Album => "album_title COLLATE NOCASE",
            TrackSortField::AddedAt => "added_at",
            TrackSortField::Duration => "duration_ms",
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SortDirection {
    Asc,
    Desc,
}

impl SortDirection {
    pub fn as_sql(self) -> &'static str {
        match self {
            SortDirection::Asc => "ASC",
            SortDirection::Desc => "DESC",
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackQuery {
    pub search: Option<String>,
    pub sort_by: Option<TrackSortField>,
    pub direction: Option<SortDirection>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

pub const DEFAULT_PAGE_SIZE: u32 = 200;
pub const MAX_PAGE_SIZE: u32 = 500;

impl TrackQuery {
    pub fn page_size(&self) -> u32 {
        self.limit
            .unwrap_or(DEFAULT_PAGE_SIZE)
            .clamp(1, MAX_PAGE_SIZE)
    }

    pub fn offset(&self) -> u32 {
        self.offset.unwrap_or(0)
    }

    pub fn order_by(&self) -> &'static str {
        self.sort_by.unwrap_or(TrackSortField::Title).order_by()
    }

    pub fn direction(&self) -> &'static str {
        self.direction.unwrap_or(SortDirection::Asc).as_sql()
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub search: Option<String>,
    pub limit: Option<u32>,
}

impl SearchQuery {
    pub fn limit(&self) -> u32 {
        self.limit.unwrap_or(MAX_PAGE_SIZE).clamp(1, MAX_PAGE_SIZE)
    }
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ImportPhase {
    Scanning,
    Importing,
    Finishing,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportProgress {
    pub phase: ImportPhase,
    pub processed: u32,
    pub total: u32,
    pub imported: u32,
    pub updated: u32,
    pub skipped: u32,
    pub failed: u32,
    pub current_file: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportFailure {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub discovered: u32,
    pub imported: u32,
    pub updated: u32,
    pub skipped: u32,
    pub failed: u32,
    /// Files seen in a scanned folder that SONO does not import (photos, cues…).
    pub ignored: u32,
    pub cancelled: bool,
    /// Folders whose traversal failed or was interrupted. Their missing-file
    /// markers were left untouched, so the count tells the user why some tracks
    /// may not have been reconciled.
    pub incomplete_scans: u32,
    /// Bounded list of failures; `failed` carries the true total.
    pub failures: Vec<ImportFailure>,
}

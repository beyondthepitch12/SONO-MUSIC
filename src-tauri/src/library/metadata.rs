//! Audio metadata extraction.
//!
//! `lofty` reads every format SONO supports. Nothing here writes to the user's
//! files: tags are only ever read, and a value that cannot be trusted is reported
//! as missing instead of being guessed.

use std::path::Path;

use lofty::file::{AudioFile, FileType, TaggedFile, TaggedFileExt};
use lofty::picture::PictureType;
use lofty::tag::{Accessor, ItemKey};

/// Extensions SONO offers to import. Everything listed here is a container
/// `lofty` parses (see `lofty`'s SUPPORTED_FORMATS for the tag formats used).
pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "wav", "aif", "aiff", "m4a", "mp4", "aac", "ogg", "oga", "opus", "ape", "wv",
    "mpc", "spx",
];

/// Longest accepted tag string. Broken or hostile tags can be megabytes long.
const MAX_TEXT_LENGTH: usize = 512;

/// Embedded artwork above this size is ignored rather than copied.
pub const MAX_ARTWORK_BYTES: usize = 10 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbeddedArtwork {
    pub bytes: Vec<u8>,
    /// MIME type detected from the image bytes, never from the tag.
    pub mime: &'static str,
    pub extension: &'static str,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawMetadata {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub duration_ms: Option<i64>,
    pub track_number: Option<i64>,
    pub disc_number: Option<i64>,
    pub genre: Option<String>,
    pub release_year: Option<i64>,
    pub bitrate_kbps: Option<i64>,
    pub sample_rate_hz: Option<i64>,
    pub format: Option<String>,
    pub artwork: Option<EmbeddedArtwork>,
}

#[derive(Debug)]
pub enum MetadataError {
    /// The container could not be parsed (corrupt, truncated, not really audio).
    Unreadable(String),
    /// The file extension is not one SONO imports.
    UnsupportedFormat,
}

impl std::fmt::Display for MetadataError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MetadataError::Unreadable(message) => write!(formatter, "{message}"),
            MetadataError::UnsupportedFormat => write!(formatter, "unsupported audio format"),
        }
    }
}

pub fn extension_of(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_ascii_lowercase())
}

pub fn is_supported_path(path: &Path) -> bool {
    extension_of(path).is_some_and(|extension| SUPPORTED_EXTENSIONS.contains(&extension.as_str()))
}

/// Trims, rejects control characters, and caps the length of tag text.
fn clean(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }

    let filtered: String = value
        .chars()
        .filter(|character| !character.is_control() || *character == '\t')
        .take(MAX_TEXT_LENGTH)
        .collect();
    let filtered = filtered.trim();

    if filtered.is_empty() {
        None
    } else {
        Some(filtered.to_owned())
    }
}

/// Track and disc numbers are 1-based in practice; a 0 carries no information.
fn positive(value: Option<u32>) -> Option<i64> {
    value.filter(|number| *number > 0).map(i64::from)
}

fn plausible_year(value: Option<u32>) -> Option<i64> {
    value
        .filter(|year| (1000..=2999).contains(year))
        .map(i64::from)
}

fn display_format(path: &Path, file_type: FileType) -> Option<String> {
    if let Some(extension) = extension_of(path) {
        return Some(extension.to_ascii_uppercase());
    }

    match file_type {
        FileType::Mpeg => Some("MP3".to_owned()),
        FileType::Flac => Some("FLAC".to_owned()),
        FileType::Mp4 => Some("M4A".to_owned()),
        FileType::Aac => Some("AAC".to_owned()),
        FileType::Vorbis => Some("OGG".to_owned()),
        FileType::Opus => Some("OPUS".to_owned()),
        FileType::Wav => Some("WAV".to_owned()),
        FileType::Aiff => Some("AIFF".to_owned()),
        FileType::Ape => Some("APE".to_owned()),
        FileType::WavPack => Some("WV".to_owned()),
        FileType::Mpc => Some("MPC".to_owned()),
        FileType::Speex => Some("SPX".to_owned()),
        FileType::Custom(_) => None,
        _ => None,
    }
}

/// Identifies an image from its magic bytes so a mislabelled tag cannot hand the
/// webview a payload of the wrong type.
pub fn detect_image(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    match bytes {
        [0xFF, 0xD8, 0xFF, ..] => Some(("image/jpeg", "jpg")),
        [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, ..] => Some(("image/png", "png")),
        [b'G', b'I', b'F', b'8', ..] => Some(("image/gif", "gif")),
        [b'B', b'M', ..] => Some(("image/bmp", "bmp")),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => {
            Some(("image/webp", "webp"))
        }
        _ => None,
    }
}

fn select_artwork(file: &TaggedFile) -> Option<EmbeddedArtwork> {
    let tag = file.first_tag()?;
    let pictures = tag.pictures();

    let picture = pictures
        .iter()
        .find(|picture| picture.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures.first())?;

    let bytes = picture.data();
    if bytes.is_empty() || bytes.len() > MAX_ARTWORK_BYTES {
        return None;
    }

    let (mime, extension) = detect_image(bytes)?;
    Some(EmbeddedArtwork {
        bytes: bytes.to_vec(),
        mime,
        extension,
    })
}

pub fn read_metadata(path: &Path) -> Result<RawMetadata, MetadataError> {
    if !is_supported_path(path) {
        return Err(MetadataError::UnsupportedFormat);
    }

    let file = lofty::read_from_path(path)
        .map_err(|error| MetadataError::Unreadable(error.to_string()))?;

    let properties = file.properties();
    let duration_ms = {
        let millis = properties.duration().as_millis();
        (millis > 0).then(|| i64::try_from(millis).unwrap_or(i64::MAX))
    };
    let bitrate_kbps = properties
        .audio_bitrate()
        .or_else(|| properties.overall_bitrate())
        .filter(|bitrate| *bitrate > 0)
        .map(i64::from);
    let sample_rate_hz = properties
        .sample_rate()
        .filter(|rate| *rate > 0)
        .map(i64::from);

    let mut metadata = RawMetadata {
        duration_ms,
        bitrate_kbps,
        sample_rate_hz,
        format: display_format(path, file.file_type()),
        artwork: select_artwork(&file),
        ..RawMetadata::default()
    };

    if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
        metadata.title = clean(tag.title().as_deref());
        metadata.artist = clean(tag.artist().as_deref());
        metadata.album = clean(tag.album().as_deref());
        metadata.album_artist = clean(tag.get_string(&ItemKey::AlbumArtist));
        metadata.genre = clean(tag.genre().as_deref());
        metadata.track_number = positive(tag.track());
        metadata.disc_number = positive(tag.disk());
        metadata.release_year = plausible_year(tag.year());
    }

    Ok(metadata)
}

/// Title shown when a file has no title tag: the file name without extension.
pub fn fallback_title(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .map(|stem| clean(Some(stem)).unwrap_or_else(|| stem.to_owned()))
        .unwrap_or_else(|| "Untitled".to_owned())
}

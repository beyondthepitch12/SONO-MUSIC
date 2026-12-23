//! Managed artwork files.
//!
//! Embedded pictures are written once, named by the SHA-256 of their bytes, into
//! the artwork directory next to the database. `tracks.artwork_path` holds that
//! file name, so the same cover shared by an album is stored a single time.

use std::io::Write;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::metadata::EmbeddedArtwork;

/// Writes `artwork` into `directory` and returns the file name to store in SQLite.
pub fn store(directory: &Path, artwork: &EmbeddedArtwork) -> std::io::Result<String> {
    let digest = Sha256::digest(&artwork.bytes);
    let hash = to_hex(&digest);
    let file_name = format!("{}.{}", &hash[..32], artwork.extension);
    let target = directory.join(&file_name);

    if target.exists() {
        return Ok(file_name);
    }

    std::fs::create_dir_all(directory)?;

    // Write to a temporary file first so a crash never leaves a half-written
    // image behind for the UI to load.
    let temporary = directory.join(format!("{file_name}.tmp"));
    {
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(&artwork.bytes)?;
        file.sync_all()?;
    }
    std::fs::rename(&temporary, &target)?;

    Ok(file_name)
}

/// Deletes an artwork file that no track references any more.
pub fn remove(directory: &Path, file_name: &str) -> std::io::Result<()> {
    let Some(target) = resolve(directory, file_name) else {
        return Ok(());
    };

    match std::fs::remove_file(target) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Resolves a stored file name to a path inside `directory`, rejecting traversal.
pub fn resolve(directory: &Path, file_name: &str) -> Option<PathBuf> {
    let candidate = Path::new(file_name);
    if candidate.components().count() != 1 || candidate.file_name().is_none() {
        return None;
    }
    Some(directory.join(candidate))
}

fn to_hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push_str(&format!("{byte:02x}"));
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn artwork(bytes: &[u8]) -> EmbeddedArtwork {
        EmbeddedArtwork {
            bytes: bytes.to_vec(),
            mime: "image/png",
            extension: "png",
        }
    }

    #[test]
    fn storing_the_same_image_twice_reuses_the_file() {
        let directory = std::env::temp_dir().join(format!("sono-artwork-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("create temp dir");

        let first = store(&directory, &artwork(b"\x89PNG\r\n\x1a\nfake")).expect("store");
        let second = store(&directory, &artwork(b"\x89PNG\r\n\x1a\nfake")).expect("store again");

        assert_eq!(first, second);
        assert!(directory.join(&first).exists());
        assert!(Path::new(&first)
            .extension()
            .is_some_and(|ext| ext == "png"));

        std::fs::remove_dir_all(&directory).expect("clean up");
    }

    #[test]
    fn resolve_rejects_paths_outside_the_directory() {
        let directory = Path::new("/tmp/sono-artwork");
        assert!(resolve(directory, "../secret.png").is_none());
        assert!(resolve(directory, "nested/secret.png").is_none());
        assert_eq!(
            resolve(directory, "abc.png"),
            Some(directory.join("abc.png"))
        );
    }

    #[test]
    fn remove_ignores_missing_files_and_traversal() {
        let directory =
            std::env::temp_dir().join(format!("sono-artwork-rm-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("create temp dir");

        assert!(remove(&directory, "missing.png").is_ok());
        assert!(remove(&directory, "../../etc/passwd").is_ok());

        std::fs::remove_dir_all(&directory).expect("clean up");
    }
}

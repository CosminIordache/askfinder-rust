use crate::error::{Error, Result};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const SUPPORTED_EXTENSIONS: &[&str] = &["pdf"];

#[derive(Debug, Default)]
pub struct ScanResult {
    pub files: Vec<PathBuf>,
    pub skipped: Vec<Skipped>,
}

#[derive(Debug)]
pub struct Skipped {
    pub path: PathBuf,
    pub reason: String,
}

/// Collects the supported files under `path`; unreadable entries go to `skipped`.
pub fn scan(path: &Path) -> Result<ScanResult> {
    if !path.exists() {
        return Err(Error::NotFound(path.to_path_buf()));
    }

    let path = path.canonicalize()?;

    if path.is_file() {
        if !is_supported(&path) {
            return Err(Error::UnsupportedFile(path));
        }
        return Ok(match path.to_str() {
            Some(_) => ScanResult {
                files: vec![path],
                skipped: vec![],
            },
            None => ScanResult {
                files: vec![],
                skipped: vec![not_utf8(path)],
            },
        });
    }

    let mut result = ScanResult::default();
    for entry in WalkDir::new(&path).follow_links(true) {
        match entry {
            Ok(entry) => {
                if entry.file_type().is_file() && is_supported(entry.path()) {
                    if entry.path().to_str().is_some() {
                        result.files.push(entry.path().to_path_buf());
                    } else {
                        result.skipped.push(not_utf8(entry.path().to_path_buf()));
                    }
                }
            }
            Err(err) => {
                result.skipped.push(Skipped {
                    path: err.path().map(Path::to_path_buf).unwrap_or_default(),
                    reason: err
                        .io_error()
                        .map(|io| io.to_string())
                        .unwrap_or_else(|| err.to_string()),
                });
            }
        }
    }

    Ok(result)
}

/// Marks a file whose path is not valid UTF-8 as skipped, since it cannot be stored or searched.
fn not_utf8(path: PathBuf) -> Skipped {
    Skipped {
        path,
        reason: "path is not valid UTF-8, so it cannot be indexed".to_string(),
    }
}

/// Returns true if the file extension is listed in `SUPPORTED_EXTENSIONS`.
fn is_supported(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            SUPPORTED_EXTENSIONS
                .iter()
                .any(|supported| ext.eq_ignore_ascii_case(supported))
        })
}

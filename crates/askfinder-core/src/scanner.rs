use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use crate::error::{Error, Result};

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

pub fn scan(path: &Path) -> Result<ScanResult> {
    if !path.exists() {
        return Err(Error::NotFound(path.to_path_buf()));
    }

    let path = path.canonicalize()?;

    if path.is_file() {
        return if is_supported(&path) {
            Ok(ScanResult { files: vec![path], skipped: vec![] })
        } else {
            Err(Error::UnsupportedFile(path))
        };
    }

    let mut result = ScanResult::default();
    for entry in WalkDir::new(&path).follow_links(true) {
        match entry {
            Ok(entry) => {
                if entry.file_type().is_file() && is_supported(entry.path()) {
                    result.files.push(entry.path().to_path_buf());
                }
            }
            Err(err) => {
                result.skipped.push(Skipped {
                    path: err.path().map(Path::to_path_buf).unwrap_or_default(),
                    // Prefer the system error ("Permission denied") over WalkDir's generic text.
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

fn is_supported(path: &Path) -> bool{
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            SUPPORTED_EXTENSIONS
                .iter()
                .any(|supported| ext.eq_ignore_ascii_case(supported))
        })
}

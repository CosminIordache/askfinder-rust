use std::path::Path;

use anyhow::{Context, Result, bail};
use askfinder_core::{Database, Index, open_or_create, scan, sync_folder};

/// Syncs a folder with the index and saves it in the database.
pub fn run(path: &Path, data_dir: &Path) -> Result<()> {
    let folder = path
        .canonicalize()
        .with_context(|| format!("Folder does not exist: {}", path.display()))?;
    if !folder.is_dir() {
        bail!("{} is not a folder", folder.display());
    }

    let index = open_index(data_dir)?;
    index_folder(&index, &folder)?;

    let db = Database::open(&data_dir.join("askfinder.db"))?;
    if db.add_folder(&folder)? {
        println!("Folder added: {}", folder.display());
    }
    Ok(())
}

/// Opens the index. If it was rebuilt because of a schema change, re-indexes every saved folder.
pub fn open_index(data_dir: &Path) -> Result<Index> {
    let (index, rebuilt) = open_or_create(&data_dir.join("index"))?;

    if rebuilt {
        println!("Index format was outdated: rebuilding it from the saved folders");
        let db = Database::open(&data_dir.join("askfinder.db"))?;
        for folder in db.folders()? {
            if let Err(err) = index_folder(&index, &folder) {
                eprintln!("Warning: could not index {} ({err})", folder.display());
            }
        }
    }

    Ok(index)
}

/// Syncs the index of one folder with the disk and prints a summary plus any warnings.
pub fn index_folder(index: &Index, folder: &Path) -> Result<()> {
    let scanned = scan(folder)?;

    for skipped in &scanned.skipped {
        eprintln!(
            "Warning: could not read {} ({})",
            skipped.path.display(),
            skipped.reason
        );
    }

    let report = sync_folder(index, folder, &scanned)?;
    println!(
        "{}: {} added, {} removed, {} kept (unreadable)",
        folder.display(),
        report.added,
        report.removed,
        report.kept
    );
    for duplicate in &report.duplicates {
        eprintln!(
            "Warning: {} shares its name with another indexed file",
            duplicate.display()
        );
    }
    Ok(())
}

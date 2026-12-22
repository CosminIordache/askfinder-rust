use std::path::Path;

use anyhow::{Context, Result, bail};
use askfinder_core::{Database, Index, index_files, open_or_create, scan};

pub fn run(path: &Path, data_dir: &Path) -> Result<()> {
    let folder = path
        .canonicalize()
        .with_context(|| format!("Folder does not exist: {}", path.display()))?;
    if !folder.is_dir() {
        bail!("{} is not a folder", folder.display());
    }

    let db = Database::open(&data_dir.join("askfinder.db"))?;
    if db.add_folder(&folder)? {
        println!("Folder added: {}", folder.display());
    }

    let index = open_index(data_dir)?;
    index_folder(&index, &folder)
}

/// Opens the index. If it had to be rebuilt because of a schema change,
/// every saved folder is indexed again.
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

/// Indexes the files of one folder, replacing what was indexed for it before.
pub fn index_folder(index: &Index, folder: &Path) -> Result<()> {
    let scanned = scan(folder)?;

    for skipped in &scanned.skipped {
        eprintln!(
            "Warning: could not read {} ({})",
            skipped.path.display(),
            skipped.reason
        );
    }

    let count = index_files(index, folder, &scanned.files)?;
    println!("{count} files indexed in {}", folder.display());
    if !scanned.skipped.is_empty() {
        println!("Paths without access: {} (see warnings above)", scanned.skipped.len());
    }
    Ok(())
}

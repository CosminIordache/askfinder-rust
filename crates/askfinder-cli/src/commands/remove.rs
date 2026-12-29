use std::path::Path;

use anyhow::Result;
use askfinder_core::{Database, delete_folder};

use super::index::open_index;

/// Removes a folder from the database and deletes its files from the index.
pub fn run(path: &Path, data_dir: &Path) -> Result<()> {
    let folder = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());

    let db = Database::open(&data_dir.join("askfinder.db"))?;
    if !db.remove_folder(&folder)? {
        println!("Folder is not in the list: {}", folder.display());
        return Ok(());
    }

    let index = open_index(data_dir)?;
    let deleted = delete_folder(&index, &folder)?;
    println!(
        "Folder removed: {} ({deleted} files deleted from the index)",
        folder.display()
    );
    Ok(())
}

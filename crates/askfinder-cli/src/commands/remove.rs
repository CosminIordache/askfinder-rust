use std::path::Path;

use anyhow::Result;
use askfinder_core::{Database, delete_folder};

use super::index::open_index;

pub fn run(path: &Path, data_dir: &Path) -> Result<()> {
    // If the folder no longer exists on disk, use the path as given so it can still be removed.
    let folder = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());

    let db = Database::open(&data_dir.join("askfinder.db"))?;
    if !db.remove_folder(&folder)? {
        println!("Folder is not in the list: {}", folder.display());
        return Ok(());
    }

    let index = open_index(data_dir)?;
    let deleted = delete_folder(&index, &folder)?;
    println!("Folder removed: {} ({deleted} files deleted from the index)", folder.display());
    Ok(())
}

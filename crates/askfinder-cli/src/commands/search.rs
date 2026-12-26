use std::path::Path;

use anyhow::Result;
use askfinder_core::search;

use super::index::open_index;

/// Searches the index and prints one result per line: name and path.
pub fn run(query: &str, limit: usize, data_dir: &Path) -> Result<()> {
    let index = open_index(data_dir)?;
    let hits = search(&index, query, limit)?;

    if hits.is_empty() {
        println!("No results for '{query}'");
        return Ok(());
    }

    for hit in hits {
        println!("{}\t{}", hit.name, hit.path.display());
    }
    Ok(())
}

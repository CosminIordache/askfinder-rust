mod db;
mod error;
mod indexer;
mod scanner;
mod schema;
mod searcher;

pub use db::Database;
pub use error::{Error, Result};
pub use indexer::{delete_folder, index_files, open_or_create};
pub use scanner::{ScanResult, Skipped, scan};
pub use searcher::{Hit, search};
pub use tantivy::Index;

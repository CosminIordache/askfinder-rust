mod db;
mod error;
mod indexer;
mod scanner;
mod schema;
mod searcher;

pub use db::Database;
pub use error::{Error, Result};
pub use indexer::{SyncReport, delete_folder, open_or_create, sync_folder};
pub use scanner::{ScanResult, Skipped, scan};
pub use searcher::{Hit, search};
pub use tantivy::Index;

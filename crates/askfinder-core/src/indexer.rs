use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use tantivy::collector::{Count, DocSetCollector};
use tantivy::indexer::IndexWriterOptions;
use tantivy::query::{BooleanQuery, Occur, Query, TermQuery};
use tantivy::schema::IndexRecordOption;
use tantivy::schema::document::Value;
use tantivy::{Index, IndexWriter, Searcher, TantivyDocument, Term, doc};
use crate::error::Result;
use crate::scanner::ScanResult;
use crate::schema::{Fields, build_schema, fields_of, register_tokenizers};

/// What changed when a folder was synced with the index.
pub struct SyncReport {
    pub added: usize,
    pub removed: usize,
    /// Indexed files kept as they were because their folder could not be read.
    pub kept: usize,
    /// Added files whose name is also used by another file (warning only, they are still indexed).
    pub duplicates: Vec<PathBuf>,
}

/// Creates a writer for the index with default options. Changes stay invisible until commit.
fn new_writer(index: &Index) -> Result<IndexWriter> {
    Ok(index.writer_with_options(IndexWriterOptions::builder().build())?)
}

/// Opens the index in `dir`, or creates it. Returns true if an outdated index was deleted and recreated empty.
pub fn open_or_create(dir: &Path) -> Result<(Index, bool)> {
    std::fs::create_dir_all(dir)?;

    let (index, rebuilt) = if dir.join("meta.json").exists() {
        let index = Index::open_in_dir(dir)?;
        if fields_of(&index).is_ok() {
            (index, false)
        } else {
            drop(index);
            std::fs::remove_dir_all(dir)?;
            std::fs::create_dir_all(dir)?;
            (Index::create_in_dir(dir, build_schema())?, true)
        }
    } else {
        (Index::create_in_dir(dir, build_schema())?, false)
    };

    register_tokenizers(&index);
    Ok((index, rebuilt))
}

/// Returns true if another folder already has a file with exactly this name.
fn name_taken_elsewhere(searcher: &Searcher, fields: Fields, folder: &str, stem: &str) -> Result<bool> {
    let by_name = TermQuery::new(
        Term::from_field_text(fields.name, stem),
        IndexRecordOption::Basic,
    );
    let this_folder = TermQuery::new(
        Term::from_field_text(fields.folder, folder),
        IndexRecordOption::Basic,
    );
    let query = BooleanQuery::new(vec![
        (Occur::Must, Box::new(by_name) as Box<dyn Query>),
        (Occur::MustNot, Box::new(this_folder) as Box<dyn Query>),
    ]);

    Ok(searcher.search(&query, &Count)? > 0)
}

/// Makes the index of `folder` match the disk: adds new files, removes deleted ones,
/// and keeps the files under unreadable paths as they were.
pub fn sync_folder(index: &Index, folder: &Path, scanned: &ScanResult) -> Result<SyncReport> {
    let fields = fields_of(index)?;
    let folder_str = folder.to_string_lossy();
    // Read the index before this writer changes it.
    let reader = index.reader()?;
    let searcher = reader.searcher();
    let mut writer = new_writer(index)?;

    let on_disk: HashSet<&str> = scanned.files.iter().filter_map(|p| p.to_str()).collect();
    let unreadable: Vec<&Path> = scanned.skipped.iter().map(|s| s.path.as_path()).collect();
    // An unreadable entry with no path means we cannot tell what it covers, so nothing is removed.
    let unknown_error = unreadable.iter().any(|p| p.as_os_str().is_empty());

    let folder_query = TermQuery::new(
        Term::from_field_text(fields.folder, &folder_str),
        IndexRecordOption::Basic,
    );

    let mut report = SyncReport { added: 0, removed: 0, kept: 0, duplicates: Vec::new() };
    let mut already_indexed: HashSet<String> = HashSet::new();
    for address in searcher.search(&folder_query, &DocSetCollector)? {
        let document: TantivyDocument = searcher.doc(address)?;
        let Some(path) = document.get_first(fields.path).and_then(|v| v.as_str()) else {
            continue;
        };

        if on_disk.contains(path) {
            already_indexed.insert(path.to_string());
        } else if unknown_error || unreadable.iter().any(|dir| Path::new(path).starts_with(dir)) {
            report.kept += 1;
        } else {
            writer.delete_term(Term::from_field_text(fields.path, path));
            report.removed += 1;
        }
    }

    // Count stems first, so a repeated name is reported whatever the order of the files.
    let mut stem_count: HashMap<&str, usize> = HashMap::new();
    for path in &scanned.files {
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
            *stem_count.entry(stem).or_insert(0) += 1;
        }
    }

    for path in &scanned.files {
        let (Some(stem), Some(path_str)) = (
            path.file_stem().and_then(|s| s.to_str()),
            path.to_str(),
        ) else {
            continue;
        };
        if already_indexed.contains(path_str) {
            continue;
        }

        let repeated = stem_count.get(stem).copied().unwrap_or(0) > 1;
        if repeated || name_taken_elsewhere(&searcher, fields, &folder_str, stem)? {
            report.duplicates.push(path.clone());
        }

        let document: TantivyDocument = doc!(
            fields.name => stem,
            fields.search_name => stem,
            fields.path => path_str,
            fields.search_path => path_str,
            fields.folder => folder_str.as_ref(),
        );
        writer.add_document(document)?;
        report.added += 1;
    }

    writer.commit()?;
    Ok(report)
}

/// Deletes every document of `folder` from the index. Returns how many were deleted.
pub fn delete_folder(index: &Index, folder: &Path) -> Result<usize> {
    let fields = fields_of(index)?;
    let folder_str = folder.to_string_lossy();
    let term = Term::from_field_text(fields.folder, &folder_str);

    let reader = index.reader()?;
    let query = TermQuery::new(term.clone(), IndexRecordOption::Basic);
    let count = reader.searcher().search(&query, &Count)?;

    let mut writer = new_writer(index)?;
    writer.delete_term(term);
    writer.commit()?;

    Ok(count)
}

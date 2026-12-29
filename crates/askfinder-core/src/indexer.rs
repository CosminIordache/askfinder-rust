use crate::error::Result;
use crate::scanner::ScanResult;
use crate::schema::{Fields, build_schema, fields_of, register_tokenizers};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use tantivy::collector::{Count, DocSetCollector};
use tantivy::indexer::IndexWriterOptions;
use tantivy::query::{BooleanQuery, Occur, Query, TermQuery};
use tantivy::schema::IndexRecordOption;
use tantivy::schema::document::Value;
use tantivy::{Index, IndexWriter, Searcher, TantivyDocument, Term, doc};

/// What changed when a folder was synced with the index.
pub struct SyncReport {
    pub added: usize,
    pub removed: usize,
    pub kept: usize,
    pub duplicates: Vec<PathBuf>,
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
            (rebuild_outdated_index(dir)?, true)
        }
    } else {
        (Index::create_in_dir(dir, build_schema())?, false)
    };

    register_tokenizers(&index);
    Ok((index, rebuilt))
}

/// Deletes the outdated index in `dir` and creates an empty one with the current schema.
fn rebuild_outdated_index(dir: &Path) -> Result<Index> {
    std::fs::remove_dir_all(dir)?;
    std::fs::create_dir_all(dir)?;
    Ok(Index::create_in_dir(dir, build_schema())?)
}

/// Query that matches every document indexed under exactly this folder.
fn folder_query(fields: Fields, folder: &str) -> TermQuery {
    TermQuery::new(
        Term::from_field_text(fields.folder, folder),
        IndexRecordOption::Basic,
    )
}

/// Returns true if another folder already has a file with exactly this name.
fn file_exists_in_another_folder(
    searcher: &Searcher,
    fields: Fields,
    folder: &str,
    stem: &str,
) -> Result<bool> {
    let by_name = TermQuery::new(
        Term::from_field_text(fields.name, stem),
        IndexRecordOption::Basic,
    );
    let query = BooleanQuery::new(vec![
        (Occur::Must, Box::new(by_name) as Box<dyn Query>),
        (
            Occur::MustNot,
            Box::new(folder_query(fields, folder)) as Box<dyn Query>,
        ),
    ]);

    Ok(searcher.search(&query, &Count)? > 0)
}

/// Returns the paths of every file the index holds for this folder.
fn find_indexed_paths_in_folder(
    searcher: &Searcher,
    fields: Fields,
    folder: &str,
) -> Result<HashSet<String>> {
    let mut paths = HashSet::new();
    for address in searcher.search(&folder_query(fields, folder), &DocSetCollector)? {
        let document: TantivyDocument = searcher.doc(address)?;
        if let Some(path) = document.get_first(fields.path).and_then(|v| v.as_str()) {
            paths.insert(path.to_string());
        }
    }
    Ok(paths)
}

/// Returns true if `path` is inside one of the unreadable folders.
/// An empty unreadable path cannot be placed, so `starts_with` treats it as covering every path.
fn is_under_unreadable_folder(path: &str, unreadable: &[&Path]) -> bool {
    unreadable
        .iter()
        .any(|dir| Path::new(path).starts_with(dir))
}

/// Deletes the indexed paths that are no longer on disk, except those under an unreadable folder.
/// Returns `(removed, kept)`: `kept` counts the missing paths left alone for that reason.
fn delete_files_missing_from_disk(
    writer: &IndexWriter,
    fields: Fields,
    indexed: &HashSet<String>,
    on_disk: &HashSet<&str>,
    unreadable: &[&Path],
) -> (usize, usize) {
    let (mut removed, mut kept) = (0, 0);
    for path in indexed {
        if on_disk.contains(path.as_str()) {
            continue;
        }
        if is_under_unreadable_folder(path, unreadable) {
            kept += 1;
        } else {
            writer.delete_term(Term::from_field_text(fields.path, path));
            removed += 1;
        }
    }
    (removed, kept)
}

/// Counts how many files in `files` have each file name (without extension).
fn count_file_names(files: &[PathBuf]) -> HashMap<&str, usize> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for path in files {
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
            *counts.entry(stem).or_insert(0) += 1;
        }
    }
    counts
}

/// Adds the files that are not indexed yet. Returns how many were added and which ones share their name.
fn add_new_files_to_index(
    writer: &IndexWriter,
    searcher: &Searcher,
    fields: Fields,
    folder: &str,
    files: &[PathBuf],
    indexed: &HashSet<String>,
    name_counts: &HashMap<&str, usize>,
) -> Result<(usize, Vec<PathBuf>)> {
    let mut added = 0;
    let mut duplicates = Vec::new();
    for path in files {
        let (Some(stem), Some(path_str)) =
            (path.file_stem().and_then(|s| s.to_str()), path.to_str())
        else {
            continue;
        };
        if indexed.contains(path_str) {
            continue;
        }

        let repeated = name_counts.get(stem).copied().unwrap_or(0) > 1;
        if repeated || file_exists_in_another_folder(searcher, fields, folder, stem)? {
            duplicates.push(path.clone());
        }

        let document: TantivyDocument = doc!(
            fields.name => stem,
            fields.search_name => stem,
            fields.path => path_str,
            fields.search_path => path_str,
            fields.folder => folder,
        );
        writer.add_document(document)?;
        added += 1;
    }
    Ok((added, duplicates))
}

/// Makes the index of `folder` match the disk: adds new files, removes deleted ones,
/// and keeps the files under unreadable paths as they were.
pub fn sync_folder(index: &Index, folder: &Path, scanned: &ScanResult) -> Result<SyncReport> {
    let fields = fields_of(index)?;
    let folder_str = folder.to_string_lossy();
    let reader = index.reader()?;
    let searcher = reader.searcher();
    let mut writer: IndexWriter =
        index.writer_with_options(IndexWriterOptions::builder().build())?;

    let indexed = find_indexed_paths_in_folder(&searcher, fields, &folder_str)?;
    let on_disk: HashSet<&str> = scanned.files.iter().filter_map(|p| p.to_str()).collect();
    let unreadable: Vec<&Path> = scanned.skipped.iter().map(|s| s.path.as_path()).collect();

    let (removed, kept) =
        delete_files_missing_from_disk(&writer, fields, &indexed, &on_disk, &unreadable);
    let name_counts = count_file_names(&scanned.files);
    let (added, duplicates) = add_new_files_to_index(
        &writer,
        &searcher,
        fields,
        &folder_str,
        &scanned.files,
        &indexed,
        &name_counts,
    )?;

    writer.commit()?;
    Ok(SyncReport {
        added,
        removed,
        kept,
        duplicates,
    })
}

/// Deletes every document of `folder` from the index. Returns how many were deleted.
pub fn delete_folder(index: &Index, folder: &Path) -> Result<usize> {
    let fields = fields_of(index)?;
    let folder_str = folder.to_string_lossy();

    let reader = index.reader()?;
    let count = reader
        .searcher()
        .search(&folder_query(fields, &folder_str), &Count)?;

    let mut writer: IndexWriter =
        index.writer_with_options(IndexWriterOptions::builder().build())?;
    writer.delete_term(Term::from_field_text(fields.folder, &folder_str));
    writer.commit()?;

    Ok(count)
}

use std::path::{Path, PathBuf};

use tantivy::collector::Count;
use tantivy::indexer::IndexWriterOptions;
use tantivy::query::TermQuery;
use tantivy::schema::IndexRecordOption;
use tantivy::{Index, IndexWriter, TantivyDocument, Term, doc};

use crate::error::Result;
use crate::schema::{build_schema, fields_of, register_tokenizers};

fn new_writer(index: &Index) -> Result<IndexWriter> {
    Ok(index.writer_with_options(IndexWriterOptions::builder().build())?)
}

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

pub fn index_files(index: &Index, folder: &Path, paths: &[PathBuf]) -> Result<usize> {
    let fields = fields_of(index)?;
    let folder_str = folder.to_string_lossy();
    let mut writer = new_writer(index)?;

    writer.delete_term(Term::from_field_text(fields.folder, &folder_str));

    let mut indexed = 0;
    for path in paths {
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let path_str = path.to_string_lossy();

        let document: TantivyDocument = doc!(
            fields.name => stem,
            fields.path => path_str.as_ref(),
            fields.folder => folder_str.as_ref(),
        );
        writer.add_document(document)?;
        indexed += 1;
    }

    writer.commit()?;
    Ok(indexed)
}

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

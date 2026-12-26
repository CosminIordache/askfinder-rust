use std::collections::HashSet;
use std::path::PathBuf;
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::document::Value;
use tantivy::{Index, TantivyDocument};
use crate::error::Result;
use crate::schema::fields_of;

#[derive(Debug, Clone)]
pub struct Hit {
    pub name: String,
    pub path: PathBuf,
}

/// Searches names and folders for every word in `query`, allowing prefixes and typos. One hit per path.
pub fn search(index: &Index, query: &str, limit: usize) -> Result<Vec<Hit>> {
    let fields = fields_of(index)?;

    let words: String = query
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    if words.trim().is_empty() {
        return Ok(Vec::new());
    }

    let reader = index.reader()?;
    let searcher = reader.searcher();

    let mut parser = QueryParser::for_index(index, vec![fields.search_name, fields.search_path]);
    parser.set_conjunction_by_default();
    parser.set_field_boost(fields.search_name, 3.0);
    parser.set_field_fuzzy(fields.search_name, true, 1, true);
    parser.set_field_fuzzy(fields.search_path, true, 1, true);
    let (query, _parse_errors) = parser.parse_query_lenient(&words);

    let top_docs = searcher.search(&query, &TopDocs::with_limit(limit).order_by_score())?;

    let mut seen = HashSet::new();
    let mut hits = Vec::with_capacity(top_docs.len());
    for (_score, address) in top_docs {
        let document: TantivyDocument = searcher.doc(address)?;

        let path = document
            .get_first(fields.path)
            .and_then(|v| v.as_str())
            .map(PathBuf::from)
            .unwrap_or_default();
        if !seen.insert(path.clone()) {
            continue;
        }

        let name = document
            .get_first(fields.name)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();

        hits.push(Hit { name, path });
    }

    Ok(hits)
}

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

pub fn search(index: &Index, query: &str, limit: usize) -> Result<Vec<Hit>> {
    let fields = fields_of(index)?;

    let reader = index.reader()?;
    let searcher = reader.searcher();

    let parser = QueryParser::for_index(index, vec![fields.name]);
    let (query, _parse_errors) = parser.parse_query_lenient(query);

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

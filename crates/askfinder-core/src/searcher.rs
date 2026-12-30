use crate::error::Result;
use crate::schema::fields_of;
use std::collections::HashSet;
use std::path::PathBuf;
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::document::Value;
use tantivy::{Index, TantivyDocument};

#[derive(Debug, Clone)]
pub struct Hit {
    pub name: String,
    pub path: PathBuf,
}

/// Searches file names (not folders) for every word in `query`, allowing prefixes and typos. One hit per path.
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

    let mut parser = QueryParser::for_index(index, vec![fields.search_name]);
    parser.set_conjunction_by_default();
    parser.set_field_fuzzy(fields.search_name, true, 1, true);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{open_or_create, scan, sync_folder};

    #[test]
    fn folder_names_are_not_searched() {
        let root = std::env::temp_dir().join(format!("askfinder-search-{}", std::process::id()));
        let docs = root.join("contratos");
        std::fs::create_dir_all(&docs).unwrap();
        std::fs::write(docs.join("manual_pasarela.pdf"), "").unwrap();

        let (index, _) = open_or_create(&root.join("index")).unwrap();
        sync_folder(&index, &docs, &scan(&docs).unwrap()).unwrap();
        let by_folder = search(&index, "contratos", 10).unwrap();
        let by_both = search(&index, "manual contratos", 10).unwrap();
        let by_name = search(&index, "manual", 10).unwrap();
        std::fs::remove_dir_all(&root).unwrap();

        assert!(by_folder.is_empty());
        assert!(by_both.is_empty());
        assert_eq!(by_name.len(), 1);
    }
}

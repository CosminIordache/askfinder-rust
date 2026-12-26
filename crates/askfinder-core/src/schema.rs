use tantivy::Index;
use tantivy::schema::{
    Field, FieldType, IndexRecordOption, STORED, STRING, Schema, TextFieldIndexing, TextOptions,
};
use tantivy::tokenizer::{AsciiFoldingFilter, LowerCaser, SimpleTokenizer, TextAnalyzer};

pub const TOKENIZER_NAME: &str = "ascii_lower";

#[derive(Clone, Copy)]
pub struct Fields {
    /// Exact file name (not tokenized): used to detect duplicates.
    pub name: Field,
    /// Tokenized file name: used to search.
    pub search_name: Field,
    pub path: Field,
    /// Tokenized full path: used to search by folder names.
    pub search_path: Field,
    pub folder: Field,
}

/// Defines the index fields. `name` and `path` are exact; `search_name` and `search_path` are tokenized for search.
pub fn build_schema() -> Schema {
    let mut builder = Schema::builder();

    let tokenized = TextOptions::default().set_indexing_options(
        TextFieldIndexing::default()
            .set_tokenizer(TOKENIZER_NAME)
            .set_index_option(IndexRecordOption::WithFreqsAndPositions),
    );

    builder.add_text_field("name", STRING | STORED);
    builder.add_text_field("search_name", tokenized.clone());
    builder.add_text_field("path", STRING | STORED);
    builder.add_text_field("search_path", tokenized);
    builder.add_text_field("folder", STRING | STORED);

    builder.build()
}

/// Registers the `ascii_lower` tokenizer (lowercase, accents removed) used by the search fields.
pub fn register_tokenizers(index: &Index) {
    let analyzer = TextAnalyzer::builder(SimpleTokenizer::default())
        .filter(LowerCaser)
        .filter(AsciiFoldingFilter)
        .build();

    index.tokenizers().register(TOKENIZER_NAME, analyzer);
}

/// Looks up the index fields by name. Fails if one is missing or if `name` is still tokenized (an outdated index), which makes `open_or_create` rebuild it.
pub fn fields_of(index: &Index) -> crate::Result<Fields> {
    let schema = index.schema();

    let name = schema
        .get_field("name")
        .map_err(|_| crate::Error::MissingField("name"))?;
    let name_is_exact = match schema.get_field_entry(name).field_type() {
        FieldType::Str(options) => options
            .get_indexing_options()
            .is_some_and(|indexing| indexing.tokenizer() == "raw"),
        _ => false,
    };
    if !name_is_exact {
        return Err(crate::Error::MissingField("name"));
    }

    Ok(Fields {
        name,
        search_name: schema
            .get_field("search_name")
            .map_err(|_| crate::Error::MissingField("search_name"))?,
        path: schema
            .get_field("path")
            .map_err(|_| crate::Error::MissingField("path"))?,
        search_path: schema
            .get_field("search_path")
            .map_err(|_| crate::Error::MissingField("search_path"))?,
        folder: schema
            .get_field("folder")
            .map_err(|_| crate::Error::MissingField("folder"))?,
    })
}

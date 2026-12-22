use tantivy::Index;
use tantivy::schema::{
    Field, IndexRecordOption, STORED, STRING, Schema, TextFieldIndexing, TextOptions,
};
use tantivy::tokenizer::{AsciiFoldingFilter, LowerCaser, SimpleTokenizer, TextAnalyzer};

pub const TOKENIZER_NAME: &str = "ascii_lower";

#[derive(Clone, Copy)]
pub struct Fields {
    pub name: Field,
    pub path: Field,
    pub folder: Field,
}

pub fn build_schema() -> Schema {
    let mut builder = Schema::builder();

    let name_options = TextOptions::default()
        .set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer(TOKENIZER_NAME)
                .set_index_option(IndexRecordOption::WithFreqsAndPositions),
        )
        .set_stored();

    builder.add_text_field("name", name_options);
    builder.add_text_field("path", STRING | STORED);
    builder.add_text_field("folder", STRING | STORED);

    builder.build()
}

pub fn register_tokenizers(index: &Index) {
    let analyzer = TextAnalyzer::builder(SimpleTokenizer::default())
        .filter(LowerCaser)
        .filter(AsciiFoldingFilter)
        .build();

    index.tokenizers().register(TOKENIZER_NAME, analyzer);
}

pub fn fields_of(index: &Index) -> crate::Result<Fields> {
    let schema = index.schema();
    Ok(Fields {
        name: schema
            .get_field("name")
            .map_err(|_| crate::Error::MissingField("name"))?,
        path: schema
            .get_field("path")
            .map_err(|_| crate::Error::MissingField("path"))?,
        folder: schema
            .get_field("folder")
            .map_err(|_| crate::Error::MissingField("folder"))?,
    })
}

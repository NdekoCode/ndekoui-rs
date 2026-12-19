use super::data::{ContentBlock, DOCUMENTS, LegalDocument, ListItem};

const WORDS_PER_MINUTE: usize = 220;

/// The document with this id, or the first one.
pub fn document_of(id: &str) -> &'static LegalDocument {
    let found = DOCUMENTS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&DOCUMENTS[0])
}

/// The id of the document `value` names, when it names one.
pub fn document_id_of(value: &str) -> Option<&'static str> {
    let found = DOCUMENTS.iter().find(|candidate| candidate.id == value);
    found.map(|legal_document| legal_document.id)
}

pub fn section_dom_id_of(document_id: &str, section_id: &str) -> String {
    format!("legal-01-{document_id}-{section_id}")
}

fn words_in(text: &str) -> usize {
    text.split_whitespace().count()
}

fn list_words_of(items: &[ListItem]) -> usize {
    let mut count = 0;
    for item in items {
        count += words_in(item.term);
        count += words_in(item.text);
    }
    count
}

fn block_words_of(block: &ContentBlock) -> usize {
    match block {
        ContentBlock::Paragraph(text) => words_in(text),
        ContentBlock::List(items) => list_words_of(items),
    }
}

pub fn reading_time_of(legal_document: &LegalDocument) -> String {
    let mut words = 0;
    for section in legal_document.sections {
        words += words_in(section.title);
        for block in section.blocks {
            words += block_words_of(block);
        }
    }
    let minutes = words.div_ceil(WORDS_PER_MINUTE);
    let shown_minutes = minutes.max(1);
    format!("{shown_minutes} min read")
}

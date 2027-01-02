use super::model::Block;

pub fn count_label_of(count: usize, one: &str, many: &str) -> String {
    if count == 1 {
        return format!("1 {one}");
    }
    format!("{count} {many}")
}

pub fn word_count_of(blocks: &[Block]) -> usize {
    let counts = blocks
        .iter()
        .map(|block| block.text.split_whitespace().count());
    counts.sum()
}

pub fn plain_text_of(blocks: &[Block]) -> String {
    let texts: Vec<&str> = blocks.iter().map(|block| block.text.as_str()).collect();
    texts.join("\n\n")
}

pub fn first_sentence_of(text: &str) -> String {
    let Some(end) = text.find(". ") else {
        return text.to_string();
    };
    text[..=end].to_string()
}

pub fn title_from(prompt: &str) -> String {
    let words: Vec<&str> = prompt.split_whitespace().take(5).collect();
    words.join(" ")
}

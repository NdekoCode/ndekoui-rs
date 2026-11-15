//! Words for the interface: counted nouns such as 1 file and 3 files, the
//! words of a phrase, the space before a word, and a word added to a text
//! typed so far.

#![allow(dead_code, reason = "a project uses only some of the helpers")]

/// The spaces of JavaScript's `\s` outside ASCII and the run from U+2000
/// to U+200A.
const OTHER_SPACES: [char; 8] = [
    '\u{00a0}', '\u{1680}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{feff}',
];

/// Whether `character` is a space as JavaScript's `\s` and `trim()` read
/// it, so a phrase splits where ndekoui splits it.
fn is_space(character: char) -> bool {
    let is_ascii_space = matches!(
        character,
        '\t' | '\n' | '\u{000b}' | '\u{000c}' | '\r' | ' '
    );
    let is_typographic_space = ('\u{2000}'..='\u{200a}').contains(&character);
    let is_other_space = OTHER_SPACES.contains(&character);
    is_ascii_space || is_typographic_space || is_other_space
}

/// The noun for `count` things: `singular` for one, else `plural`, or the
/// singular with an `s`.
pub fn noun_of(count: usize, singular: &str, plural: Option<&str>) -> String {
    if count == 1 {
        return singular.to_string();
    }
    match plural {
        Some(plural) => plural.to_string(),
        None => format!("{singular}s"),
    }
}

/// The count followed by its noun, such as `3 files`.
pub fn count_of(count: usize, singular: &str, plural: Option<&str>) -> String {
    let noun = noun_of(count, singular, plural);
    format!("{count} {noun}")
}

/// The words of a phrase, split on runs of spaces, with none for a phrase
/// that holds only spaces.
pub fn words_of(phrase: &str) -> Vec<String> {
    let trimmed = phrase.trim_matches(is_space);
    if trimmed.is_empty() {
        return Vec::new();
    }
    let words = trimmed.split(is_space);
    let filled = words.filter(|word| !word.is_empty());
    filled.map(String::from).collect()
}

/// The space that goes before the word at `index`: none before the first.
pub fn leading_space_of(index: usize) -> &'static str {
    if index == 0 {
        return "";
    }
    " "
}

/// Whether a word added after `text` needs a space first.
fn needs_space_before(text: &str) -> bool {
    let last = text.chars().next_back();
    let Some(last) = last else {
        return false;
    };
    let ends_with_space = is_space(last);
    !ends_with_space
}

/// `text` followed by `word`, with a space between them unless `text` is
/// empty or already ends with one.
pub fn append_word(text: &str, word: &str) -> String {
    if needs_space_before(text) {
        return format!("{text} {word}");
    }
    format!("{text}{word}")
}

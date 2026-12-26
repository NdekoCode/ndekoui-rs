#![allow(dead_code, reason = "a project uses only some of the helpers")]

const OTHER_SPACES: [char; 8] = [
    '\u{00a0}', '\u{1680}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{feff}',
];

fn is_space(character: char) -> bool {
    let is_ascii_space = matches!(
        character,
        '\t' | '\n' | '\u{000b}' | '\u{000c}' | '\r' | ' '
    );
    let is_typographic_space = ('\u{2000}'..='\u{200a}').contains(&character);
    let is_other_space = OTHER_SPACES.contains(&character);
    is_ascii_space || is_typographic_space || is_other_space
}

pub fn noun_of(count: usize, singular: &str, plural: Option<&str>) -> String {
    if count == 1 {
        return singular.to_string();
    }
    match plural {
        Some(plural) => plural.to_string(),
        None => format!("{singular}s"),
    }
}

pub fn count_of(count: usize, singular: &str, plural: Option<&str>) -> String {
    let noun = noun_of(count, singular, plural);
    format!("{count} {noun}")
}

pub fn words_of(phrase: &str) -> Vec<String> {
    let trimmed = phrase.trim_matches(is_space);
    if trimmed.is_empty() {
        return Vec::new();
    }
    let words = trimmed.split(is_space);
    let filled = words.filter(|word| !word.is_empty());
    filled.map(String::from).collect()
}

pub fn leading_space_of(index: usize) -> &'static str {
    if index == 0 {
        return "";
    }
    " "
}

fn needs_space_before(text: &str) -> bool {
    let last = text.chars().next_back();
    let Some(last) = last else {
        return false;
    };
    let ends_with_space = is_space(last);
    !ends_with_space
}

pub fn append_word(text: &str, word: &str) -> String {
    if needs_space_before(text) {
        return format!("{text} {word}");
    }
    format!("{text}{word}")
}

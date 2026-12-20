//! Rust: the scopes of the TextMate grammar Shiki reads, coloured as the
//! GitHub themes paint them.

use super::{Piece, Tone, quoted_end, run_end};

const KEYWORDS: [&str; 35] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "fn", "for", "if", "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut", "pub",
    "ref", "return", "static", "struct", "super", "trait", "type", "unsafe", "use", "where",
    "while",
];

const LANGUAGE_CONSTANTS: [&str; 3] = ["true", "false", "self"];

const PRIMITIVES: [&str; 17] = [
    "bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16",
    "u32", "u64", "u128", "usize",
];

const OPERATORS: &str = "=<>+-*/%!&|^?.:@";

const LINE_COMMENT: &str = "//";

const BLOCK_COMMENT_OPEN: &str = "/*";

const BLOCK_COMMENT_CLOSE: &str = "*/";

const PATH_SEPARATOR: &str = "::";

fn is_word_start(character: char) -> bool {
    let is_letter = character.is_alphabetic();
    let is_underscore = character == '_';
    is_letter || is_underscore
}

fn is_word_part(character: char) -> bool {
    let is_alphanumeric = character.is_alphanumeric();
    let is_underscore = character == '_';
    is_alphanumeric || is_underscore
}

fn starts_with_at(characters: &[char], at: usize, text: &str) -> bool {
    let rest = &characters[at..];
    let mut expected = text.chars();
    let mut found = rest.iter();
    expected.all(|character| found.next() == Some(&character))
}

/// The index after a block comment that starts at `start`: such comments
/// nest.
fn block_comment_end(characters: &[char], start: usize) -> usize {
    let mut depth = 0;
    let mut at = start;
    while at < characters.len() {
        if starts_with_at(characters, at, BLOCK_COMMENT_OPEN) {
            depth += 1;
            at += 2;
            continue;
        }
        if starts_with_at(characters, at, BLOCK_COMMENT_CLOSE) {
            depth -= 1;
            at += 2;
            if depth == 0 {
                return at;
            }
            continue;
        }
        at += 1;
    }
    characters.len()
}

/// The index after a string that starts at `start`. Unlike a string of the
/// other grammars, a Rust string goes on over a line break.
fn string_end(characters: &[char], start: usize) -> usize {
    let mut at = start + 1;
    while at < characters.len() {
        let character = characters[at];
        if character == '\\' {
            at += 2;
            continue;
        }
        at += 1;
        if character == '"' {
            return at;
        }
    }
    characters.len()
}

/// The index after a raw string, such as `r#"…"#`, when one starts at
/// `start`.
fn raw_string_end(characters: &[char], start: usize) -> Option<usize> {
    let is_raw = characters[start] == 'r';
    if !is_raw {
        return None;
    }
    let quote = run_end(characters, start + 1, |character| character == '#');
    let has_quote = characters.get(quote) == Some(&'"');
    if !has_quote {
        return None;
    }
    let hash_count = quote - start - 1;
    let hashes = "#".repeat(hash_count);
    let closing = format!("\"{hashes}");
    let mut at = quote + 1;
    while at < characters.len() {
        if starts_with_at(characters, at, &closing) {
            return Some(at + closing.len());
        }
        at += 1;
    }
    Some(characters.len())
}

/// The index after a character such as `'a'` or `'\n'`, when the quote at
/// `start` opens one and not a lifetime.
fn character_end(characters: &[char], start: usize) -> Option<usize> {
    let next = characters.get(start + 1)?;
    if *next == '\\' {
        return Some(quoted_end(characters, start));
    }
    let closes = characters.get(start + 2) == Some(&'\'');
    if closes {
        return Some(start + 3);
    }
    None
}

/// The index after a number: `0..3` holds two of them, `0.5` is one.
fn number_end(characters: &[char], start: usize) -> usize {
    let whole = run_end(characters, start, is_word_part);
    let has_point = characters.get(whole) == Some(&'.');
    let after_point = characters.get(whole + 1);
    let has_decimals = after_point.is_some_and(char::is_ascii_digit);
    if has_point && has_decimals {
        return run_end(characters, whole + 1, is_word_part);
    }
    whole
}

fn is_capitals(word: &str) -> bool {
    let has_several = word.len() > 1;
    let has_capital = word.chars().any(|c| c.is_ascii_uppercase());
    let has_small = word.chars().any(|c| c.is_ascii_lowercase());
    has_several && has_capital && !has_small
}

/// The colour of a word, from the word and what follows it.
fn tone_of_word(word: &str, characters: &[char], end: usize) -> Tone {
    if KEYWORDS.contains(&word) {
        return Tone::Keyword;
    }
    if LANGUAGE_CONSTANTS.contains(&word) {
        return Tone::Constant;
    }
    if is_capitals(word) {
        return Tone::Constant;
    }
    let is_type = word.starts_with(|c: char| c.is_ascii_uppercase());
    let is_primitive = PRIMITIVES.contains(&word);
    let is_path = starts_with_at(characters, end, PATH_SEPARATOR);
    let is_call = characters.get(end) == Some(&'(');
    let is_entity = is_type || is_primitive || is_path || is_call;
    if is_entity {
        return Tone::Entity;
    }
    Tone::Plain
}

/// Whether the `!` at `end` makes the word before it a macro, as in
/// `view!`, and not a comparison, as in `a!=b`.
fn is_macro_mark(characters: &[char], end: usize) -> bool {
    let has_mark = characters.get(end) == Some(&'!');
    let is_comparison = characters.get(end + 1) == Some(&'=');
    has_mark && !is_comparison
}

/// The end and the colour of the piece that starts at `at`.
fn piece_at(characters: &[char], at: usize) -> (usize, Tone) {
    if starts_with_at(characters, at, LINE_COMMENT) {
        let end = run_end(characters, at, |character| character != '\n');
        return (end, Tone::Comment);
    }
    if starts_with_at(characters, at, BLOCK_COMMENT_OPEN) {
        let end = block_comment_end(characters, at);
        return (end, Tone::Comment);
    }
    if let Some(end) = raw_string_end(characters, at) {
        return (end, Tone::String);
    }
    let character = characters[at];
    if character == '"' {
        let end = string_end(characters, at);
        return (end, Tone::String);
    }
    if character == '\'' {
        if let Some(end) = character_end(characters, at) {
            return (end, Tone::String);
        }
        let end = run_end(characters, at + 1, is_word_part);
        return (end, Tone::Entity);
    }
    if character.is_ascii_digit() {
        let end = number_end(characters, at);
        return (end, Tone::Constant);
    }
    if is_word_start(character) {
        let end = run_end(characters, at, is_word_part);
        if is_macro_mark(characters, end) {
            return (end + 1, Tone::Entity);
        }
        let word: String = characters[at..end].iter().collect();
        let tone = tone_of_word(&word, characters, end);
        return (end, tone);
    }
    if OPERATORS.contains(character) {
        return (at + 1, Tone::Keyword);
    }
    (at + 1, Tone::Plain)
}

/// The pieces of a Rust file.
pub(super) fn pieces_of(code: &str) -> Vec<Piece> {
    let characters: Vec<char> = code.chars().collect();
    let mut pieces = Vec::new();
    let mut at = 0;
    while at < characters.len() {
        let (end, tone) = piece_at(&characters, at);
        let end = end.min(characters.len());
        let text: String = characters[at..end].iter().collect();
        pieces.push(Piece { text, tone });
        at = end;
    }
    pieces
}

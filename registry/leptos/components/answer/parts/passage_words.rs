//! The words of a question that a passage shares, to mark them in the
//! passage.

use std::collections::HashSet;

use crate::components::lib::words::words_of;

/// A run of a passage: a word, or the spaces between two words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassagePiece {
    pub text: String,
    pub is_match: bool,
}

const STOP_WORDS: [&str; 33] = [
    "a", "an", "and", "are", "as", "at", "be", "by", "can", "do", "for", "from", "get", "how",
    "in", "is", "it", "its", "much", "of", "on", "or", "that", "the", "to", "was", "we", "what",
    "when", "will", "with", "you", "your",
];

const MIN_WORD_LENGTH: usize = 2;

const PLURAL_FROM_LENGTH: usize = 4;

fn is_edge_punctuation(character: char) -> bool {
    !character.is_alphanumeric()
}

/// A word in lower case, without the punctuation at its edges: `Fee,`
/// reads `fee`.
pub fn bare_word_of(word: &str) -> String {
    let lower = word.to_lowercase();
    let bare = lower.trim_matches(is_edge_punctuation);
    bare.to_string()
}

/// A plural matches its singular: fees finds fee.
fn stem_of(word: String) -> String {
    let length = word.chars().count();
    let ends_with_s = word.ends_with('s');
    let is_long_enough = length >= PLURAL_FROM_LENGTH;
    let is_plural = ends_with_s && is_long_enough;
    if !is_plural {
        return word;
    }
    let mut stem = word;
    stem.pop();
    stem
}

fn normal_word_of(word: &str) -> String {
    let bare = bare_word_of(word);
    stem_of(bare)
}

fn is_key_word(normal: &str) -> bool {
    let is_stop_word = STOP_WORDS.contains(&normal);
    let length = normal.chars().count();
    let is_too_short = length < MIN_WORD_LENGTH;
    let is_noise = is_stop_word || is_too_short;
    !is_noise
}

/// The words of `question` worth finding in a passage.
pub fn key_words_of(question: &str) -> HashSet<String> {
    let mut keys = HashSet::new();
    for word in words_of(question) {
        let normal = normal_word_of(&word);
        if is_key_word(&normal) {
            keys.insert(normal);
        }
    }
    keys
}

/// The runs of `text`, words and the spaces between them in turn, as
/// JavaScript's `split(/(\s+)/)` keeps them, without empty ones.
pub fn space_runs_of(text: &str) -> Vec<String> {
    let mut runs: Vec<String> = Vec::new();
    let mut was_space: Option<bool> = None;
    for character in text.chars() {
        let is_space = character.is_whitespace();
        let continues_run = was_space == Some(is_space);
        if !continues_run {
            runs.push(String::new());
        }
        if let Some(run) = runs.last_mut() {
            run.push(character);
        }
        was_space = Some(is_space);
    }
    runs
}

/// `passage` cut into its words and spaces, each word marked when it is
/// one of `keys`.
pub fn passage_pieces_of(passage: &str, keys: &HashSet<String>) -> Vec<PassagePiece> {
    let runs = space_runs_of(passage);
    let mut pieces = Vec::new();
    for text in runs {
        let normal = normal_word_of(&text);
        let is_match = keys.contains(&normal);
        pieces.push(PassagePiece { text, is_match });
    }
    pieces
}

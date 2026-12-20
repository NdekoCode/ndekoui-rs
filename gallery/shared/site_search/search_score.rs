//! How well each entry matches a query, as
//! `app/_site/site-search/search-score.ts` scores it.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::sync::LazyLock;

use super::search_index::{SearchEntry, build_search_index};
use super::search_kinds::SearchKind;

struct FieldScores {
    prefix: u32,
    word_start: u32,
    substring: u32,
}

// The weakest title match still outranks the strongest description match.
const TITLE_SCORES: FieldScores = FieldScores {
    prefix: 100,
    word_start: 80,
    substring: 40,
};
const NAME_SCORES: FieldScores = FieldScores {
    prefix: 90,
    word_start: 70,
    substring: 30,
};
const GROUP_SCORES: FieldScores = FieldScores {
    prefix: 60,
    word_start: 50,
    substring: 20,
};
const KIND_SCORES: FieldScores = FieldScores {
    prefix: 45,
    word_start: 45,
    substring: 0,
};
const DESCRIPTION_SCORES: FieldScores = FieldScores {
    prefix: 25,
    word_start: 20,
    substring: 5,
};

const EXACT_TITLE_BONUS: u32 = 60;

const TITLE_PHRASE_BONUS: u32 = 30;

/// A single letter inside a word matches almost everything, so it only
/// counts at a word start.
const SHORTEST_INNER_TOKEN: usize = 2;

/// An entry with its texts ready to compare.
pub struct SearchRecord {
    pub id: String,
    pub entry: SearchEntry,
    title: String,
    name: String,
    group: String,
    description: String,
}

/// Two records are the same when they show the same item.
impl PartialEq for SearchRecord {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct RankedRecord {
    pub record: &'static SearchRecord,
    pub score: u32,
}

/// Everything the search finds, prepared the first time it opens.
pub static SEARCH_RECORDS: LazyLock<Vec<SearchRecord>> = LazyLock::new(|| {
    let entries = build_search_index();
    prepare_records(entries)
});

fn kind_terms_of(kind: SearchKind) -> &'static str {
    match kind {
        SearchKind::Primitive => "primitive primitives",
        SearchKind::Component => "component components",
        SearchKind::Block => "block blocks",
        SearchKind::Template => "template templates",
        SearchKind::Motion => "motion animation",
    }
}

/// The letter under a Latin accent. ndekoui decomposes the text instead,
/// which the standard library cannot do.
fn plain_letter_of(letter: char) -> char {
    match letter {
        'à'..='å' => 'a',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ì'..='ï' => 'i',
        'ñ' => 'n',
        'ò'..='ö' => 'o',
        'ù'..='ü' => 'u',
        'ý' | 'ÿ' => 'y',
        _ => letter,
    }
}

fn is_combining_mark(letter: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&letter)
}

/// The words of `value`, in lower case and without accents, one space apart.
fn normalize_search_text(value: &str) -> String {
    let lowered = value.to_lowercase();
    let mut spaced = String::new();
    for letter in lowered.chars() {
        if is_combining_mark(letter) {
            continue;
        }
        let plain = plain_letter_of(letter);
        if plain.is_ascii_alphanumeric() {
            spaced.push(plain);
            continue;
        }
        spaced.push(' ');
    }
    let words: Vec<&str> = spaced.split_whitespace().collect();
    words.join(" ")
}

pub fn has_search_terms(query: &str) -> bool {
    let text = normalize_search_text(query);
    !text.is_empty()
}

fn prepare_record(entry: SearchEntry) -> SearchRecord {
    let kind = entry.kind.as_str();
    SearchRecord {
        id: format!("{kind}:{}", entry.name),
        title: normalize_search_text(entry.title),
        name: normalize_search_text(&entry.name),
        group: normalize_search_text(&entry.group),
        description: normalize_search_text(entry.description),
        entry,
    }
}

fn prepare_records(entries: Vec<SearchEntry>) -> Vec<SearchRecord> {
    let mut records = Vec::new();
    let mut seen_ids = HashSet::new();
    for entry in entries {
        let record = prepare_record(entry);
        let is_new = seen_ids.insert(record.id.clone());
        if is_new {
            records.push(record);
        }
    }
    records
}

fn match_score_of(field: &str, token: &str, scores: &FieldScores) -> u32 {
    if field.starts_with(token) {
        return scores.prefix;
    }
    let starts_a_word = field.split(' ').any(|word| word.starts_with(token));
    if starts_a_word {
        return scores.word_start;
    }
    let is_long_enough = token.len() >= SHORTEST_INNER_TOKEN;
    let contains_token = field.contains(token);
    if is_long_enough && contains_token {
        return scores.substring;
    }
    0
}

fn token_score_of(record: &SearchRecord, token: &str) -> u32 {
    let kind_terms = kind_terms_of(record.entry.kind);
    let scores = [
        match_score_of(&record.title, token, &TITLE_SCORES),
        match_score_of(&record.name, token, &NAME_SCORES),
        match_score_of(&record.group, token, &GROUP_SCORES),
        match_score_of(kind_terms, token, &KIND_SCORES),
        match_score_of(&record.description, token, &DESCRIPTION_SCORES),
    ];
    let best = scores.into_iter().max();
    best.unwrap_or_default()
}

fn phrase_bonus_of(record: &SearchRecord, query: &str) -> u32 {
    if record.title == query {
        return EXACT_TITLE_BONUS;
    }
    if record.title.starts_with(query) {
        return TITLE_PHRASE_BONUS;
    }
    0
}

/// The record's score against the normalized query: 0 when one of its words
/// matches nothing.
fn score_of(record: &SearchRecord, query: &str) -> u32 {
    let mut total = 0;
    for token in query.split(' ') {
        let token_score = token_score_of(record, token);
        if token_score == 0 {
            return 0;
        }
        total += token_score;
    }
    let bonus = phrase_bonus_of(record, query);
    total + bonus
}

/// Best first, and the shorter title first when two match as well.
fn compare_ranked(first: &RankedRecord, second: &RankedRecord) -> Ordering {
    let by_score = second.score.cmp(&first.score);
    let first_length = first.record.entry.title.chars().count();
    let second_length = second.record.entry.title.chars().count();
    let by_length = first_length.cmp(&second_length);
    by_score.then(by_length)
}

pub fn rank_records(query: &str) -> Vec<RankedRecord> {
    let query = normalize_search_text(query);
    let mut ranked = Vec::new();
    if query.is_empty() {
        return ranked;
    }
    for record in SEARCH_RECORDS.iter() {
        let score = score_of(record, &query);
        if score > 0 {
            ranked.push(RankedRecord { record, score });
        }
    }
    ranked.sort_by(compare_ranked);
    ranked
}

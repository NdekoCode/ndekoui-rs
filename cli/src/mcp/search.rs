//! `search_items`: items found by words, ranked by the scorer of the search
//! on ui.ndekocode.dev. Titles count most, then names, groups, kinds and
//! descriptions; every word of the query must match somewhere.

use std::cmp::Ordering;

use rmcp::model::CallToolResult;
use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use super::catalogue::{Entry, ItemKind, Summary, words_joined};
use super::{Sources, check_length, check_range, json_answer};
use crate::flavour::Flavour;

const DEFAULT_LIMIT: usize = 10;
const MAX_LIMIT: usize = 50;
const MAX_QUERY_LENGTH: usize = 200;
const NO_MATCH_HINT: &str = "No match. Try fewer or broader words, or call list_items to browse.";

/// The weakest title match still outranks the strongest description match.
const TITLE: FieldScores = FieldScores {
    prefix: 100,
    word_start: 80,
    substring: 40,
};
const NAME: FieldScores = FieldScores {
    prefix: 90,
    word_start: 70,
    substring: 30,
};
const GROUP: FieldScores = FieldScores {
    prefix: 60,
    word_start: 50,
    substring: 20,
};
const KIND: FieldScores = FieldScores {
    prefix: 45,
    word_start: 45,
    substring: 0,
};
const DESCRIPTION: FieldScores = FieldScores {
    prefix: 25,
    word_start: 20,
    substring: 5,
};
const EXACT_TITLE_BONUS: u32 = 60;
const TITLE_PHRASE_BONUS: u32 = 30;
/// A single letter inside a word matches almost everything, so it only counts
/// at a word start.
const SHORTEST_INNER_TOKEN: usize = 2;

#[derive(Deserialize, JsonSchema)]
pub struct SearchArguments {
    /// Words that describe the piece, such as "date range picker"
    #[schemars(length(min = 1, max = MAX_QUERY_LENGTH))]
    query: String,
    /// Only return items of this kind
    kind: Option<ItemKind>,
    #[serde(default = "default_limit")]
    #[schemars(range(min = 1, max = MAX_LIMIT))]
    limit: usize,
    /// The framework of the items: leptos or dioxus. Defaults to the framework of the project the server runs in.
    framework: Option<Flavour>,
}

#[derive(Serialize)]
struct SearchAnswer<'a> {
    framework: Flavour,
    query: &'a str,
    total: usize,
    items: Vec<Summary<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hint: Option<&'static str>,
}

struct FieldScores {
    prefix: u32,
    word_start: u32,
    substring: u32,
}

/// A text as the scorer compares it: normalised, then split into words.
struct Prepared {
    text: String,
    words: Vec<String>,
}

/// An item's fields, prepared once for every word of the query.
struct Record {
    title: Prepared,
    name: Prepared,
    group: Prepared,
    kind: Prepared,
    description: Prepared,
}

struct Query {
    text: String,
    tokens: Vec<String>,
}

struct Ranked<'a> {
    entry: &'a Entry,
    score: u32,
}

fn default_limit() -> usize {
    DEFAULT_LIMIT
}

pub fn answer(sources: &Sources, arguments: &SearchArguments) -> Result<CallToolResult, String> {
    check_length("query", &arguments.query, 1, MAX_QUERY_LENGTH)?;
    check_range("limit", arguments.limit, 1, MAX_LIMIT)?;
    let catalogue = sources.catalogue(arguments.framework)?;
    let ranked = ranked(&catalogue.entries, &arguments.query);
    let mut matches = Vec::new();
    for entry in ranked {
        let is_wanted = is_of_kind(entry, arguments.kind);
        if is_wanted {
            matches.push(entry);
        }
    }

    let total = matches.len();
    let shown_count = total.min(arguments.limit);
    let shown = &matches[..shown_count];
    let mut items = Vec::new();
    for entry in shown {
        let summary = entry.summary();
        items.push(summary);
    }
    let mut answer = SearchAnswer {
        framework: catalogue.flavour,
        query: &arguments.query,
        total,
        items,
        hint: None,
    };
    if total == 0 {
        answer.hint = Some(NO_MATCH_HINT);
    }
    json_answer(&answer)
}

fn is_of_kind(entry: &Entry, kind: Option<ItemKind>) -> bool {
    let Some(kind) = kind else {
        return true;
    };
    entry.kind == kind
}

/// The entries that match every word of the query, best first; among equal
/// scores, the shorter title first, then the registry's order.
fn ranked<'a>(entries: &'a [Entry], query: &str) -> Vec<&'a Entry> {
    let query = Query::of(query);
    let has_words = !query.tokens.is_empty();
    if !has_words {
        return Vec::new();
    }
    let mut scored = Vec::new();
    for entry in entries {
        let record = Record::of(entry);
        let score = record.score(&query);
        if score > 0 {
            let ranked = Ranked { entry, score };
            scored.push(ranked);
        }
    }
    scored.sort_by(compare_ranked);
    let mut found = Vec::new();
    for ranked in scored {
        found.push(ranked.entry);
    }
    found
}

fn compare_ranked(first: &Ranked, second: &Ranked) -> Ordering {
    let by_score = second.score.cmp(&first.score);
    let is_tied = by_score == Ordering::Equal;
    if !is_tied {
        return by_score;
    }
    let first_length = title_length(first.entry);
    let second_length = title_length(second.entry);
    first_length.cmp(&second_length)
}

/// The length the site's `title.length` gives, in UTF-16 units.
fn title_length(entry: &Entry) -> usize {
    let units = entry.title.encode_utf16();
    units.count()
}

impl Query {
    fn of(query: &str) -> Self {
        let text = normalized(query);
        let mut tokens = Vec::new();
        for word in text.split(' ') {
            let is_filled = !word.is_empty();
            if is_filled {
                tokens.push(word.to_string());
            }
        }
        Self { text, tokens }
    }
}

impl Record {
    /// The group is the item's category, which the site writes as a sentence
    /// (`Empty states`); both read the same once normalised.
    fn of(entry: &Entry) -> Self {
        let kind_terms = kind_terms(entry.kind);
        Self {
            title: Prepared::of(&entry.title),
            name: Prepared::of(&entry.name),
            group: Prepared::of(&entry.category),
            kind: Prepared::of(kind_terms),
            description: Prepared::of(&entry.description),
        }
    }

    fn score(&self, query: &Query) -> u32 {
        let mut total = 0;
        for token in &query.tokens {
            let token_score = self.token_score(token);
            if token_score == 0 {
                return 0;
            }
            total += token_score;
        }
        let bonus = self.phrase_bonus(query);
        total + bonus
    }

    /// The best match of one word, over every field.
    fn token_score(&self, token: &str) -> u32 {
        let fields = [
            (&self.title, &TITLE),
            (&self.name, &NAME),
            (&self.group, &GROUP),
            (&self.kind, &KIND),
            (&self.description, &DESCRIPTION),
        ];
        let mut best = 0;
        for (field, scores) in fields {
            let score = field.match_score(token, scores);
            best = best.max(score);
        }
        best
    }

    fn phrase_bonus(&self, query: &Query) -> u32 {
        let title = &self.title.text;
        let is_exact = *title == query.text;
        if is_exact {
            return EXACT_TITLE_BONUS;
        }
        let starts_with_query = title.starts_with(&query.text);
        if starts_with_query {
            return TITLE_PHRASE_BONUS;
        }
        0
    }
}

impl Prepared {
    fn of(value: &str) -> Self {
        let text = normalized(value);
        let mut words = Vec::new();
        for word in text.split(' ') {
            words.push(word.to_string());
        }
        Self { text, words }
    }

    fn match_score(&self, token: &str, scores: &FieldScores) -> u32 {
        let is_prefix = self.text.starts_with(token);
        if is_prefix {
            return scores.prefix;
        }
        let starts_a_word = self.words.iter().any(|word| word.starts_with(token));
        if starts_a_word {
            return scores.word_start;
        }
        let is_long_enough = token.len() >= SHORTEST_INNER_TOKEN;
        let contains_token = self.text.contains(token);
        let is_inside = is_long_enough && contains_token;
        if is_inside {
            return scores.substring;
        }
        0
    }
}

/// The site's scorer knows five kinds; lib items borrow the primitive one, so
/// they rank by their words only.
fn kind_terms(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Primitive | ItemKind::Lib => "primitive primitives",
        ItemKind::Component => "component components",
        ItemKind::Block => "block blocks",
        ItemKind::Template => "template templates",
        ItemKind::Motion => "motion animation",
    }
}

/// As the site's `normalizeSearchText`: accents dropped, lowercase, and each
/// run of other characters one space.
fn normalized(value: &str) -> String {
    let mut without_marks = String::new();
    for character in value.nfd() {
        let is_mark = is_combining_mark(character);
        if !is_mark {
            without_marks.push(character);
        }
    }
    let lowered = without_marks.to_lowercase();
    words_joined(&lowered, ' ')
}

/// U+0300 to U+036F, the block of marks the site's pattern removes.
fn is_combining_mark(character: char) -> bool {
    let marks = '\u{300}'..='\u{36f}';
    marks.contains(&character)
}

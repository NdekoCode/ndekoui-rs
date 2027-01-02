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
const PARTIAL_HINT: &str = "No item has every word. These have the most of them.";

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
const SHORTEST_INNER_TOKEN: usize = 2;
const LOGIN_WORDS: [&str; 5] = ["login", "logon", "signin", "signup", "register"];
const LOGIN_CATEGORY: &str = "auth";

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
    /// The framework of the items: leptos, dioxus or gpui. Defaults to the framework of the project the server runs in.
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

struct Prepared {
    text: String,
    words: Vec<String>,
}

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
    matched: usize,
    score: u32,
}

pub struct Found<'a> {
    pub entries: Vec<&'a Entry>,
    is_partial: bool,
}

fn default_limit() -> usize {
    DEFAULT_LIMIT
}

pub fn answer(sources: &Sources, arguments: &SearchArguments) -> Result<CallToolResult, String> {
    check_length("query", &arguments.query, 1, MAX_QUERY_LENGTH)?;
    check_range("limit", arguments.limit, 1, MAX_LIMIT)?;
    let catalogue = sources.catalogue(arguments.framework)?;
    let mut wanted = Vec::new();
    for entry in &catalogue.entries {
        let is_wanted = is_of_kind(entry, arguments.kind);
        if is_wanted {
            wanted.push(entry);
        }
    }
    let found = found(&wanted, &arguments.query);

    let total = found.entries.len();
    let shown_count = total.min(arguments.limit);
    let shown = &found.entries[..shown_count];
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
    } else if found.is_partial {
        answer.hint = Some(PARTIAL_HINT);
    }
    json_answer(&answer)
}

fn is_of_kind(entry: &Entry, kind: Option<ItemKind>) -> bool {
    let Some(kind) = kind else {
        return true;
    };
    entry.kind == kind
}

// NOTE: keeps the items with the most words of the query, which are the items
// with all of them when there are some.
pub fn found<'a>(entries: &[&'a Entry], query: &str) -> Found<'a> {
    let query = Query::of(query);
    let mut most_matched = 1;
    let mut ranked = Vec::new();
    for entry in entries {
        let record = Record::of(entry);
        let (matched, score) = record.score(&query);
        most_matched = most_matched.max(matched);
        ranked.push(Ranked {
            entry,
            matched,
            score,
        });
    }
    ranked.retain(|one| one.matched == most_matched);
    ranked.sort_by(compare_ranked);
    let mut entries = Vec::new();
    for one in ranked {
        entries.push(one.entry);
    }
    Found {
        entries,
        is_partial: most_matched < query.tokens.len(),
    }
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
                let token = catalogue_word(word);
                tokens.push(token.to_string());
            }
        }
        Self { text, tokens }
    }
}

impl Record {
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

    fn score(&self, query: &Query) -> (usize, u32) {
        let mut matched = 0;
        let mut total = 0;
        for token in &query.tokens {
            let token_score = self.token_score(token);
            if token_score > 0 {
                matched += 1;
            }
            total += token_score;
        }
        let bonus = self.phrase_bonus(query);
        (matched, total + bonus)
    }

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

fn catalogue_word(word: &str) -> &str {
    let is_about_login = LOGIN_WORDS.contains(&word);
    if is_about_login {
        return LOGIN_CATEGORY;
    }
    word
}

fn kind_terms(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Primitive | ItemKind::Lib => "primitive primitives",
        ItemKind::Component => "component components",
        ItemKind::Block => "block blocks",
        ItemKind::Template => "template templates",
        ItemKind::Motion => "motion animation",
    }
}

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

fn is_combining_mark(character: char) -> bool {
    let marks = '\u{300}'..='\u{36f}';
    marks.contains(&character)
}

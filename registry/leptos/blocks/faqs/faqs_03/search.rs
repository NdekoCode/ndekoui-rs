use std::ops::RangeInclusive;
use std::sync::LazyLock;

use super::data::{ALL_TOPICS, QUESTIONS, Question, TOPICS};

#[derive(Clone, PartialEq)]
pub struct MarkedPart {
    pub text: String,
    pub is_match: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Hit {
    pub question: &'static Question,
    pub in_question: bool,
    pub in_answer: bool,
}

struct Folded {
    text: String,
    /// For each byte of the folded text, where its source character starts and ends in the
    /// original text.
    starts: Vec<usize>,
    ends: Vec<usize>,
}

#[derive(Clone, Copy)]
struct Range {
    start: usize,
    end: usize,
}

struct Indexed {
    question: &'static Question,
    question_text: String,
    answer_text: String,
}

/// The combining accents an accented letter splits into once decomposed.
const COMBINING_MARKS: RangeInclusive<char> = '\u{0300}'..='\u{036f}';

/// One letter matches half the list, so a word counts from two letters.
const MIN_WORD_LENGTH: usize = 2;

/// The lowercase letter under a common Latin accent, as the decomposed letter without its marks.
fn base_letter_of(character: char) -> char {
    match character {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'č' => 'c',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
        'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' => 'i',
        'ñ' | 'ń' | 'ň' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ō' | 'ő' => 'o',
        'ś' | 'š' => 's',
        'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => 'u',
        'ý' | 'ÿ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        _ => character,
    }
}

/// The character in lowercase without its accents, so `É` and `e` match.
fn folded_char_of(character: char) -> String {
    let mut folded = String::new();
    for lower in character.to_lowercase() {
        let is_mark = COMBINING_MARKS.contains(&lower);
        if is_mark {
            continue;
        }
        let base = base_letter_of(lower);
        folded.push(base);
    }
    folded
}

fn folded_of(text: &str) -> Folded {
    let mut folded = Folded {
        text: String::new(),
        starts: Vec::new(),
        ends: Vec::new(),
    };
    for (start, character) in text.char_indices() {
        let end = start + character.len_utf8();
        let part = folded_char_of(character);
        for _ in 0..part.len() {
            folded.starts.push(start);
            folded.ends.push(end);
        }
        folded.text.push_str(&part);
    }
    folded
}

fn is_word(piece: &&str) -> bool {
    let length = piece.chars().count();
    length >= MIN_WORD_LENGTH
}

pub fn words_of(query: &str) -> Vec<String> {
    let folded = folded_of(query);
    let pieces = folded.text.split_whitespace();
    let words = pieces.filter(is_word);
    words.map(str::to_string).collect()
}

fn indexed_of(question: &'static Question) -> Indexed {
    let question_text = folded_of(question.question).text;
    let answer_text = folded_of(question.answer).text;
    Indexed {
        question,
        question_text,
        answer_text,
    }
}

fn index_of_questions() -> Vec<Indexed> {
    let index = QUESTIONS.iter().map(indexed_of);
    index.collect()
}

static INDEX: LazyLock<Vec<Indexed>> = LazyLock::new(index_of_questions);

fn holds_word(entry: &Indexed, word: &str) -> bool {
    let in_question = entry.question_text.contains(word);
    let in_answer = entry.answer_text.contains(word);
    in_question || in_answer
}

fn hit_of(entry: &Indexed, words: &[String]) -> Option<Hit> {
    let holds_every_word = words.iter().all(|word| holds_word(entry, word));
    if !holds_every_word {
        return None;
    }
    let in_question = words
        .iter()
        .any(|word| entry.question_text.contains(word.as_str()));
    let in_answer = words
        .iter()
        .any(|word| entry.answer_text.contains(word.as_str()));
    Some(Hit {
        question: entry.question,
        in_question,
        in_answer,
    })
}

pub fn hits_of(query: &str) -> Vec<Hit> {
    let words = words_of(query);
    let hits = INDEX.iter().filter_map(|entry| hit_of(entry, &words));
    hits.collect()
}

pub fn in_topic(hits: &[Hit], topic: &str) -> Vec<Hit> {
    if topic == ALL_TOPICS {
        return hits.to_vec();
    }
    let in_topic = hits.iter().filter(|hit| hit.question.topic == topic);
    in_topic.copied().collect()
}

/// How many hits each topic holds, in the order of `TOPICS`.
pub fn topic_counts_of(hits: &[Hit]) -> Vec<usize> {
    let counts = TOPICS.iter().map(|topic| in_topic(hits, topic.id).len());
    counts.collect()
}

fn ranges_of_word(folded: &Folded, word: &str) -> Vec<Range> {
    let mut ranges = Vec::new();
    let mut found = folded.text.find(word);
    while let Some(from) = found {
        let after = from + word.len();
        let last = after - 1;
        let start = folded.starts[from];
        let end = folded.ends[last];
        ranges.push(Range { start, end });
        let rest = &folded.text[after..];
        let next = rest.find(word);
        found = next.map(|offset| after + offset);
    }
    ranges
}

fn merged_ranges(ranges: &[Range]) -> Vec<Range> {
    let mut sorted = ranges.to_vec();
    sorted.sort_by_key(|range| range.start);
    let mut merged: Vec<Range> = Vec::new();
    for range in sorted {
        if let Some(previous) = merged.last_mut() {
            let overlaps = range.start <= previous.end;
            if overlaps {
                previous.end = previous.end.max(range.end);
                continue;
            }
        }
        merged.push(range);
    }
    merged
}

fn part_of(text: &str, is_match: bool) -> MarkedPart {
    MarkedPart {
        text: text.to_string(),
        is_match,
    }
}

/// The text cut into plain and matching parts, with accents and case ignored by the match.
pub fn marked_parts_of(text: &str, words: &[String]) -> Vec<MarkedPart> {
    let folded = folded_of(text);
    let ranges = words
        .iter()
        .flat_map(|word| ranges_of_word(&folded, word))
        .collect::<Vec<_>>();
    let mut parts = Vec::new();
    let mut cursor = 0;
    for range in merged_ranges(&ranges) {
        if range.start > cursor {
            let plain = &text[cursor..range.start];
            parts.push(part_of(plain, false));
        }
        let matched = &text[range.start..range.end];
        parts.push(part_of(matched, true));
        cursor = range.end;
    }
    if cursor < text.len() {
        let rest = &text[cursor..];
        parts.push(part_of(rest, false));
    }
    parts
}

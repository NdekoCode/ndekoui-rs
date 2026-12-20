use std::cmp::Ordering;
use std::sync::LazyLock;

use super::data::{IndexedPage, PAGES, PageType};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeFilter {
    All,
    Of(PageType),
}

#[derive(Clone, PartialEq)]
pub struct MarkedPart {
    pub text: String,
    pub is_match: bool,
}

#[derive(Clone, Copy)]
struct Range {
    start: usize,
    end: usize,
}

struct Scored {
    page: &'static IndexedPage,
    order: usize,
    score: usize,
}

/// A single letter matches nearly every page, so a word counts from two letters.
const MIN_WORD_LENGTH: usize = 2;

/// Corrections stay close to what was typed: at most two letters off.
const MAX_DISTANCE: usize = 2;

/// The words a correction can offer start at four letters.
const MIN_VOCABULARY_LENGTH: usize = 4;

/// The words of every page, in the order they first appear.
static VOCABULARY: LazyLock<Vec<String>> = LazyLock::new(vocabulary_of);

fn is_word(piece: &&str) -> bool {
    let length = piece.chars().count();
    length >= MIN_WORD_LENGTH
}

pub fn words_of(query: &str) -> Vec<String> {
    let lowered = query.to_lowercase();
    let pieces = lowered.split_whitespace();
    let words = pieces.filter(is_word);
    words.map(str::to_string).collect()
}

fn ranges_of_word(lowered: &str, word: &str) -> Vec<Range> {
    let mut ranges = Vec::new();
    let mut found = lowered.find(word);
    while let Some(start) = found {
        let end = start + word.len();
        ranges.push(Range { start, end });
        let rest = &lowered[end..];
        let next = rest.find(word);
        found = next.map(|offset| end + offset);
    }
    ranges
}

fn merged_ranges(ranges: &[Range]) -> Vec<Range> {
    let mut sorted = ranges.to_vec();
    sorted.sort_by_key(|range| range.start);
    let mut merged: Vec<Range> = Vec::new();
    for range in sorted {
        if let Some(last) = merged.last_mut() {
            let overlaps = range.start <= last.end;
            if overlaps {
                last.end = last.end.max(range.end);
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

pub fn marked_parts_of(text: &str, words: &[String]) -> Vec<MarkedPart> {
    let lowered = text.to_lowercase();
    let ranges = words
        .iter()
        .flat_map(|word| ranges_of_word(&lowered, word))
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

/// Every word must be on the page; the words in its title count twice.
fn score_of(page: &IndexedPage, words: &[String]) -> usize {
    let title = page.title.to_lowercase();
    let excerpt = page.excerpt.to_lowercase();
    let text = format!("{title} {excerpt}");
    let is_match = words.iter().all(|word| text.contains(word.as_str()));
    if !is_match {
        return 0;
    }
    let in_title = words.iter().filter(|word| title.contains(word.as_str()));
    1 + in_title.count()
}

fn by_score_then_order(first: &Scored, second: &Scored) -> Ordering {
    let by_score = second.score.cmp(&first.score);
    if by_score != Ordering::Equal {
        return by_score;
    }
    first.order.cmp(&second.order)
}

/// The pages that hold every typed word, the ones that say it in their title first.
pub fn matches_of(query: &str) -> Vec<&'static IndexedPage> {
    let words = words_of(query);
    if words.is_empty() {
        return Vec::new();
    }
    let scored = PAGES.iter().enumerate().map(|(order, page)| Scored {
        page,
        order,
        score: score_of(page, &words),
    });
    let mut matching = scored.filter(|entry| entry.score > 0).collect::<Vec<_>>();
    matching.sort_by(by_score_then_order);
    matching.into_iter().map(|entry| entry.page).collect()
}

fn is_of(page: &IndexedPage, filter: TypeFilter) -> bool {
    match filter {
        TypeFilter::All => true,
        TypeFilter::Of(kind) => page.kind == kind,
    }
}

pub fn of_type(matches: &[&'static IndexedPage], filter: TypeFilter) -> Vec<&'static IndexedPage> {
    let kept = matches.iter().filter(|page| is_of(page, filter));
    kept.copied().collect()
}

pub fn count_of_type(matches: &[&'static IndexedPage], filter: TypeFilter) -> usize {
    let kept = matches.iter().filter(|page| is_of(page, filter));
    kept.count()
}

fn is_vocabulary_word(piece: &&str) -> bool {
    piece.len() >= MIN_VOCABULARY_LENGTH
}

fn is_not_letter(character: char) -> bool {
    !character.is_ascii_lowercase()
}

fn vocabulary_of() -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for page in PAGES {
        let text = format!("{} {}", page.title, page.excerpt);
        let lowered = text.to_lowercase();
        let pieces = lowered.split(is_not_letter);
        for piece in pieces.filter(is_vocabulary_word) {
            let is_known = words.iter().any(|word| word == piece);
            if !is_known {
                words.push(piece.to_string());
            }
        }
    }
    words
}

fn cost_of(is_same: bool) -> usize {
    if is_same {
        return 0;
    }
    1
}

/// How many letters to add, remove or change to turn one word into the other.
fn distance_between(first: &str, second: &str) -> usize {
    let first: Vec<char> = first.chars().collect();
    let second: Vec<char> = second.chars().collect();
    let mut previous: Vec<usize> = (0..=second.len()).collect();
    for row in 1..=first.len() {
        let mut current = vec![row];
        for column in 1..=second.len() {
            let is_same = first[row - 1] == second[column - 1];
            let cost = cost_of(is_same);
            let removal = previous[column] + 1;
            let insertion = current[column - 1] + 1;
            let change = previous[column - 1] + cost;
            let shorter = removal.min(insertion);
            let least = shorter.min(change);
            current.push(least);
        }
        previous = current;
    }
    previous[second.len()]
}

fn closest_word_of(word: &str) -> String {
    let mut best = word.to_string();
    let mut best_distance = MAX_DISTANCE + 1;
    for candidate in VOCABULARY.iter() {
        let distance = distance_between(word, candidate);
        if distance < best_distance {
            best = candidate.clone();
            best_distance = distance;
        }
    }
    best
}

/// The query with each word swapped for the closest word the pages use, when one is close enough.
pub fn correction_of(query: &str) -> Option<String> {
    let words = words_of(query);
    if words.is_empty() {
        return None;
    }
    let corrected: Vec<String> = words.iter().map(|word| closest_word_of(word)).collect();
    let correction = corrected.join(" ");
    let original = words.join(" ");
    if correction == original {
        return None;
    }
    Some(correction)
}

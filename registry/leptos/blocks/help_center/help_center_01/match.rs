use std::cmp::Ordering;

use super::data::{ARTICLES, Article, CategoryId};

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
    article: &'static Article,
    order: usize,
    score: usize,
}

/// A single letter matches half the help center, so a word counts from two letters.
const MIN_WORD_LENGTH: usize = 2;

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

/// Every typed word must be found in the title or in the other words people use for it.
fn score_of(article: &Article, words: &[String]) -> usize {
    let title = article.title.to_lowercase();
    let haystack = format!("{title} {}", article.terms);
    let is_match = words.iter().all(|word| haystack.contains(word.as_str()));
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

/// Articles that hold every typed word, the ones that say it in their title first.
pub fn matches_of(query: &str) -> Vec<&'static Article> {
    let words = words_of(query);
    if words.is_empty() {
        return Vec::new();
    }
    let scored = ARTICLES.iter().enumerate().map(|(order, article)| Scored {
        article,
        order,
        score: score_of(article, &words),
    });
    let mut matching = scored.filter(|entry| entry.score > 0).collect::<Vec<_>>();
    matching.sort_by(by_score_then_order);
    matching.into_iter().map(|entry| entry.article).collect()
}

pub fn total_in(category: CategoryId) -> usize {
    let in_category = ARTICLES
        .iter()
        .filter(|article| article.category == category);
    in_category.count()
}

pub fn count_in(matches: &[&'static Article], category: CategoryId) -> usize {
    let in_category = matches
        .iter()
        .filter(|article| article.category == category);
    in_category.count()
}

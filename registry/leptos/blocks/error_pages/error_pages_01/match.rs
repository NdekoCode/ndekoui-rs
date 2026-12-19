use std::cmp::Ordering;

use super::data::SitePage;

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
    page: &'static SitePage,
    order: usize,
    score: usize,
}

/// A single letter matches half the site, so a word counts from two letters.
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

fn ranges_of(text: &str, words: &[String]) -> Vec<Range> {
    let lowered = text.to_lowercase();
    let ranges = words
        .iter()
        .flat_map(|word| ranges_of_word(&lowered, word))
        .collect::<Vec<_>>();
    merged_ranges(&ranges)
}

fn part_of(text: &str, is_match: bool) -> MarkedPart {
    MarkedPart {
        text: text.to_string(),
        is_match,
    }
}

pub fn marked_parts_of(text: &str, words: &[String]) -> Vec<MarkedPart> {
    let mut parts = Vec::new();
    let mut cursor = 0;
    for range in ranges_of(text, words) {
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

fn score_of(page: &SitePage, words: &[String]) -> usize {
    let lowered = page.title.to_lowercase();
    let found = words.iter().filter(|word| lowered.contains(word.as_str()));
    found.count()
}

fn by_score_then_order(first: &Scored, second: &Scored) -> Ordering {
    let by_score = second.score.cmp(&first.score);
    if by_score != Ordering::Equal {
        return by_score;
    }
    first.order.cmp(&second.order)
}

/// Pages whose title holds the most typed words come first; ties keep the order of the site.
pub fn suggestions_of(
    pages: &'static [SitePage],
    query: &str,
    limit: usize,
) -> Vec<&'static SitePage> {
    let words = words_of(query);
    if words.is_empty() {
        return Vec::new();
    }
    let scored = pages.iter().enumerate().map(|(order, page)| Scored {
        page,
        order,
        score: score_of(page, &words),
    });
    let mut matching = scored.filter(|entry| entry.score > 0).collect::<Vec<_>>();
    matching.sort_by(by_score_then_order);
    let best = matching.into_iter().take(limit);
    best.map(|entry| entry.page).collect()
}

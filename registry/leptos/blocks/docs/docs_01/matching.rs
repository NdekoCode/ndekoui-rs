use super::data::NavItem;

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

/// A single letter matches nearly every page, so a word counts from two letters.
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

fn holds_every_word(item: &NavItem, words: &[String]) -> bool {
    let title = item.title.to_lowercase();
    words.iter().all(|word| title.contains(word.as_str()))
}

/// The pages of a section whose title holds every typed word, or all of them without a search.
pub fn items_matching(items: &'static [NavItem], words: &[String]) -> Vec<&'static NavItem> {
    if words.is_empty() {
        return items.iter().collect();
    }
    let matching = items.iter().filter(|item| holds_every_word(item, words));
    matching.collect()
}

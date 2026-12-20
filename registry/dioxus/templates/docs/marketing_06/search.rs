use super::data::INSTALL_SEARCH_TEXT;
use super::pages::{Block, DocPage, PAGES, PageId};

#[derive(Clone, PartialEq)]
pub struct SearchEntry {
    pub page_id: PageId,
    pub heading_id: Option<&'static str>,
    pub title: &'static str,
    pub crumb: String,
    pub text: String,
}

#[derive(Clone, PartialEq)]
pub struct SearchResult {
    pub entry: SearchEntry,
    pub snippet: String,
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

/// A single letter matches nearly every page, so a word counts from two letters.
const MIN_WORD_LENGTH: usize = 2;

const MAX_RESULTS: usize = 6;

const SNIPPET_BEFORE: usize = 36;

const SNIPPET_LENGTH: usize = 116;

fn plain_of(text: &str) -> String {
    text.replace('`', "")
}

fn text_of_block(block: &Block) -> String {
    match block {
        Block::Text { text } => plain_of(text),
        Block::List { items } => {
            let joined = items.join(". ");
            plain_of(&joined)
        }
        Block::Code { code } => plain_of(code),
        Block::Callout { text, .. } => plain_of(text),
        Block::Install => INSTALL_SEARCH_TEXT.to_string(),
        Block::Table { rows, .. } => {
            let rows = rows.iter().map(|row| row.join(", "));
            let rows = rows.collect::<Vec<_>>();
            rows.join(". ")
        }
        Block::Links { links } => {
            let labels = links.iter().map(|link| link.label);
            let labels = labels.collect::<Vec<_>>();
            labels.join(". ")
        }
    }
}

fn entries_of_page(page: &'static DocPage) -> Vec<SearchEntry> {
    let page_entry = SearchEntry {
        page_id: page.id,
        heading_id: None,
        title: page.title,
        crumb: page.category.to_string(),
        text: page.lead.to_string(),
    };
    let mut entries = vec![page_entry];
    for section in page.sections {
        let texts = section.blocks.iter().map(text_of_block);
        let texts = texts.collect::<Vec<_>>();
        let entry = SearchEntry {
            page_id: page.id,
            heading_id: Some(section.id),
            title: section.title,
            crumb: format!("{} / {}", page.category, page.title),
            text: texts.join(" "),
        };
        entries.push(entry);
    }
    entries
}

fn entries() -> Vec<SearchEntry> {
    let entries = PAGES.iter().flat_map(entries_of_page);
    entries.collect()
}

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

fn score_of(entry: &SearchEntry, words: &[String]) -> u32 {
    let title = entry.title.to_lowercase();
    let text = entry.text.to_lowercase();
    let mut score = 0;
    for word in words {
        let is_in_title = title.contains(word.as_str());
        let is_in_text = text.contains(word.as_str());
        let is_missing = !is_in_title && !is_in_text;
        if is_missing {
            return 0;
        }
        if is_in_title {
            score += 3;
        }
        if is_in_text {
            score += 1;
        }
    }
    score
}

fn first_match_of(lowered: &str, words: &[String]) -> Option<usize> {
    let found = words.iter().filter_map(|word| lowered.find(word.as_str()));
    found.min()
}

fn ellipsis_if(is_cut: bool) -> &'static str {
    if is_cut {
        return "…";
    }
    ""
}

/// Where the snippet starts: a little before the first match, or at the start of the text.
fn snippet_start_of(first: Option<usize>) -> usize {
    let Some(first) = first else {
        return 0;
    };
    first.saturating_sub(SNIPPET_BEFORE)
}

fn snippet_of(text: &str, words: &[String]) -> String {
    let lowered = text.to_lowercase();
    let first = first_match_of(&lowered, words);
    let start = snippet_start_of(first);
    let wanted_end = start + SNIPPET_LENGTH;
    let end = text.len().min(wanted_end);
    let slice = text.get(start..end).unwrap_or_default();
    let slice = slice.trim();
    let before = ellipsis_if(start > 0);
    let after = ellipsis_if(end < text.len());
    format!("{before}{slice}{after}")
}

struct Scored {
    entry: SearchEntry,
    score: u32,
}

fn scored_of(entry: SearchEntry, words: &[String]) -> Scored {
    let score = score_of(&entry, words);
    Scored { entry, score }
}

fn result_of(scored: Scored, words: &[String]) -> SearchResult {
    let snippet = snippet_of(&scored.entry.text, words);
    SearchResult {
        entry: scored.entry,
        snippet,
    }
}

pub fn search_of(query: &str) -> Vec<SearchResult> {
    let words = words_of(query);
    if words.is_empty() {
        return Vec::new();
    }
    let entries = entries();
    let scored = entries.into_iter().map(|entry| scored_of(entry, &words));
    let matching = scored.filter(|scored| scored.score > 0);
    let mut matching = matching.collect::<Vec<_>>();
    // A stable sort, as JavaScript's, keeps the page order between equal scores.
    matching.sort_by_key(|scored| std::cmp::Reverse(scored.score));
    let kept = matching.into_iter().take(MAX_RESULTS);
    let results = kept.map(|scored| result_of(scored, &words));
    results.collect()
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

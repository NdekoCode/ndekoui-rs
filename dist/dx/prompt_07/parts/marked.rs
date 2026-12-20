//! The parts of a text that match a search, marked.

use dioxus::prelude::*;

const MARK: &str = "bg-warning/25 text-foreground rounded-[3px] px-px";

#[derive(Clone, PartialEq)]
pub struct TextPiece {
    pub text: String,
    pub is_match: bool,
}

/// The text in lower case with its byte offsets kept, so a match found in
/// it sits at the same place in the text.
fn folded_of(text: &str) -> String {
    let lowered = text.to_lowercase();
    if lowered.len() == text.len() {
        return lowered;
    }
    text.to_ascii_lowercase()
}

/// The text cut into the parts that match `query`, ignoring case, and the
/// parts between them.
pub fn pieces_of(text: &str, query: &str) -> Vec<TextPiece> {
    let needle = folded_of(query.trim());
    if needle.is_empty() {
        let whole = TextPiece {
            text: text.to_string(),
            is_match: false,
        };
        return vec![whole];
    }
    let haystack = folded_of(text);
    let mut pieces = Vec::new();
    let mut cursor = 0;
    while let Some(offset) = haystack[cursor..].find(&needle) {
        let found = cursor + offset;
        let match_end = found + needle.len();
        let before = &text[cursor..found];
        if !before.is_empty() {
            let piece = TextPiece {
                text: before.to_string(),
                is_match: false,
            };
            pieces.push(piece);
        }
        let matched = TextPiece {
            text: text[found..match_end].to_string(),
            is_match: true,
        };
        pieces.push(matched);
        cursor = match_end;
    }
    let rest = &text[cursor..];
    if !rest.is_empty() {
        let piece = TextPiece {
            text: rest.to_string(),
            is_match: false,
        };
        pieces.push(piece);
    }
    pieces
}

/// Whether `text` holds `query`, ignoring case; an empty query matches.
pub fn includes_query(text: &str, query: &str) -> bool {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    let haystack = text.to_lowercase();
    haystack.contains(&needle)
}

#[component]
fn MarkedPiece(piece: TextPiece) -> Element {
    if piece.is_match {
        return rsx! {
            mark { class: MARK, "{piece.text}" }
        };
    }
    rsx! {
        span { "{piece.text}" }
    }
}

/// `text` with the parts that match `query` marked.
#[component]
pub fn Marked(text: String, query: String) -> Element {
    let pieces = pieces_of(&text, &query);
    rsx! {
        for (index, piece) in pieces.into_iter().enumerate() {
            MarkedPiece { key: "{index}", piece }
        }
    }
}

use leptos::prelude::*;

const MARK: &str = "bg-warning/25 text-foreground rounded-[3px] px-px";

#[derive(Clone, PartialEq)]
pub struct TextPiece {
    pub text: String,
    pub is_match: bool,
}

fn folded_of(text: &str) -> String {
    let lowered = text.to_lowercase();
    if lowered.len() == text.len() {
        return lowered;
    }
    text.to_ascii_lowercase()
}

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

pub fn includes_query(text: &str, query: &str) -> bool {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    let haystack = text.to_lowercase();
    haystack.contains(&needle)
}

fn piece_view(piece: TextPiece) -> AnyView {
    if piece.is_match {
        return view! { <mark class=MARK>{piece.text}</mark> }.into_any();
    }
    view! { <span>{piece.text}</span> }.into_any()
}

#[component]
pub fn Marked(#[prop(into)] text: String, #[prop(into)] query: Signal<String>) -> impl IntoView {
    move || {
        let pieces = pieces_of(&text, &query.get());
        let views = pieces.into_iter().map(piece_view);
        views.collect_view()
    }
}

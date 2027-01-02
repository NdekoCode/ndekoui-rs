use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

fn mark_look() -> Look {
    Look::new()
        .bg(theme().warning.opacity(0.25))
        .text_color(theme().foreground)
        .rounded(px(3.0))
        .px_px()
}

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

fn piece_view(piece: TextPiece) -> AnyElement {
    let mut look = Look::new();
    if piece.is_match {
        look = mark_look();
    }
    div().look(look).child(piece.text).into_any_element()
}

pub struct Marked {
    key: Key,
    text: String,
    query: String,
}

component!(Marked);
ndekoui_gpui::default_new!(Marked);

#[allow(dead_code)]
impl Marked {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            query: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }
}

impl RenderOnce for Marked {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, query, .. } = self;

        let pieces = pieces_of(&text, &query);
        html::sentence().children(pieces.into_iter().map(piece_view))
    }
}

use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::library::{hit_look, pieces_of};

pub struct MarkedText {
    key: Key,
    text: String,
    query: String,
}

component!(MarkedText);
ndekoui_gpui::default_new!(MarkedText);

#[allow(dead_code)]
impl MarkedText {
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

impl RenderOnce for MarkedText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, query, .. } = self;

        let pieces = pieces_of(&text, &query).into_iter();
        html::sentence().children(pieces.map(|piece| {
            if piece.is_hit {
                return div().look(hit_look()).child(piece.text).into_any_element();
            }
            SharedString::from(piece.text).into_any_element()
        }))
    }
}

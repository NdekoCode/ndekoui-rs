use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::prelude::*;

use super::search::{MarkedPart, marked_parts_of};

fn mark_look() -> Look {
    Look::new()
        .rounded(px(3.0))
        .bg(theme().primary.opacity(0.15))
}

fn part_of(part: MarkedPart) -> AnyElement {
    if part.is_match {
        return div()
            .look(mark_look())
            .child(part.text.clone())
            .into_any_element();
    }
    SharedString::from(part.text.clone()).into_any_element()
}

pub struct MarkedText {
    key: Key,
    text: &'static str,
    words: Vec<String>,
}

roots!(MarkedText);

#[allow(dead_code)]
impl MarkedText {
    #[track_caller]
    pub fn new(words: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            text: "",
            words,
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }
}

impl RenderRoots for MarkedText {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { text, words, .. } = self;

        let parts = marked_parts_of(text, &words);
        Roots::new().children(parts.into_iter().map(|part| part_of(part)))
    }
}

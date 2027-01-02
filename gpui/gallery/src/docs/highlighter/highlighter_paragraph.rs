use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::highlighter::{Highlighter, HighlighterAction};

pub struct HighlighterParagraph {
    key: Key,
}

component!(HighlighterParagraph);
ndekoui_gpui::default_new!(HighlighterParagraph);

#[allow(dead_code)]
impl HighlighterParagraph {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HighlighterParagraph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        html::inline()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .max_w(rems(28.0))
                    .text_base()
                    .line_height(relative(1.625)),
            )
            .child("The weekly digest collects ")
            .child(
                Highlighter::new()
                    .child("every decision made in review")
                    .inline(window, cx),
            )
            .child(", so the people who missed the meeting can ")
            .child(
                Highlighter::new()
                    .action(HighlighterAction::Underline)
                    .delay(0.6)
                    .child("catch up in five minutes")
                    .inline(window, cx),
            )
            .child(".")
    }
}

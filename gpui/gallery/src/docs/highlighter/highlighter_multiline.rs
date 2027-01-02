use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::highlighter::{Highlighter, HighlighterTone};

pub struct HighlighterMultiline {
    key: Key,
}

component!(HighlighterMultiline);
ndekoui_gpui::default_new!(HighlighterMultiline);

#[allow(dead_code)]
impl HighlighterMultiline {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HighlighterMultiline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        html::inline()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .max_w(px(260.0))
                    .text_base()
                    .line_height(relative(1.625)),
            )
            .child("Before you merge, ")
            .child(
                Highlighter::new()
                    .tone(HighlighterTone::Primary)
                    .duration(1.4)
                    .child(
                        "check that every screen still reads well in the dark theme and at the smallest phone width",
                    ).inline(window, cx),
            )
            .child(".")
    }
}

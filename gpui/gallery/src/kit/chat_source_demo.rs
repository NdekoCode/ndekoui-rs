use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_source::{Source, SourceContent, SourceTrigger};

pub struct SourceDemo {
    key: Key,
}

component!(SourceDemo);
ndekoui_gpui::default_new!(SourceDemo);

#[allow(dead_code)]
impl SourceDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SourceDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        html::inline()
            .look(Look::new().max_w_80().text_sm().line_height(relative(1.625)))
            .child("Workspace tokens now get 120 requests a minute ")
            .child(
                Source::new()
                    .href("https://docs.example.com/rate-limits")
                    .child(SourceTrigger::new().label("1"))
                    .child(
                        SourceContent::new()
                            .title("Rate limits")
                            .description(
                                "Requests per minute for each kind of token, and what happens past the limit.",
                            ),
                    ),
            )
            .child(" and pagination moved to cursors ")
            .child(
                Source::new()
                    .href("https://changelog.example.com/2-4")
                    .child(SourceTrigger::new().show_mark(true))
                    .child(
                        SourceContent::new()
                            .title("Changelog 2.4")
                            .description(
                                "Cursor pagination, a new comment endpoint and higher rate limits.",
                            ),
                    ),
            )
    }
}

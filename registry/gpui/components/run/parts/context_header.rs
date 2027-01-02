use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;

use super::context::{ContextBudget, LEVEL_LABELS, level_of, used_tokens_of};
use super::token_count::TokenCount;

#[allow(dead_code)]
pub struct ContextHeader {
    key: Key,
    budget: ContextBudget,
    title_id: String,
    title: String,
}

component!(ContextHeader);

#[allow(dead_code)]
impl ContextHeader {
    #[track_caller]
    pub fn new(budget: ContextBudget) -> Self {
        Self {
            key: Key::here(),
            budget,
            title_id: String::new(),
            title: String::from("Context"),
        }
    }

    pub fn title_id(mut self, title_id: impl Into<String>) -> Self {
        self.title_id = title_id.into();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }
}

impl RenderOnce for ContextHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { budget, title, .. } = self;

        let used = used_tokens_of(&budget);
        let level = level_of(&budget);
        let labels: Vec<String> = LEVEL_LABELS
            .iter()
            .map(|label| (*label).to_string())
            .collect();
        let word_look = cn([
            Look::new().text_xs().line_height(rems(1.0)).transition(
                Moves::COLORS,
                200,
                Curve::Default,
            ),
            level.tone(),
        ]);
        div()
            .look(Look::new().flex().items_start().justify_between().gap_3())
            .child(
                div()
                    .look(Look::new().min_w_0())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(word_look)
                            .child(WordRoll::new().text(level.word()).labels(labels)),
                    ),
            )
            .child(
                html::inline()
                    .look(Look::new().text_size(px(13.0)).tabular())
                    .child(
                        TokenCount::new()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .tokens(used),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(" of ")
                            .child(TokenCount::new().tokens(budget.limit)),
                    ),
            )
    }
}

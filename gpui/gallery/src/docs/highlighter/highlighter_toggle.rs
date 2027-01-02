use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::highlighter::{Highlighter, HighlighterAction, HighlighterTone};
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn button_label_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "Hide the edits";
    }
    "Show the edits"
}

pub struct HighlighterToggle {
    key: Key,
}

component!(HighlighterToggle);
ndekoui_gpui::default_new!(HighlighterToggle);

#[allow(dead_code)]
impl HighlighterToggle {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HighlighterToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_shown = use_signal(window, cx, || false);
        let shown = is_shown();

        div()
            .look(
                Look::new()
                    .flex()
                    .max_w_96()
                    .flex_col()
                    .items_start()
                    .gap_5(),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_base()
                            .line_height(relative(1.625)),
                    )
                    .child("The launch moves from ")
                    .child(
                        Highlighter::new()
                            .action(HighlighterAction::Strike)
                            .tone(HighlighterTone::Destructive)
                            .show(shown)
                            .child("Thursday")
                            .inline(window, cx),
                    )
                    .child(" to ")
                    .child(
                        Highlighter::new()
                            .action(HighlighterAction::Box)
                            .show(shown)
                            .delay(0.3)
                            .child("Friday at 10:00")
                            .inline(window, cx),
                    )
                    .child(", after the pricing review."),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .aria_pressed(shown)
                    .on_click(move |_| is_shown.toggle())
                    .child(WordRoll::new().text(button_label_of(shown))),
            )
    }
}

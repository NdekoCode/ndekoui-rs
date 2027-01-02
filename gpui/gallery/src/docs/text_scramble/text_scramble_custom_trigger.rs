use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::text_scramble::{TextScramble, TextScrambleAs};

pub struct TextScrambleCustomTrigger {
    key: Key,
}

component!(TextScrambleCustomTrigger);
ndekoui_gpui::default_new!(TextScrambleCustomTrigger);

#[allow(dead_code)]
impl TextScrambleCustomTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextScrambleCustomTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_triggered = use_signal(window, cx, || false);

        html::anchor()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .transition(Moves::COLORS, 150, Curve::Default)
                    .hover(|look| look.text_color(theme().foreground)),
            )
            .href("#")
            .child(
                TextScramble::new()
                    .look(Look::new().text_sm().line_height(rems(1.25)))
                    .text("The Harbor Lane Trio: Morning tide")
                    .r#as(TextScrambleAs::Span)
                    .speed(0.01)
                    .trigger(is_triggered())
                    .on_hover_start(move |()| is_triggered.set(true))
                    .on_scramble_complete(move |()| is_triggered.set(false)),
            )
    }
}

use ndekoui_gpui::prelude::*;

use crate::components::core::text_scramble::TextScramble;

const CAPITALS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

pub struct TextScrambleBasic {
    key: Key,
}

component!(TextScrambleBasic);
ndekoui_gpui::default_new!(TextScrambleBasic);

#[allow(dead_code)]
impl TextScrambleBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextScrambleBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextScramble::new()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .font_family(MONO)
                    .text_sm()
                    .line_height(rems(1.25)),
            )
            .text("BOOKING CONFIRMED")
            .character_set(CAPITALS)
    }
}

use ndekoui_gpui::prelude::*;

use crate::components::core::text_scramble::TextScramble;

pub struct TextScrambleCustomCharacterDuration {
    key: Key,
}

component!(TextScrambleCustomCharacterDuration);
ndekoui_gpui::default_new!(TextScrambleCustomCharacterDuration);

#[allow(dead_code)]
impl TextScrambleCustomCharacterDuration {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextScrambleCustomCharacterDuration {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextScramble::new()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .font_family(MONO)
                    .text_sm()
                    .line_height(rems(1.25)),
            )
            .text("Syncing your workspace...")
            .duration(1.2)
            .character_set(". ")
    }
}

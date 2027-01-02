use ndekoui_gpui::prelude::*;

use crate::components::core::text_roll::TextRoll;

pub struct TextRollBasic {
    key: Key,
}

component!(TextRollBasic);
ndekoui_gpui::default_new!(TextRollBasic);

#[allow(dead_code)]
impl TextRollBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextRollBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextRoll::new()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .text_size(rems(2.25))
                    .line_height(rems(2.5)),
            )
            .text("ndekoui")
    }
}

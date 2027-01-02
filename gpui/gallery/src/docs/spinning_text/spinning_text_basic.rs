use ndekoui_gpui::prelude::*;

use crate::components::core::spinning_text::SpinningText;

pub struct SpinningTextBasic {
    key: Key,
}

component!(SpinningTextBasic);
ndekoui_gpui::default_new!(SpinningTextBasic);

#[allow(dead_code)]
impl SpinningTextBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SpinningTextBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        SpinningText::new()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .line_height(relative(1.0))
                    .font_weight(FontWeight::MEDIUM),
            )
            .text("pre-order • pre-order • pre-order • ")
            .radius(5.0)
            .font_size(1.2)
    }
}

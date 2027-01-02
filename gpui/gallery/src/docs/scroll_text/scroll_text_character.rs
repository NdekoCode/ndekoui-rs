use ndekoui_gpui::prelude::*;

use crate::components::core::scroll_text::{ScrollText, ScrollTextMode, ScrollTextTag};

pub struct ScrollTextCharacter {
    key: Key,
}

component!(ScrollTextCharacter);
ndekoui_gpui::default_new!(ScrollTextCharacter);

#[allow(dead_code)]
impl ScrollTextCharacter {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollTextCharacter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().justify_center().px_6().py_16())
            .child(
                ScrollText::new()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .max_w(rems(28.0))
                            .text_center()
                            .text_size(rems(2.25))
                            .line_height(rems(2.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .balance(),
                    )
                    .r#as(ScrollTextTag::H2)
                    .mode(ScrollTextMode::Character)
                    .text("Ship the small version on Friday"),
            )
    }
}

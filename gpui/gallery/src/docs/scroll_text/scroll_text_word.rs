use ndekoui_gpui::prelude::*;

use crate::components::core::scroll_text::ScrollText;

pub struct ScrollTextWord {
    key: Key,
}

component!(ScrollTextWord);
ndekoui_gpui::default_new!(ScrollTextWord);

#[allow(dead_code)]
impl ScrollTextWord {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollTextWord {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().justify_center().px_6().py_16())
            .child(
                ScrollText::new()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .max_w(rems(32.0))
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::MEDIUM)
                            .balance(),
                    )
                    .text(
                        "A board should answer one question before lunch: who is waiting on whom. Everything else on the screen is there to help you act on that answer.",
                    ),
            )
    }
}

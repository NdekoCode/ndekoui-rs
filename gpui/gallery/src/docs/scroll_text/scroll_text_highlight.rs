use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::scroll_text::{ScrollText, ScrollTextMode, ScrollTextTag};

pub struct ScrollTextHighlight {
    key: Key,
}

component!(ScrollTextHighlight);
ndekoui_gpui::default_new!(ScrollTextHighlight);

#[allow(dead_code)]
impl ScrollTextHighlight {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollTextHighlight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().justify_center().px_6().py_16())
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .max_w(rems(32.0))
                            .text_xl()
                            .line_height(relative(1.625)),
                    )
                    .child("Most handoffs stall for the same reason. ")
                    .child(
                        ScrollText::new()
                            .look(Look::new().text_color(theme().foreground))
                            .r#as(ScrollTextTag::Span)
                            .mode(ScrollTextMode::Highlight)
                            .text("The next person never learns that the work is ready for them.")
                            .inline(window, cx),
                    )
                    .child(" A status that changes on its own closes that gap."),
            )
    }
}

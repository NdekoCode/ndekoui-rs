use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

pub struct Textarea06 {
    key: Key,
}

component!(Textarea06);
ndekoui_gpui::default_new!(Textarea06);

#[allow(dead_code)]
impl Textarea06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Feedback"))
            .child(
                Textarea::new()
                    .id(id)
                    .placeholder("Leave a comment")
                    .default_value("Hello!")
                    .aria_invalid(true),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().destructive_ink)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Write at least 10 characters so we can act on it."),
            )
    }
}

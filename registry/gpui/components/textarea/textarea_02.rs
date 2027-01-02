use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

pub struct Textarea02 {
    key: Key,
}

component!(Textarea02);
ndekoui_gpui::default_new!(Textarea02);

#[allow(dead_code)]
impl Textarea02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(
                Label::new()
                    .look(Look::new().gap_1())
                    .r#for(id.clone())
                    .child("Message")
                    .child(
                        div()
                            .look(Look::new().text_color(theme().destructive_ink))
                            .data("aria-hidden", true)
                            .child("*"),
                    ),
            )
            .child(
                Textarea::new()
                    .id(id)
                    .placeholder("Tell us what happened")
                    .required(true),
            )
    }
}

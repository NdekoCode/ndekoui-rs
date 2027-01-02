use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

pub struct Textarea03 {
    key: Key,
}

component!(Textarea03);
ndekoui_gpui::default_new!(Textarea03);

#[allow(dead_code)]
impl Textarea03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Bug report"))
            .child(
                Textarea::new()
                    .id(id)
                    .placeholder("What did you expect, and what happened instead?"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Steps to reproduce help us fix it faster."),
            )
    }
}

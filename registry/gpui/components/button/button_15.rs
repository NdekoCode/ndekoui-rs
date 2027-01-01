use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

pub struct Button15 {
    key: Key,
}

component!(Button15);
ndekoui_gpui::default_new!(Button15);

#[allow(dead_code)]
impl Button15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button15 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .look(Look::new().gap_3())
            .variant(ButtonVariant::Outline)
            .child("Messages")
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .mr_neg_1()
                            .flex()
                            .h_5()
                            .min_w_5()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.0))
                            .px_1()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child("18"),
            )
    }
}

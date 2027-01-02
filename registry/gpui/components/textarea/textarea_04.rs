use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

pub struct Textarea04 {
    key: Key,
}

component!(Textarea04);
ndekoui_gpui::default_new!(Textarea04);

#[allow(dead_code)]
impl Textarea04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_1())
                    .child(Label::new().r#for(id.clone()).child("Delivery notes"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Optional"),
                    ),
            )
            .child(
                Textarea::new()
                    .id(id)
                    .placeholder("Gate code, floor, where to leave it"),
            )
    }
}

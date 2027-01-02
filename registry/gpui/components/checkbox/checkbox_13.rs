use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

pub struct Checkbox13 {
    key: Key,
}

component!(Checkbox13);
ndekoui_gpui::default_new!(Checkbox13);

#[allow(dead_code)]
impl Checkbox13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().items_start().gap_2())
            .child(Checkbox::new().look(Look::new().order(1)).id(id.clone()))
            .child(
                div()
                    .look(Look::new().grid().flex_grow_1().gap_1p5())
                    .child(
                        Label::new().r#for(id).child("Share usage data").child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(relative(1.0))
                                        .font_weight(FontWeight::NORMAL),
                                )
                                .child("(Optional)"),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Helps us find slow screens. Project content is never sent."),
                    ),
            )
    }
}

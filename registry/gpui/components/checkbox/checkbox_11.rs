use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

pub struct Checkbox11 {
    key: Key,
}

component!(Checkbox11);
ndekoui_gpui::default_new!(Checkbox11);

#[allow(dead_code)]
impl Checkbox11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().items_start().gap_2())
            .child(Checkbox::new().id(id.clone()))
            .child(
                div()
                    .look(Look::new().grid().flex_grow_1().gap_1p5())
                    .child(
                        Label::new().r#for(id).child("Weekly digest").child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(relative(1.0))
                                        .font_weight(FontWeight::NORMAL),
                                )
                                .child("(Recommended)"),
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
                            .child("A summary of what moved in your projects, every Monday."),
                    ),
            )
    }
}

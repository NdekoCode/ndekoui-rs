use ndekoui_gpui::aria_date_field::Label;
use ndekoui_gpui::icons::ClockIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::datefield_rac::{DateInput, TimeField};
use crate::components::ui::label::label_recipe;

pub struct Input39 {
    key: Key,
}

component!(Input39);
ndekoui_gpui::default_new!(Input39);

#[allow(dead_code)]
impl Input39 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input39 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TimeField::new()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
            .child(Label::new().look(label_recipe()).child("Meeting time"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(DateInput::new().look(Look::new().pr_8()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .pointer_events_none()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .right_0()
                                    .z(10)
                                    .flex()
                                    .w_8()
                                    .items_center()
                                    .justify_center(),
                            )
                            .child(ClockIcon::new().look(Look::new().size_4())),
                    ),
            )
    }
}

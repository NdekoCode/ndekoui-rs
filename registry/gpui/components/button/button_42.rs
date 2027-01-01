use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

pub struct Button42 {
    key: Key,
}

component!(Button42);
ndekoui_gpui::default_new!(Button42);

#[allow(dead_code)]
impl Button42 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button42 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new().look(Look::new().pr_11()).child("Next").child(
            div()
                .look(
                    Look::new()
                        .bg(theme().primary_foreground.opacity(0.15))
                        .pointer_events_none()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .flex()
                        .w_8()
                        .items_center()
                        .justify_center()
                        .rounded_r(theme().radius_md),
                )
                .child(ChevronRightIcon::new().look(Look::new().opacity(0.6))),
        )
    }
}

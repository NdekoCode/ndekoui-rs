use ndekoui_gpui::icons::ChevronLeftIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

pub struct Button41 {
    key: Key,
}

component!(Button41);
ndekoui_gpui::default_new!(Button41);

#[allow(dead_code)]
impl Button41 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button41 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .look(Look::new().pl_11())
            .child("Previous")
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().primary_foreground.opacity(0.15))
                            .pointer_events_none()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .flex()
                            .w_8()
                            .items_center()
                            .justify_center()
                            .rounded_l(theme().radius_md),
                    )
                    .child(ChevronLeftIcon::new().look(Look::new().opacity(0.6))),
            )
    }
}

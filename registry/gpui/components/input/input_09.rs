use ndekoui_gpui::icons::AtSignIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input09 {
    key: Key,
}

component!(Input09);
ndekoui_gpui::default_new!(Input09);

#[allow(dead_code)]
impl Input09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input09 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Username"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().peer("peer").pl_8())
                            .placeholder("ada.lovelace"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .pointer_events_none()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left_0()
                                    .flex()
                                    .w_8()
                                    .items_center()
                                    .justify_center()
                                    .peer_data("peer", "disabled", |look| look.opacity(0.5)),
                            )
                            .child(AtSignIcon::new().look(Look::new().size_4())),
                    ),
            )
    }
}

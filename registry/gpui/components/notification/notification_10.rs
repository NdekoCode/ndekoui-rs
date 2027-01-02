use gpui::{Empty, Role};
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::parts::collapse::surface_collapse_of;

fn text_action_look() -> Look {
    Look::new()
        .h_auto()
        .px_0()
        .text_size(px(13.0))
        .line_height(rems(1.25))
}

pub struct Notification10 {
    key: Key,
}

component!(Notification10);
ndekoui_gpui::default_new!(Notification10);

#[allow(dead_code)]
impl Notification10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_visible = use_signal(window, cx, || true);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let leave_variants = surface_collapse_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_visible(), leave_variants);
        let dismiss = move |_| is_visible.set(false);
        if presence.is_mounted() {
            div()
                .look(cn([
                    Look::new()
                        .surface_raised()
                        .flex()
                        .w_full()
                        .max_w(rems(25.0))
                        .items_center()
                        .gap_3()
                        .overflow_hidden()
                        .rounded(theme().radius_2xl)
                        .py_2p5()
                        .pl_3p5()
                        .pr_2(),
                    presence.look(),
                ]))
                .role(Role::Status)
                .child(
                    StatusOrb::new()
                        .tone(StatusOrbTone::Success)
                        .size(StatusOrbSize::Sm),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_grow_1()
                                .items_center()
                                .justify_between()
                                .gap_4(),
                        )
                        .child(
                            div()
                                .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                                .child("Message sent"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .whitespace_nowrap(),
                                )
                                .child(
                                    Button::new()
                                        .look(text_action_look())
                                        .variant(ButtonVariant::Link)
                                        .size(ButtonSize::Sm)
                                        .child("View"),
                                )
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .data("aria-hidden", true)
                                        .child("·"),
                                )
                                .child(
                                    Button::new()
                                        .look(text_action_look())
                                        .variant(ButtonVariant::Link)
                                        .size(ButtonSize::Sm)
                                        .on_click(dismiss)
                                        .child("Undo"),
                                ),
                        ),
                )
                .child(
                    Button::new()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .aria_label("Dismiss notification")
                        .on_click(dismiss)
                        .child(XIcon::new()),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

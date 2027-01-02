use gpui::{Empty, Role};
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::collapse::surface_collapse_of;

pub struct Notification15 {
    key: Key,
}

component!(Notification15);
ndekoui_gpui::default_new!(Notification15);

#[allow(dead_code)]
impl Notification15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_visible = use_signal(window, cx, || true);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let leave_variants = surface_collapse_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_visible(), leave_variants);
        let dismiss = move |_| is_visible.set(false);
        if presence.is_mounted() {
            div()
                .look(
                    cn([
                        Look::new()
                            .surface_raised()
                            .flex()
                            .w_full()
                            .max_w(rems(25.0))
                            .items_start()
                            .gap_3()
                            .overflow_hidden()
                            .rounded(theme().radius_2xl)
                            .p_4(),
                        presence.look(),
                    ]),
                )
                .role(Role::Status)
                .child(
                    div()
                        .look(Look::new().flex().flex_grow_1().flex_col().gap_3())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .text_size(px(13.0))
                                        .line_height(rems(1.25)),
                                )
                                .child(
                                    div()
                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                        .child("We value your privacy"),
                                )
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child(
                                            "We use cookies to keep you signed in and to learn what to improve. You can refuse the ones that are not essential.",
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().gap_2())
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Sm)
                                        .on_click(dismiss)
                                        .child("Accept"),
                                )
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Outline)
                                        .on_click(dismiss)
                                        .child("Decline"),
                                ),
                        ),
                )
                .child(
                    Button::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .mr_neg_1p5()
                                .mt_neg_1p5(),
                        )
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

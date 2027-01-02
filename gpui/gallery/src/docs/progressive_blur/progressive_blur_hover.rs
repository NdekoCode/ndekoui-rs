use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::progressive_blur::ProgressiveBlur;

fn reveal_look_of(is_hovered: bool) -> Look {
    let look = Look::new().transition(Moves::OPACITY, 200, Curve::Bezier(0.23, 1.0, 0.32, 1.0));
    if is_hovered {
        return look.opacity(1.0);
    }
    look.opacity(0.0)
}

pub struct ProgressiveBlurHover {
    key: Key,
}

component!(ProgressiveBlurHover);
ndekoui_gpui::default_new!(ProgressiveBlurHover);

#[allow(dead_code)]
impl ProgressiveBlurHover {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProgressiveBlurHover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_hover = use_signal(window, cx, || false);
        let reveal_look = reveal_look_of(is_hover());

        html::tag()
            .look(
                Look::new()
                    .relative()
                    .my_4()
                    .aspect_square()
                    .h(px(300.0))
                    .overflow_hidden()
                    .rounded(theme().radius_xl),
            )
            .on_mouse_enter(move |_| is_hover.set(true))
            .on_mouse_leave(move |_| is_hover.set(false))
            .child(
                div()
                    .look(
                        Look::new().bg(theme().success.opacity(0.1)).absolute().inset_0(),
                    )
                    .role(Role::Image)
                    .aria_label(
                        "Harbour at dusk by Kofi Boateng: a pier, two boats and a setting sun, in flat shapes.",
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().success.opacity(0.4))
                                    .absolute()
                                    .top_16()
                                    .right_12()
                                    .size(rems(7.0))
                                    .rounded_full(),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().success.opacity(0.25))
                                    .absolute()
                                    .bottom(rems(7.0))
                                    .left_0()
                                    .h_10()
                                    .w_full(),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().success.opacity(0.35))
                                    .absolute()
                                    .bottom_0()
                                    .left_0()
                                    .h(rems(7.0))
                                    .w_full(),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().success.opacity(0.6))
                                    .absolute()
                                    .bottom_24()
                                    .left_10()
                                    .h_3()
                                    .w_40()
                                    .rounded_full(),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().success.opacity(0.5))
                                    .absolute()
                                    .bottom(rems(7.0))
                                    .left_16()
                                    .h_6()
                                    .w_12()
                                    .rounded(theme().radius_md),
                            ),
                    ),
            )
            .child(
                ProgressiveBlur::new()
                    .look(
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .h_3_4()
                            .w_full(),
                    )
                    .blur_intensity(0.5)
                    .layer_style(
                        reveal_look.clone(),
                    ),
            )
            .child(
                div()
                    .look(
                        cn([
                            Look::new().absolute().bottom_0().left_0(),
                            reveal_look,
                        ]),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .gap_0()
                                    .px_5()
                                    .py_4(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Kofi Boateng"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_sm()
                                            .line_height(rems(1.25)),
                                    )
                                    .child("Harbour at dusk"),
                            ),
                    ),
            )
    }
}

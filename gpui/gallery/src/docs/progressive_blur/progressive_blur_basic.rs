use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::progressive_blur::ProgressiveBlur;

pub struct ProgressiveBlurBasic {
    key: Key,
}

component!(ProgressiveBlurBasic);
ndekoui_gpui::default_new!(ProgressiveBlurBasic);

#[allow(dead_code)]
impl ProgressiveBlurBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProgressiveBlurBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .relative()
                    .my_4()
                    .aspect_square()
                    .w(px(300.0))
                    .overflow_hidden()
                    .rounded(theme().radius_xl),
            )
            .child(
                div()
                    .look(
                        Look::new().bg(theme().primary.opacity(0.1)).absolute().inset_0(),
                    )
                    .role(Role::Image)
                    .aria_label(
                        "Tide study by Nadia Haddad: a low sun over two bands of sea, in flat shapes.",
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary.opacity(0.45))
                                    .absolute()
                                    .top_12()
                                    .left_10()
                                    .size_32()
                                    .rounded_full(),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary.opacity(0.25))
                                    .absolute()
                                    .top(rems(7.0))
                                    .right_8()
                                    .size_24()
                                    .rounded(theme().radius_lg),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary.opacity(0.2))
                                    .absolute()
                                    .bottom_24()
                                    .left_0()
                                    .h_12()
                                    .w_full(),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary.opacity(0.35))
                                    .absolute()
                                    .bottom_0()
                                    .left_0()
                                    .h_24()
                                    .w_full(),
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
                            .h_1_2()
                            .w_full(),
                    )
                    .blur_intensity(6.0),
            )
            .child(
                div()
                    .look(Look::new().absolute().bottom_0().left_0())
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
                                    .child("Nadia Haddad"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mb_2()
                                            .text_sm()
                                            .line_height(rems(1.25)),
                                    )
                                    .child("Tide study, 2025"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .text_sm()
                                            .line_height(rems(1.25)),
                                    )
                                    .child("Gouache on paper. 40 cm by 30 cm"),
                            ),
                    ),
            )
    }
}

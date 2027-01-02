use gpui::Role;
use ndekoui_gpui::icons::FilmIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::tilt::Tilt;

pub struct TiltCard1 {
    key: Key,
}

component!(TiltCard1);
ndekoui_gpui::default_new!(TiltCard1);

#[allow(dead_code)]
impl TiltCard1 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TiltCard1 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tilt::new()
            .rotation_factor(8.0)
            .is_revese(true)
            .child(
                div()
                    .look(
                        Look::new()
                            .ring(theme().hairline, theme().border)
                            .bg(theme().card)
                            .flex()
                            .max_w(px(270.0))
                            .flex_col()
                            .overflow_hidden()
                            .rounded(theme().radius_xl)
                            .shadow_css(
                                &[
                                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                        .blur_radius(px(2.0)),
                                ],
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary.opacity(0.1))
                                    .relative()
                                    .h_48()
                                    .w_full()
                                    .overflow_hidden(),
                            )
                            .role(Role::Image)
                            .aria_label(
                                "Still from Night Ferry: a full moon over two bands of water, in flat shapes.",
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().primary.opacity(0.45))
                                            .absolute()
                                            .top_8()
                                            .right_10()
                                            .size_16()
                                            .rounded_full(),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().primary.opacity(0.2))
                                            .absolute()
                                            .bottom(rems(3.5))
                                            .left_0()
                                            .h_6()
                                            .w_full(),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().primary.opacity(0.3))
                                            .absolute()
                                            .bottom_0()
                                            .left_0()
                                            .h(rems(3.5))
                                            .w_full(),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .gem_plate(theme().primary)
                                            .absolute()
                                            .bottom_4()
                                            .left_4()
                                            .size_8()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    )
                                    .child(FilmIcon::new().look(Look::new().size_4())),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().p_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .text_sm()
                                            .line_height(relative(1.375))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Night Ferry"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Short film, 2026"),
                            ),
                    ),
            )
    }
}

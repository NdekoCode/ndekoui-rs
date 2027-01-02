use gpui::{Role, white};
use ndekoui_gpui::motion::SpringOptions;
use ndekoui_gpui::paint::RadialGradient;
use ndekoui_gpui::prelude::*;

use crate::components::core::spotlight::Spotlight;
use crate::components::core::tilt::Tilt;

const LIGHT_SPRING: SpringOptions = SpringOptions::physical(26.7, 4.1, 0.2);

fn light() -> RadialGradient {
    let color = white();
    RadialGradient::new([
        (color.opacity(0.5), 0.0),
        (color.opacity(0.2), 0.5),
        (color.opacity(0.1), 1.0),
    ])
}

/// Grey, and in the brand colour while the pointer is over the card.
fn shape_look(opacity: f32) -> Look {
    let color = theme().primary;
    let gray = Hsla { s: 0.0, ..color };
    Look::new()
        .bg(gray.opacity(opacity))
        .transition(Moves::COLORS, 700, Curve::Default)
        .group_hover("group", move |look| look.bg(color.opacity(opacity)))
}

pub struct TiltSpotlight {
    key: Key,
}

component!(TiltSpotlight);
ndekoui_gpui::default_new!(TiltSpotlight);

#[allow(dead_code)]
impl TiltSpotlight {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TiltSpotlight {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w(px(324.0)).max_w_full())
            .child(
                Tilt::new()
                    .look(
                        Look::new()
                                .group("group")
                                .relative()
                                .rounded(theme().radius_lg),
                    )
                    .rotation_factor(6.0)
                    .is_revese(true)
                    .spring_options(LIGHT_SPRING)
                    .child(
                        Spotlight::new()
                            .look(Look::new().z(10).radial(light()).blur(px(40.0)))
                            .size(248.0)
                            .spring_options(LIGHT_SPRING),
                    )
                    .child(
                        div()
                            .look(
                                shape_look(0.1)
                                    .relative()
                                    .h_32()
                                    .w_full()
                                    .overflow_hidden()
                                    .rounded(theme().radius_lg)
                                    ,
                            )
                            .role(Role::Image)
                            .aria_label(
                                "Poster of Low Orbit: a planet, its ring and a small moon, in flat shapes.",
                            )
                            .child(
                                div()
                                    .look(
                                        shape_look(0.5)
                                            .absolute()
                                            .top_6()
                                            .left_1_2()
                                            .size_20()
                                            .translate_x(relative(-0.5))
                                            .rounded_full(),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        shape_look(0.3)
                                            .absolute()
                                            .top(rems(3.75))
                                            .left_1_2()
                                            .h_2()
                                            .w(rems(11.0))
                                            .translate_x(relative(-0.5))
                                            .rounded_full(),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        shape_look(0.4)
                                            .absolute()
                                            .top_5()
                                            .right_16()
                                            .size_4()
                                            .rounded_full(),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_y_0p5().pt_3().pb_0())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Low Orbit"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_sm()
                                    .line_height(rems(1.25)),
                            )
                            .child("Directed by Léa Moreau"),
                    ),
            )
    }
}

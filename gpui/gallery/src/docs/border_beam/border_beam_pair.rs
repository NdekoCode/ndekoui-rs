use ndekoui_gpui::prelude::*;

use crate::components::core::border_beam::BorderBeam;

pub struct BorderBeamPair {
    key: Key,
}

component!(BorderBeamPair);
ndekoui_gpui::default_new!(BorderBeamPair);

#[allow(dead_code)]
impl BorderBeamPair {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BorderBeamPair {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .relative()
                    .w_full()
                    .max_w(rems(28.0))
                    .rounded(theme().radius_2xl)
                    .p_5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Drafting a reply"),
            )
            .child(
                div()
                    .look(Look::new().mt_3().flex().flex_col().gap_2())
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.1))
                                .h_2()
                                .w(relative(0.9167))
                                .rounded_full(),
                        ),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.1))
                                .h_2()
                                .w_4_5()
                                .rounded_full(),
                        ),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.1))
                                .h_2()
                                .w_2_3()
                                .rounded_full(),
                        ),
                    ),
            )
            .child(
                BorderBeam::new()
                    .count(2)
                    .length(0.18)
                    .duration(8.0)
                    .width(1.0)
                    .reverse(true),
            )
    }
}

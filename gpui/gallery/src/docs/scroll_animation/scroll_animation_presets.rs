use ndekoui_gpui::motion::use_scroll_container;
use ndekoui_gpui::prelude::*;

use crate::components::core::scroll_animation::{ScrollAnimation, ScrollAnimationPreset};
use crate::components::ui::chip::Chip;

struct PresetName {
    key: Key,
    name: &'static str,
}

component!(PresetName);

impl PresetName {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for PresetName {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .mb_3()
                    .block()
                    .font_family(MONO)
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(name)
    }
}

pub struct ScrollAnimationPresets {
    key: Key,
}

component!(ScrollAnimationPresets);
ndekoui_gpui::default_new!(ScrollAnimationPresets);

#[allow(dead_code)]
impl ScrollAnimationPresets {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollAnimationPresets {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container_ref = use_scroll_container(window, cx);

        div()
            .id("scroller")
            .track_scroll(&container_ref.handle())
            .look(
                Look::new()
                    .relative()
                    .h(px(440.0))
                    .w_full()
                    .overflow_y_scroll()
                    .rounded(theme().radius_xl)
                    .px_6()
                    .sm(|look| look.px_10()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .h(px(440.0))
                            .items_center()
                            .justify_center()
                            .text_size(px(13.0)),
                    )
                    .child("Scroll down, one element arrives at a time"),
            )
            .child(
                div()
                    .look(Look::new().mx_auto().max_w(rems(28.0)))
                    .child(PresetName::new().name("fade-up"))
                    .child(
                        ScrollAnimation::new()
                            .container_ref(container_ref)
                            .preset(ScrollAnimationPreset::FadeUp)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .text_xl()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance(),
                                    )
                                    .child("Every pitch on one map"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_2()
                                            .text_sm()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(
                                        "Traders see where they stand on Saturday, who their neighbours are and whether the pitch is covered.",
                                    ),
                            ),
                    ),
            )
            .child(div().look(Look::new().h(px(320.0))))
            .child(
                div()
                    .look(Look::new().mx_auto().max_w(rems(28.0)))
                    .child(PresetName::new().name("scale-in"))
                    .child(
                        ScrollAnimation::new()
                            .container_ref(container_ref)
                            .preset(ScrollAnimationPreset::ScaleIn)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().card)
                                            .ring(theme().hairline, theme().border)
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_4()
                                            .rounded(theme().radius_xl)
                                            .p_4()
                                            .shadow_css(
                                                &[
                                                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                                        .blur_radius(px(2.0)),
                                                ],
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_0p5())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Pitch 14"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("Covered, next to the bakery"),
                                            ),
                                    )
                                    .child(
                                        Chip::new().color(theme().success).child("Confirmed"),
                                    ),
                            ),
                    ),
            )
            .child(div().look(Look::new().h(px(320.0))))
            .child(
                div()
                    .look(Look::new().mx_auto().max_w(rems(28.0)))
                    .child(PresetName::new().name("clip-reveal"))
                    .child(
                        ScrollAnimation::new()
                            .container_ref(container_ref)
                            .preset(ScrollAnimationPreset::ClipReveal)
                            .child(
                                img("/images/scenes/scene-05.svg")
                                    .look(
                                        Look::new()
                                            .aspect_ratio(3.0 / 2.0)
                                            .w_full()
                                            .rounded(theme().radius_xl)
                                            .object_fit(ObjectFit::Cover),
                                    )
                                    .aria_label(""),
                            ),
                    ),
            )
            .child(div().look(Look::new().h(px(200.0))))
    }
}

use ndekoui_gpui::motion::use_scroll_container;
use ndekoui_gpui::prelude::*;

use crate::components::core::scroll_animation::ScrollParallax;

const BEFORE: [&str; 2] = [
    "The ferry to Larkspur Sound leaves the harbour at nine. In summer the deck is full of walkers who finished the coast path that afternoon and want to see it again from the water.",
    "The crossing takes forty minutes. The cliffs pass on the left, then the old signal house, then the long beach where the path began in the morning.",
];

const AFTER: [&str; 2] = [
    "By the time the boat reaches the sound, the light is almost gone. The lamps of the village come on one by one along the quay.",
    "The last bus back to town waits for the ferry. Nobody has ever seen it leave without the walkers on board.",
];

fn paragraph_of(text: &'static str) -> AnyElement {
    div()
        .id(text)
        .look(
            Look::new()
                .text_color(theme().muted_foreground)
                .text_sm()
                .line_height(rems(1.25)),
        )
        .child(text)
        .into_any_element()
}

pub struct ScrollAnimationParallax {
    key: Key,
}

component!(ScrollAnimationParallax);
ndekoui_gpui::default_new!(ScrollAnimationParallax);

#[allow(dead_code)]
impl ScrollAnimationParallax {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollAnimationParallax {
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
                    .py_16()
                    .sm(|look| look.px_10()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(28.0))
                            .flex_col()
                            .gap_4(),
                    )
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
                            .child("The night ferry"),
                    )
                    .children(BEFORE.into_iter().map(paragraph_of))
                    .child(
                        ScrollParallax::new()
                            .look(
                                Look::new()
                                    .my_4()
                                    .aspect_ratio(16.0 / 10.0)
                                    .rounded(theme().radius_xl),
                            )
                            .container_ref(container_ref)
                            .strength(32.0)
                            .child(
                                img("/images/scenes/scene-07.svg")
                                    .look(Look::new().size_full().object_fit(ObjectFit::Cover))
                                    .aria_label(""),
                            ),
                    )
                    .children(AFTER.into_iter().map(paragraph_of)),
            )
    }
}

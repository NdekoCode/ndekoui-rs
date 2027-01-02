use ndekoui_gpui::prelude::*;

use crate::components::core::infinite_slider::InfiniteSlider;

struct Wordmark {
    name: &'static str,
    marks: &'static [fn() -> Look],
}

const WORDMARKS: [Wordmark; 6] = [
    Wordmark {
        name: "Halden",
        marks: &[|| {
            Look::new()
                .size_5()
                .rounded_full()
                .using(|look, vars| look.bg(vars.current()))
        }],
    },
    Wordmark {
        name: "Quillstone",
        marks: &[|| {
            Look::new()
                .size_5()
                .rounded(px(4.0))
                .using(|look, vars| look.bg(vars.current()))
        }],
    },
    Wordmark {
        name: "Tidewell",
        marks: &[
            || {
                Look::new()
                    .h_5()
                    .w_1()
                    .rounded_full()
                    .using(|look, vars| look.bg(vars.current()))
            },
            || {
                Look::new()
                    .h_5()
                    .w_1()
                    .rounded_full()
                    .using(|look, vars| look.bg(vars.current()))
            },
        ],
    },
    Wordmark {
        name: "Ashgrove",
        marks: &[|| {
            Look::new()
                .size_5()
                .rounded_full()
                .using(|look, vars| look.ring(theme().hairline, vars.current()))
        }],
    },
    Wordmark {
        name: "Brightmoor",
        marks: &[|| {
            Look::new()
                .size_4()
                .rotate(45.0)
                .rounded(px(3.0))
                .using(|look, vars| look.bg(vars.current()))
        }],
    },
    Wordmark {
        name: "Fernhill",
        marks: &[|| {
            Look::new()
                .h_5()
                .w_3()
                .rounded_full()
                .using(|look, vars| look.bg(vars.current()))
        }],
    },
];

pub struct InfiniteSliderBasic {
    key: Key,
}

component!(InfiniteSliderBasic);
ndekoui_gpui::default_new!(InfiniteSliderBasic);

#[allow(dead_code)]
impl InfiniteSliderBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InfiniteSliderBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        InfiniteSlider::new()
            .gap(24.0)
            .reverse(true)
            // Twice: one turn has to be longer than a wide page.
            .children(
                WORDMARKS
                    .iter()
                    .chain(&WORDMARKS)
                    .enumerate()
                    .map(|(index, wordmark)| {
                        div()
                            .id((wordmark.name, index))
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .h(px(120.0))
                                    .items_center()
                                    .gap_2p5()
                                    .px_4(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1())
                                    .children(wordmark.marks.iter().map(|mark| div().look(mark()))),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(wordmark.name),
                            )
                    }),
            )
    }
}

use ndekoui_gpui::prelude::*;

use crate::components::core::marquee::Marquee;

#[derive(Clone)]
struct Wordmark {
    name: &'static str,
    mark: fn() -> Look,
}

const WORDMARKS: [Wordmark; 7] = [
    Wordmark {
        name: "Larkspur",
        mark: || {
            Look::new()
                .size_4()
                .rounded_full()
                .using(|look, vars| look.bg(vars.current()))
        },
    },
    Wordmark {
        name: "Oakbridge",
        mark: || {
            Look::new()
                .size_4()
                .rounded(px(4.0))
                .using(|look, vars| look.bg(vars.current()))
        },
    },
    Wordmark {
        name: "Sundial",
        mark: || {
            Look::new()
                .size_4()
                .rounded_full()
                .using(|look, vars| look.ring(theme().hairline, vars.current()))
        },
    },
    Wordmark {
        name: "Kestrel",
        mark: || {
            Look::new()
                .size_3p5()
                .rotate(45.0)
                .rounded(px(3.0))
                .using(|look, vars| look.bg(vars.current()))
        },
    },
    Wordmark {
        name: "Fernwick",
        mark: || {
            Look::new()
                .h_4()
                .w_2p5()
                .rounded_full()
                .using(|look, vars| look.bg(vars.current()))
        },
    },
    Wordmark {
        name: "Pinecrest",
        mark: || {
            Look::new()
                .h_4()
                .w_1p5()
                .rounded_full()
                .using(|look, vars| look.bg(vars.current()))
        },
    },
    Wordmark {
        name: "Marrow & Co",
        mark: || {
            Look::new()
                .size_4()
                .rounded(theme().radius_sm)
                .using(|look, vars| look.ring(theme().hairline, vars.current()))
        },
    },
];

fn wordmark_item(wordmark: Wordmark) -> AnyElement {
    div()
        .id(wordmark.name)
        .look(Look::new().flex().items_center().gap_2())
        .child(div().look((wordmark.mark)()))
        .child(
            div()
                .look(
                    Look::new()
                        .text_xl()
                        .line_height(rems(1.75))
                        .font_weight(FontWeight::SEMIBOLD)
                        .whitespace_nowrap(),
                )
                .child(wordmark.name),
        )
        .into_any_element()
}

pub struct MarqueeWordmarks {
    key: Key,
}

component!(MarqueeWordmarks);
ndekoui_gpui::default_new!(MarqueeWordmarks);

#[allow(dead_code)]
impl MarqueeWordmarks {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MarqueeWordmarks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Marquee::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .w_full()
                    .py_10(),
            )
            .gap(48.0)
            .content(move || WORDMARKS.into_iter().map(wordmark_item).collect())
    }
}

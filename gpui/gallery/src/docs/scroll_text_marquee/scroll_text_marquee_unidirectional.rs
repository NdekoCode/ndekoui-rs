use ndekoui_gpui::prelude::*;

use crate::components::core::scroll_text_marquee::{ScrollTextMarquee, ScrollTextMarqueeDirection};

struct Separator {
    key: Key,
}

component!(Separator);

impl Separator {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Separator {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground.opacity(0.4))
                    .using(|look, vars| look.pl(vars.em(0.4))),
            )
            .child("/")
    }
}

pub struct ScrollTextMarqueeUnidirectional {
    key: Key,
}

component!(ScrollTextMarqueeUnidirectional);
ndekoui_gpui::default_new!(ScrollTextMarqueeUnidirectional);

#[allow(dead_code)]
impl ScrollTextMarqueeUnidirectional {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollTextMarqueeUnidirectional {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().flex_col().gap_1().py_12())
            .child(
                ScrollTextMarquee::new()
                    .look(Look::new().text_color(theme().foreground))
                    .content(move || {
                        vec![
                            "Plan the week in one view".into_any_element(),
                            Separator::new().into_any_element(),
                        ]
                    }),
            )
            .child(
                ScrollTextMarquee::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .direction(ScrollTextMarqueeDirection::Right)
                    .content(move || {
                        vec![
                            "Ship the small version first".into_any_element(),
                            Separator::new().into_any_element(),
                        ]
                    }),
            )
    }
}

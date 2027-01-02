use ndekoui_gpui::prelude::*;

use crate::components::core::scroll_text_marquee::ScrollTextMarquee;

pub struct ScrollTextMarqueeBidirectional {
    key: Key,
}

component!(ScrollTextMarqueeBidirectional);
ndekoui_gpui::default_new!(ScrollTextMarqueeBidirectional);

#[allow(dead_code)]
impl ScrollTextMarqueeBidirectional {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollTextMarqueeBidirectional {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().flex_col().py_12())
            .child(
                ScrollTextMarquee::new()
                    .look(Look::new().text_color(theme().foreground))
                    .bidirectional(true)
                    .speed(40.0)
                    .content(move || {
                        vec![
                            "Boards that follow the way your team works".into_any_element(),
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground.opacity(0.4))
                                        .using(|look, vars| look.pl(vars.em(0.4))),
                                )
                                .child("/")
                                .into_any_element(),
                        ]
                    }),
            )
    }
}

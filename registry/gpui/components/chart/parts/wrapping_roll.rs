use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;

use super::use_word_stream::words_of;

pub struct WrappingRoll {
    key: Key,
    text: String,
    value: Option<f64>,
    look: Option<Look>,
}

component!(WrappingRoll);
ndekoui_gpui::default_new!(WrappingRoll);

#[allow(dead_code)]
impl WrappingRoll {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            value: None,
            look: None,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for WrappingRoll {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            text, value, look, ..
        } = self;

        let words = words_of(&text);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().block(), caller_looks]);
        div()
            .look(looks)
            .child(div().look(Look::new().sr_only()).child(text))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .using(|look, vars| look.gap_x(vars.em(0.25))),
                    )
                    .data("aria-hidden", true)
                    .children(words.into_iter().enumerate().map(|(index, word)| {
                        WordRoll::new()
                            .key(index)
                            .text(word)
                            .when_some(value, |parent, value| parent.value(value))
                    })),
            )
    }
}

use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

fn arriving_word_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 300, Curve::OutStrong)
        .starting(|look| look.opacity(0.0))
}

pub struct StreamedWords {
    key: Key,
    words: Vec<String>,
    shown: usize,
    is_streaming: bool,
    look: Option<Look>,
}

component!(StreamedWords);

#[allow(dead_code)]
impl StreamedWords {
    #[track_caller]
    pub fn new(words: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            words,
            shown: 0,
            is_streaming: false,
            look: None,
        }
    }

    pub fn shown(mut self, shown: usize) -> Self {
        self.shown = shown;
        self
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for StreamedWords {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            words,
            shown,
            is_streaming,
            look,
            ..
        } = self;

        let count = shown.min(words.len());
        let visible = &words[..count];
        html::inline()
            .look(look.unwrap_or_default())
            .children(visible.iter().enumerate().map(|(index, word)| {
                div()
                    .id(index)
                    .look(arriving_word_look())
                    .child(format!("{word} "))
            }))
            .when(is_streaming, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.5))
                                .block()
                                .using(|look, vars| look.h(vars.em(1.0)).w(px(2.0)))
                                .animate(Animation::Pulse)
                                .rounded_full(),
                        )
                        .data("aria-hidden", true),
                )
            })
    }
}

use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::highlighter::{Highlighter, HighlighterAction, HighlighterTone};

#[derive(Clone)]
struct Sample {
    action: HighlighterAction,
    name: &'static str,
    tone: HighlighterTone,
    text: &'static str,
    delay: f64,
}

const SAMPLES: [Sample; 5] = [
    Sample {
        action: HighlighterAction::Highlight,
        name: "highlight",
        tone: HighlighterTone::Warning,
        text: "Due on Friday",
        delay: 0.0,
    },
    Sample {
        action: HighlighterAction::Underline,
        name: "underline",
        tone: HighlighterTone::Primary,
        text: "Read before the call",
        delay: 0.2,
    },
    Sample {
        action: HighlighterAction::Box,
        name: "box",
        tone: HighlighterTone::Info,
        text: "Two seats left",
        delay: 0.4,
    },
    Sample {
        action: HighlighterAction::Circle,
        name: "circle",
        tone: HighlighterTone::Success,
        text: "Approved",
        delay: 0.6,
    },
    Sample {
        action: HighlighterAction::Strike,
        name: "strike",
        tone: HighlighterTone::Destructive,
        text: "Draft pricing",
        delay: 0.8,
    },
];

pub struct HighlighterActions {
    key: Key,
}

component!(HighlighterActions);
ndekoui_gpui::default_new!(HighlighterActions);

#[allow(dead_code)]
impl HighlighterActions {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HighlighterActions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_6()
                    .text_base()
                    .line_height(rems(1.5)),
            )
            .role(Role::List)
            .children(SAMPLES.iter().map(|sample| {
                div()
                    .id(sample.name)
                    .look(Look::new().flex().items_baseline().gap_4())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_20()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(sample.name),
                    )
                    .child(
                        Highlighter::new()
                            .action(sample.action)
                            .tone(sample.tone)
                            .delay(sample.delay)
                            .child(sample.text),
                    )
            }))
    }
}

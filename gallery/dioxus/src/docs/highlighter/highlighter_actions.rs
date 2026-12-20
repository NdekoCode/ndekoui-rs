//! The five actions of ndekoui's Highlighter page, as
//! `app/docs/highlighter/highlighter-actions.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::highlighter::{Highlighter, HighlighterAction, HighlighterTone};

struct Sample {
    action: HighlighterAction,
    name: &'static str,
    tone: HighlighterTone,
    text: &'static str,
    /// Each sample starts a little after the one above it, in seconds.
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

#[component]
pub fn HighlighterActions() -> Element {
    rsx! {
        ul { class: "flex flex-col items-start gap-6 text-base",
            for sample in &SAMPLES {
                li { key: "{sample.name}", class: "flex items-baseline gap-4",
                    span { class: "text-muted-foreground w-20 font-mono text-xs", {sample.name} }
                    Highlighter {
                        action: sample.action,
                        tone: sample.tone,
                        delay: sample.delay,
                        {sample.text}
                    }
                }
            }
        }
    }
}

#![allow(dead_code, reason = "each item uses only some of the status pieces")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleCheckIcon, CircleXIcon, HandIcon};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{AgentStatus as AgentState, RunAgent};
use crate::components::ui::chat_motion::Swap;

pub const AGENT_STATES: [AgentState; 5] = [
    AgentState::Idle,
    AgentState::Running,
    AgentState::Waiting,
    AgentState::Failed,
    AgentState::Done,
];

pub const MAX_PULSING: usize = 3;

const RING_TIMING: &str = "animation-duration:2s";

pub const fn status_word_of(state: AgentState) -> &'static str {
    match state {
        AgentState::Idle => "Idle",
        AgentState::Running => "Running",
        AgentState::Waiting => "Waiting on you",
        AgentState::Failed => "Failed",
        AgentState::Done => "Done",
    }
}

const fn dot_tone_of(state: AgentState) -> &'static str {
    match state {
        AgentState::Idle => "bg-muted-foreground/45",
        AgentState::Running => "bg-info",
        AgentState::Waiting => "bg-warning",
        AgentState::Failed => "bg-destructive",
        AgentState::Done => "bg-success",
    }
}

const fn label_tone_of(state: AgentState) -> &'static str {
    match state {
        AgentState::Idle => "text-muted-foreground",
        AgentState::Running => "text-foreground",
        AgentState::Waiting => "text-warning-foreground",
        AgentState::Failed => "text-destructive-ink",
        AgentState::Done => "text-muted-foreground",
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentStatusSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl AgentStatusSize {
    const fn dot_class(self) -> &'static str {
        match self {
            Self::Sm => "size-1.5",
            Self::Md => "size-2",
            Self::Lg => "size-2.5",
        }
    }

    const fn mark_class(self) -> &'static str {
        match self {
            Self::Sm => "size-3",
            Self::Md => "size-3.5",
            Self::Lg => "size-4",
        }
    }
}

pub fn pulsing_ids_of(agents: &[RunAgent]) -> Vec<String> {
    let running = agents
        .iter()
        .filter(|agent| agent.status == AgentState::Running);
    let pulsing = running.take(MAX_PULSING);
    let ids = pulsing.map(|agent| agent.id.clone());
    ids.collect()
}

fn status_words() -> Vec<String> {
    let words = AGENT_STATES.map(|state| status_word_of(state).to_string());
    words.to_vec()
}

fn is_pulsing_of(state: AgentState, is_still: bool) -> bool {
    let is_running = state == AgentState::Running;
    is_running && !is_still
}

#[component]
pub fn AgentStatusDot(
    status: AgentState,
    #[props(default)] size: AgentStatusSize,
    #[props(default)] is_labelled: bool,
    #[props(default)] is_still: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let is_pulsing = is_pulsing_of(status, is_still);
    let word = status_word_of(status);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "relative inline-flex shrink-0",
        size.dot_class(),
        &caller_classes,
    ]);
    let tone = dot_tone_of(status);
    let dot_class = cn(&[
        "relative size-full rounded-full transition-colors duration-200",
        tone,
    ]);
    rsx! {
        span { "data-status": status.name(), class: classes,
            if is_pulsing {
                span {
                    "aria-hidden": "true",
                    style: RING_TIMING,
                    class: "bg-info/40 absolute inset-0 animate-ping rounded-full motion-reduce:hidden",
                }
            }
            span { "aria-hidden": "true", class: dot_class }
            if is_labelled {
                span { class: "sr-only", "{word}" }
            }
        }
    }
}

#[component]
fn StatusGlyph(status: AgentState, size: AgentStatusSize, is_still: bool) -> Element {
    let box_class = size.mark_class();
    if status == AgentState::Waiting {
        let classes = cn(&["text-warning-foreground", box_class]);
        return rsx! {
            HandIcon { class: classes }
        };
    }
    if status == AgentState::Failed {
        let classes = cn(&["text-destructive-ink", box_class]);
        return rsx! {
            CircleXIcon { class: classes }
        };
    }
    if status == AgentState::Done {
        let classes = cn(&["text-success-foreground", box_class]);
        return rsx! {
            CircleCheckIcon { class: classes }
        };
    }
    let classes = cn(&["flex items-center justify-center", box_class]);
    rsx! {
        span { class: classes,
            AgentStatusDot { status, size, is_still }
        }
    }
}

#[component]
pub fn AgentStatusMark(
    status: AgentState,
    #[props(default)] size: AgentStatusSize,
    #[props(default)] is_still: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let box_class = size.mark_class();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["inline-flex shrink-0", box_class, &caller_classes]);
    rsx! {
        span {
            "data-status": status.name(),
            "aria-hidden": "true",
            class: classes,
            Swap { swap_key: status.name(), class: box_class,
                StatusGlyph { status, size, is_still }
            }
        }
    }
}

#[component]
pub fn AgentStatus(
    status: AgentState,
    #[props(default = true)] show_label: bool,
    #[props(default)] reserve_width: bool,
    #[props(default)] size: AgentStatusSize,
    #[props(default)] is_still: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    if !show_label {
        return rsx! {
            AgentStatusDot {
                status,
                size,
                is_labelled: true,
                is_still,
                class,
            }
        };
    }
    let word = status_word_of(status);
    let tone = label_tone_of(status);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "inline-flex items-center gap-1 text-xs transition-colors duration-200",
        tone,
        &caller_classes,
    ]);
    rsx! {
        span { class: classes,
            AgentStatusMark { status, size, is_still }
            if reserve_width {
                WordRoll { text: word, labels: status_words() }
            } else {
                WordRoll { text: word }
            }
        }
    }
}

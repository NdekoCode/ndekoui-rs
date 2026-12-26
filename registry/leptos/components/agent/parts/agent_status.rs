#![allow(dead_code, reason = "each item uses only some of the status pieces")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleCheckIcon, CircleXIcon, HandIcon};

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

fn reserved_labels_of(should_reserve: bool) -> Option<Vec<String>> {
    if should_reserve {
        return Some(status_words());
    }
    None
}

fn is_pulsing_of(state: AgentState, is_still: bool) -> bool {
    let is_running = state == AgentState::Running;
    is_running && !is_still
}

#[component]
pub fn AgentStatusDot(
    #[prop(into)] status: Signal<AgentState>,
    #[prop(optional)] size: AgentStatusSize,
    #[prop(optional)] is_labelled: bool,
    #[prop(into, optional)] is_still: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_pulsing = move || is_pulsing_of(status.get(), is_still.get());
    let word = move || status_word_of(status.get());
    let data_status = move || status.get().name();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            "relative inline-flex shrink-0",
            size.dot_class(),
            &caller_classes,
        ])
    };
    let dot_class = move || {
        let tone = dot_tone_of(status.get());
        cn(&[
            "relative size-full rounded-full transition-colors duration-200",
            tone,
        ])
    };
    let label = is_labelled.then(|| view! { <span class="sr-only">{word}</span> });
    view! {
        <span data-status=data_status class=classes>
            <Show when=is_pulsing>
                <span
                    aria-hidden="true"
                    style=RING_TIMING
                    class="bg-info/40 absolute inset-0 animate-ping rounded-full motion-reduce:hidden"
                ></span>
            </Show>
            <span aria-hidden="true" class=dot_class></span>
            {label}
        </span>
    }
}

#[component]
fn StatusGlyph(
    status: Signal<AgentState>,
    size: AgentStatusSize,
    is_still: Signal<bool>,
) -> impl IntoView {
    let box_class = size.mark_class();
    move || {
        let state = status.get();
        if state == AgentState::Waiting {
            let classes = cn(&["text-warning-foreground", box_class]);
            return view! { <HandIcon class=classes /> }.into_any();
        }
        if state == AgentState::Failed {
            let classes = cn(&["text-destructive-ink", box_class]);
            return view! { <CircleXIcon class=classes /> }.into_any();
        }
        if state == AgentState::Done {
            let classes = cn(&["text-success-foreground", box_class]);
            return view! { <CircleCheckIcon class=classes /> }.into_any();
        }
        let classes = cn(&["flex items-center justify-center", box_class]);
        view! {
            <span class=classes>
                <AgentStatusDot status=status size=size is_still=is_still />
            </span>
        }
        .into_any()
    }
}

#[component]
pub fn AgentStatusMark(
    #[prop(into)] status: Signal<AgentState>,
    #[prop(optional)] size: AgentStatusSize,
    #[prop(into, optional)] is_still: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let box_class = size.mark_class();
    let data_status = move || status.get().name();
    let swap_key = Signal::derive(move || status.get().name().to_string());
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["inline-flex shrink-0", box_class, &caller_classes])
    };
    view! {
        <span data-status=data_status aria-hidden="true" class=classes>
            <Swap swap_key=swap_key class=box_class>
                <StatusGlyph status=status size=size is_still=is_still />
            </Swap>
        </span>
    }
}

#[component]
pub fn AgentStatus(
    #[prop(into)] status: Signal<AgentState>,
    #[prop(default = true)] show_label: bool,
    #[prop(optional)] reserve_width: bool,
    #[prop(optional)] size: AgentStatusSize,
    #[prop(into, optional)] is_still: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    if !show_label {
        return view! {
            <AgentStatusDot status=status size=size is_labelled=true is_still=is_still class=class />
        }
        .into_any();
    }
    let word = Signal::derive(move || status_word_of(status.get()).to_string());
    let labels = reserved_labels_of(reserve_width);
    let classes = move || {
        let tone = label_tone_of(status.get());
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            "inline-flex items-center gap-1 text-xs transition-colors duration-200",
            tone,
            &caller_classes,
        ])
    };
    view! {
        <span class=classes>
            <AgentStatusMark status=status size=size is_still=is_still />
            <WordRoll text=word labels=labels />
        </span>
    }
    .into_any()
}

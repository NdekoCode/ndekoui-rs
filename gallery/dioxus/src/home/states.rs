//! Components playing through their states, as `app/_home/states/` draws
//! them: the parts the registry's own items install, each held in one state
//! after the other.

#[path = "../../../shared/home_states.rs"]
mod data;
mod state_tile;

use std::collections::BTreeMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::RepeatIcon;
use ndekoui_dioxus::json::JsonValue;
use ndekoui_dioxus::use_prefers_reduced_motion;

use self::data::{
    AGENT_STATES, APPROVAL_STATES, CALL_STATES, CONTEXT_STATES, ContextState, EFFORT_MODEL_ID,
    EFFORT_MODELS, EFFORT_STATES, PERMISSION_STATES, PermissionState, SAVE_STATES, TRAY_STATES,
    TrayState, VOICE_STATES, approval_entry_in, call_in, compaction_in, context_budget_in, crew_in,
    field_class_in, field_text_in, listening_since_in, permission_entry, permission_result_in,
    save_labels, tray_key_in, tray_run_in,
};
use self::state_tile::StateTile;
use super::reveal::Reveal;
use super::section_heading::SectionHeading;
use crate::components::agent::agent_10::AgentRoster;
use crate::components::lib::agent_run::{AgentStatus, CallStatus};
use crate::components::prompt::prompt_01::{StatusTray, TrayKey};
use crate::components::prompt::prompt_04::{Effort, EffortControl};
use crate::components::review::review_01::{ApprovalPhase, ApprovalPrompt};
use crate::components::review::review_02::{PermissionRequestCard, use_permission_request_handle};
use crate::components::run::parts::use_context_demo::CompactStatus;
use crate::components::run::run_01::ToolCallGroup;
use crate::components::run::run_05::ContextWindowBar;
use crate::components::ui::morph_button::{MorphButton, MorphState};
use crate::components::voice::voice_01::{
    MicStatus, VoiceOrb, VoiceState, still_word_of, use_orb_script, value_of,
};

const TRAY_CARD: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 flex flex-col gap-1 rounded-[calc(var(--radius-2xl)-0.25rem)] p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const EFFORT_CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

// The pictures are inert, so nothing ever calls what they ask for: their
// handlers do nothing.

/// The microphone stays off, so a simulated voice moves the orb.
#[component]
fn VoicePicture(state: VoiceState) -> Element {
    let status = use_signal(|| MicStatus::Off);
    let orb = use_orb_script();
    let should_reduce_motion = use_prefers_reduced_motion();
    use_effect(use_reactive!(|state| {
        let is_still = should_reduce_motion();
        let has_mounted = orb.has_mounted();
        if !has_mounted {
            return;
        }
        orb.start(status);
        orb.send("state", value_of(state));
        orb.send("still", still_word_of(is_still));
    }));
    rsx! {
        div { class: "flex justify-center", VoiceOrb { orb } }
    }
}

#[component]
fn TrayPicture(state: TrayState, entered_at: f64) -> Element {
    rsx! {
        StatusTray {
            run: tray_run_in(state, entered_at),
            listening_since: listening_since_in(state, entered_at),
            listening_intensity: 1.0,
            on_retry: |_| {},
            is_retry_pressed: false,
            is_demonstrated: false,
            div { class: TRAY_CARD,
                p { class: field_class_in(state), {field_text_in(state)} }
                div { class: "flex justify-end px-0.5 pb-0.5",
                    TrayKey { mode: tray_key_in(state), on_press: |_| {}, is_pressed: false }
                }
            }
        }
    }
}

#[component]
fn PermissionPicture(state: PermissionState) -> Element {
    let handle = use_permission_request_handle();
    rsx! {
        PermissionRequestCard {
            entry: permission_entry(),
            result: permission_result_in(state),
            on_decide: |_| {},
            handle,
        }
    }
}

#[component]
fn StateShowcase() -> Element {
    rsx! {
        div { class: "grid gap-4 md:grid-cols-2 xl:grid-cols-3",
            StateTile {
                title: "Tool call",
                name: "run-01",
                href: "/components/run#run-01",
                states: CALL_STATES,
                picture: |(state, entered_at): (CallStatus, f64)| rsx! {
                    ToolCallGroup { calls: vec![call_in(state, entered_at)], attempts: BTreeMap::new() }
                },
            }
            StateTile {
                title: "Approval prompt",
                name: "review-01",
                href: "/components/review#review-01",
                states: APPROVAL_STATES,
                picture: |(state, entered_at): (ApprovalPhase, f64)| rsx! {
                    ApprovalPrompt {
                        entries: vec![approval_entry_in(state, entered_at)],
                        on_approve: |_| {},
                        on_deny: |_| {},
                        on_undo: |_| {},
                        empty_action: rsx! {},
                        is_approve_pressed: false,
                    }
                },
            }
            StateTile {
                title: "Voice orb",
                name: "voice-01",
                href: "/components/voice#voice-01",
                states: VOICE_STATES,
                picture: |(state, _): (VoiceState, f64)| rsx! {
                    VoicePicture { state }
                },
            }
            StateTile {
                title: "Prompt status",
                name: "prompt-01",
                href: "/components/prompt#prompt-01",
                states: TRAY_STATES,
                picture: |(state, entered_at): (TrayState, f64)| rsx! {
                    TrayPicture { state, entered_at }
                },
            }
            StateTile {
                title: "Context window",
                name: "run-05",
                href: "/components/run#run-05",
                states: CONTEXT_STATES,
                picture: |(state, _): (ContextState, f64)| rsx! {
                    ContextWindowBar {
                        budget: context_budget_in(state),
                        on_remove_item: |_| {},
                        on_compact: |_| {},
                        compact_status: CompactStatus::Idle,
                        can_compact: false,
                        compaction: compaction_in(state),
                        is_compact_pressed: false,
                    }
                },
            }
            StateTile {
                title: "Permission request",
                name: "review-02",
                href: "/components/review#review-02",
                states: PERMISSION_STATES,
                picture: |(state, _): (PermissionState, f64)| rsx! {
                    PermissionPicture { state }
                },
            }
            StateTile {
                title: "Agent status",
                name: "agent-10",
                href: "/components/agent#agent-10",
                states: AGENT_STATES,
                picture: |(state, _): (AgentStatus, f64)| rsx! {
                    AgentRoster { title: "Review crew", agents: crew_in(state) }
                },
            }
            StateTile {
                title: "Model and effort",
                name: "prompt-04",
                href: "/components/prompt#prompt-04",
                states: EFFORT_STATES,
                picture: |(effort, _): (Effort, f64)| rsx! {
                    EffortControl {
                        models: EFFORT_MODELS,
                        model_id: EFFORT_MODEL_ID,
                        on_model_change: |_| {},
                        effort,
                        on_effort_change: |_| {},
                        class: EFFORT_CARD,
                    }
                },
            }
            StateTile {
                title: "Morph button",
                name: "morph-button",
                href: "/kit",
                states: SAVE_STATES,
                class: "md:col-span-2 xl:col-span-1",
                picture: |(state, _): (MorphState, f64)| rsx! {
                    div { class: "flex justify-center",
                        MorphButton { state, labels: save_labels() }
                    }
                },
            }
        }
    }
}

#[component]
pub fn StatesSection(class: &'static str) -> Element {
    rsx! {
        section { aria_labelledby: "states-title", class,
            SectionHeading {
                id: "states-title",
                icon: rsx! {
                    RepeatIcon { class: "size-4" }
                },
                eyebrow: "Every state",
                lead: "See what changes",
                title: "from one state to the next",
                description: "Each component plays through its states here: queued, running, waiting on you, done, failed. Pick one to hold it. The motion between two states is part of what you install.",
            }
            Reveal { is_large: true, StateShowcase {} }
        }
    }
}

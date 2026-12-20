//! Components playing through their states, as `app/_home/states/` draws
//! them: the parts the registry's own items install, each held in one state
//! after the other.

#[path = "../../../shared/home_states.rs"]
mod data;
mod state_tile;

use std::collections::BTreeMap;

use leptos::prelude::*;
use ndekoui_leptos::icons::RepeatIcon;
use ndekoui_leptos::json::JsonValue;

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
use crate::components::review::review_02::{PermissionRequestCard, PermissionRequestHandle};
use crate::components::run::parts::use_context_demo::CompactStatus;
use crate::components::run::run_01::ToolCallGroup;
use crate::components::run::run_05::ContextWindowBar;
use crate::components::ui::morph_button::{MorphButton, MorphState};
use crate::components::voice::voice_01::{VoiceOrb, VoiceState, use_microphone_level};

const TRAY_CARD: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 flex flex-col gap-1 rounded-[calc(var(--radius-2xl)-0.25rem)] p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const EFFORT_CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The pictures are inert, so nothing ever calls what they ask for.
fn ignore<Asked: 'static>() -> Callback<Asked> {
    Callback::new(|_| {})
}

fn call_picture(state: Signal<CallStatus>, entered_at: Signal<f64>) -> impl IntoView {
    let calls = Signal::derive(move || vec![call_in(state.get(), entered_at.get())]);
    view! {
        <ToolCallGroup
            calls=calls
            attempts=BTreeMap::new()
            on_retry=None
            pressed_retry_id=Signal::stored(None)
        />
    }
}

fn approval_picture(state: Signal<ApprovalPhase>, entered_at: Signal<f64>) -> impl IntoView {
    let entries = Signal::derive(move || vec![approval_entry_in(state.get(), entered_at.get())]);
    view! {
        <ApprovalPrompt
            entries=entries
            on_approve=ignore()
            on_deny=ignore()
            on_undo=ignore()
            empty_action=|| ()
            is_approve_pressed=Signal::stored(false)
        />
    }
}

/// The microphone stays off, so a simulated voice moves the orb.
fn voice_picture(state: Signal<VoiceState>, _entered_at: Signal<f64>) -> impl IntoView {
    let microphone = use_microphone_level();
    view! {
        <div class="flex justify-center">
            <VoiceOrb state=state microphone=microphone />
        </div>
    }
}

fn tray_picture(state: Signal<TrayState>, entered_at: Signal<f64>) -> impl IntoView {
    let run = Signal::derive(move || tray_run_in(state.get(), entered_at.get()));
    let since = Signal::derive(move || listening_since_in(state.get(), entered_at.get()));
    let key_mode = Signal::derive(move || tray_key_in(state.get()));
    view! {
        <StatusTray
            run=run
            listening_since=since
            listening_intensity=Signal::stored(1.0)
            on_retry=ignore()
            is_retry_pressed=Signal::stored(false)
            is_demonstrated=Signal::stored(false)
        >
            <div class=TRAY_CARD>
                <p class=move || field_class_in(state.get())>{move || field_text_in(state.get())}</p>
                <div class="flex justify-end px-0.5 pb-0.5">
                    <TrayKey mode=key_mode on_press=ignore() is_pressed=Signal::stored(false) />
                </div>
            </div>
        </StatusTray>
    }
}

fn context_picture(state: Signal<ContextState>, _entered_at: Signal<f64>) -> impl IntoView {
    let budget = Signal::derive(move || context_budget_in(state.get()));
    let compaction = Signal::derive(move || compaction_in(state.get()));
    view! {
        <ContextWindowBar
            budget=budget
            on_remove_item=ignore()
            on_compact=ignore()
            compact_status=Signal::stored(CompactStatus::Idle)
            can_compact=Signal::stored(false)
            compaction=compaction
            is_compact_pressed=Signal::stored(false)
        />
    }
}

fn permission_picture(state: Signal<PermissionState>, _entered_at: Signal<f64>) -> impl IntoView {
    let result = Signal::derive(move || permission_result_in(state.get()));
    view! {
        <PermissionRequestCard
            entry=permission_entry()
            result=result
            on_decide=ignore()
            handle=PermissionRequestHandle::default()
            pressed=Signal::stored(None)
        />
    }
}

fn crew_picture(state: Signal<AgentStatus>, _entered_at: Signal<f64>) -> impl IntoView {
    let agents = Signal::derive(move || crew_in(state.get()));
    view! { <AgentRoster title="Review crew" agents=agents /> }
}

fn effort_picture(state: Signal<Effort>, _entered_at: Signal<f64>) -> impl IntoView {
    view! {
        <EffortControl
            models=EFFORT_MODELS
            model_id=EFFORT_MODEL_ID
            on_model_change=ignore()
            effort=state
            on_effort_change=ignore()
            class=EFFORT_CARD
        />
    }
}

fn save_picture(state: Signal<MorphState>, _entered_at: Signal<f64>) -> impl IntoView {
    view! {
        <div class="flex justify-center">
            <MorphButton state=state labels=save_labels() />
        </div>
    }
}

#[component]
fn StateShowcase() -> impl IntoView {
    view! {
        <div class="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
            <StateTile
                title="Tool call"
                name="run-01"
                href="/components/run#run-01"
                states=CALL_STATES
                picture=call_picture
            />
            <StateTile
                title="Approval prompt"
                name="review-01"
                href="/components/review#review-01"
                states=APPROVAL_STATES
                picture=approval_picture
            />
            <StateTile
                title="Voice orb"
                name="voice-01"
                href="/components/voice#voice-01"
                states=VOICE_STATES
                picture=voice_picture
            />
            <StateTile
                title="Prompt status"
                name="prompt-01"
                href="/components/prompt#prompt-01"
                states=TRAY_STATES
                picture=tray_picture
            />
            <StateTile
                title="Context window"
                name="run-05"
                href="/components/run#run-05"
                states=CONTEXT_STATES
                picture=context_picture
            />
            <StateTile
                title="Permission request"
                name="review-02"
                href="/components/review#review-02"
                states=PERMISSION_STATES
                picture=permission_picture
            />
            <StateTile
                title="Agent status"
                name="agent-10"
                href="/components/agent#agent-10"
                states=AGENT_STATES
                picture=crew_picture
            />
            <StateTile
                title="Model and effort"
                name="prompt-04"
                href="/components/prompt#prompt-04"
                states=EFFORT_STATES
                picture=effort_picture
            />
            <StateTile
                title="Morph button"
                name="morph-button"
                href="/kit"
                states=SAVE_STATES
                class="md:col-span-2 xl:col-span-1"
                picture=save_picture
            />
        </div>
    }
}

#[component]
pub fn StatesSection(class: &'static str) -> impl IntoView {
    view! {
        <section aria-labelledby="states-title" class=class>
            <SectionHeading
                id="states-title"
                icon=RepeatIcon
                eyebrow="Every state"
                lead="See what changes"
                title="from one state to the next"
                description="Each component plays through its states here: queued, running, waiting on you, done, failed. Pick one to hold it. The motion between two states is part of what you install."
            />
            <Reveal is_large=true>
                <StateShowcase />
            </Reveal>
        </section>
    }
}

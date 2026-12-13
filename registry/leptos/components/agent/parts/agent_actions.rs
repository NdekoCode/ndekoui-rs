#![allow(dead_code, reason = "each item uses only some of the action pieces")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, RotateCcwIcon};
use ndekoui_leptos::motion::{Presence, PresenceMode, use_presence_list, use_row_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::agent_run::{AgentStatus, ApprovalRequest, ApprovalStatus, RunAgent};
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;

const KEY_HINT: &str = "ms-0.5 hidden group-focus-visible/row:inline-flex";

fn approval_with_status_of<'a>(
    approvals: &'a [ApprovalRequest],
    agent_id: &str,
    status: ApprovalStatus,
) -> Option<&'a ApprovalRequest> {
    approvals.iter().find(|approval| {
        let is_for_agent = approval.agent_id.as_deref() == Some(agent_id);
        let has_status = approval.status == status;
        is_for_agent && has_status
    })
}

/// The approval the agent waits on, if any.
pub fn pending_approval_of<'a>(
    approvals: &'a [ApprovalRequest],
    agent_id: &str,
) -> Option<&'a ApprovalRequest> {
    approval_with_status_of(approvals, agent_id, ApprovalStatus::Pending)
}

/// The approval a person gave the agent, if any.
pub fn approved_approval_of<'a>(
    approvals: &'a [ApprovalRequest],
    agent_id: &str,
) -> Option<&'a ApprovalRequest> {
    approval_with_status_of(approvals, agent_id, ApprovalStatus::Approved)
}

fn tab_index_of(has_key_hints: bool) -> Option<i32> {
    if has_key_hints {
        return Some(-1);
    }
    None
}

/// What the actions show under an agent, each a row that enters and leaves.
#[derive(Clone, Debug, PartialEq)]
enum ActionRow {
    /// Approve, with the title of the approval.
    Approve(String),
    Retry,
    /// The trace of an approval given.
    Approved,
}

impl ActionRow {
    const fn key(&self) -> &'static str {
        match self {
            Self::Approve(_) => "approve",
            Self::Retry => "retry",
            Self::Approved => "approved",
        }
    }
}

fn action_rows_of(
    agent: &RunAgent,
    approvals: &[ApprovalRequest],
    has_retry: bool,
) -> Vec<ActionRow> {
    let pending = pending_approval_of(approvals, &agent.id);
    let approved = approved_approval_of(approvals, &agent.id);
    let is_failed = agent.status == AgentStatus::Failed;
    let can_retry = is_failed && has_retry;
    let is_not_pending = pending.is_none();
    let shows_trace = approved.is_some() && is_not_pending;
    let mut rows = Vec::new();
    if let Some(pending) = pending {
        rows.push(ActionRow::Approve(pending.title.clone()));
    }
    if can_retry {
        rows.push(ActionRow::Retry);
    }
    if shows_trace {
        rows.push(ActionRow::Approved);
    }
    rows
}

fn key_hint_of(has_key_hints: bool, key: &'static str) -> Option<AnyView> {
    if !has_key_hints {
        return None;
    }
    let hint = view! { <Kbd class=KEY_HINT>{key}</Kbd> };
    Some(hint.into_any())
}

/// Approve and Retry under an agent, and the trace of an approval given.
/// Inside a tree the row keeps the focus and A or R decide: the buttons
/// leave the tab order and show their key while the row, marked
/// `group/row`, has visible focus.
#[component]
pub fn AgentActions(
    #[prop(into)] agent: Signal<RunAgent>,
    #[prop(into)] approvals: Signal<Vec<ApprovalRequest>>,
    #[prop(optional_no_strip)] on_approve: Option<Callback<String>>,
    #[prop(optional_no_strip)] on_retry: Option<Callback<String>>,
    #[prop(optional)] has_key_hints: bool,
    /// Called after Approve or Retry, once the pressed button is about to
    /// leave.
    #[prop(into, optional)]
    on_decided: Option<Callback<String>>,
    /// Shows Approve held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_approve_pressed: Signal<bool>,
    /// Shows Retry held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_retry_pressed: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let has_retry = on_retry.is_some();
    let rows = Signal::derive(move || {
        let current = agent.get();
        approvals.with(|all| action_rows_of(&current, all, has_retry))
    });
    let list = use_presence_list(rows, ActionRow::key, PresenceMode::Sync);
    let approve = Callback::new(move |event: ev::MouseEvent| {
        event.stop_propagation();
        let agent_id = agent.with_untracked(|current| current.id.clone());
        let pending = approvals.with_untracked(|all| pending_approval_of(all, &agent_id).cloned());
        let Some(pending) = pending else {
            return;
        };
        if let Some(on_approve) = on_approve {
            on_approve.run(pending.id);
        }
        if let Some(on_decided) = on_decided {
            on_decided.run(agent_id);
        }
    });
    let retry = Callback::new(move |event: ev::MouseEvent| {
        event.stop_propagation();
        let agent_id = agent.with_untracked(|current| current.id.clone());
        if let Some(on_retry) = on_retry {
            on_retry.run(agent_id.clone());
        }
        if let Some(on_decided) = on_decided {
            on_decided.run(agent_id);
        }
    });
    let agent_name = Signal::derive(move || agent.with(|current| current.name.clone()));
    view! {
        <For each=move || list.rows() key=|row| row.key let:row>
            {
                let presence = use_row_presence(row.presence, motion);
                match row.item {
                    ActionRow::Approve(title) => {
                        view! {
                            <ApproveRow
                                title=title
                                presence=presence
                                has_key_hints=has_key_hints
                                is_pressed=is_approve_pressed
                                on_click=approve
                            />
                        }
                            .into_any()
                    }
                    ActionRow::Retry => {
                        view! {
                            <RetryRow
                                agent_name=agent_name
                                presence=presence
                                has_key_hints=has_key_hints
                                is_pressed=is_retry_pressed
                                on_click=retry
                            />
                        }
                            .into_any()
                    }
                    ActionRow::Approved => view! { <ApprovedRow presence=presence /> }.into_any(),
                }
            }
        </For>
    }
}

/// The approval the agent waits on, and its Approve button.
#[component]
fn ApproveRow(
    title: String,
    presence: Presence,
    has_key_hints: bool,
    is_pressed: Signal<bool>,
    on_click: Callback<ev::MouseEvent>,
) -> impl IntoView {
    let label = format!("Approve: {title}");
    let pressed_class = Signal::derive(move || pressed_solid_of(is_pressed.get()).to_string());
    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex flex-wrap items-center gap-x-3 gap-y-1.5 pt-1.5">
                <p class="text-foreground/85 min-w-0 text-xs leading-5">{title}</p>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    tabindex=tab_index_of(has_key_hints)
                    on_click=on_click
                    attr:aria-label=label
                    class=pressed_class
                >
                    <CheckIcon />
                    "Approve"
                    {key_hint_of(has_key_hints, "A")}
                </Button>
            </div>
        </div>
    }
}

/// The Retry button of a failed agent.
#[component]
fn RetryRow(
    agent_name: Signal<String>,
    presence: Presence,
    has_key_hints: bool,
    is_pressed: Signal<bool>,
    on_click: Callback<ev::MouseEvent>,
) -> impl IntoView {
    let label = move || format!("Retry {}", agent_name.get());
    let pressed_class = Signal::derive(move || pressed_quiet_of(is_pressed.get()).to_string());
    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="pt-1.5">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    tabindex=tab_index_of(has_key_hints)
                    on_click=on_click
                    attr:aria-label=label
                    class=pressed_class
                >
                    <RotateCcwIcon />
                    "Retry"
                    {key_hint_of(has_key_hints, "R")}
                </Button>
            </div>
        </div>
    }
}

/// The trace of an approval given.
#[component]
fn ApprovedRow(presence: Presence) -> impl IntoView {
    view! {
        <p
            class="text-muted-foreground overflow-hidden text-xs"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <span class="flex items-center gap-1.5 pt-1">
                <CheckIcon class="text-success-foreground size-3.5 shrink-0" />
                "Approved by you"
            </span>
        </p>
    }
}

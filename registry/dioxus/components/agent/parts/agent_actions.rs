#![allow(dead_code, reason = "each item uses only some of the action pieces")]

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, RotateCcwIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

/// Approve and Retry under an agent, and the trace of an approval given.
/// Inside a tree the row keeps the focus and A or R decide: the buttons
/// leave the tab order and show their key while the row, marked
/// `group/row`, has visible focus.
#[component]
pub fn AgentActions(
    agent: RunAgent,
    approvals: Vec<ApprovalRequest>,
    on_approve: Option<EventHandler<String>>,
    on_retry: Option<EventHandler<String>>,
    #[props(default)] has_key_hints: bool,
    /// Called after Approve or Retry, once the pressed button is about to
    /// leave.
    on_decided: Option<EventHandler<String>>,
    /// Shows Approve held down, for a demonstration that presses it.
    #[props(default)]
    is_approve_pressed: bool,
    /// Shows Retry held down, for a demonstration that presses it.
    #[props(default)]
    is_retry_pressed: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let has_retry = on_retry.is_some();
    let rows = action_rows_of(&agent, &approvals, has_retry);
    let list = use_presence_list(&rows, ActionRow::key, PresenceMode::Sync);
    let pending = pending_approval_of(&approvals, &agent.id);
    let pending_id = pending.map(|approval| approval.id.clone());
    let agent_id = agent.id.clone();
    let decided_id = agent.id.clone();
    let approve = use_callback(move |()| {
        let Some(pending_id) = pending_id.clone() else {
            return;
        };
        if let Some(on_approve) = on_approve {
            on_approve.call(pending_id);
        }
        if let Some(on_decided) = on_decided {
            on_decided.call(decided_id.clone());
        }
    });
    let retry = use_callback(move |()| {
        if let Some(on_retry) = on_retry {
            on_retry.call(agent_id.clone());
        }
        if let Some(on_decided) = on_decided {
            on_decided.call(agent_id.clone());
        }
    });
    let views = list.rows().into_iter().map(|row| match row.item {
        ActionRow::Approve(title) => rsx! {
            ApproveRow {
                key: "{row.key}",
                title,
                presence: row.presence,
                motion,
                has_key_hints,
                is_pressed: is_approve_pressed,
                on_press: approve,
            }
        },
        ActionRow::Retry => rsx! {
            RetryRow {
                key: "{row.key}",
                agent_name: agent.name.clone(),
                presence: row.presence,
                motion,
                has_key_hints,
                is_pressed: is_retry_pressed,
                on_press: retry,
            }
        },
        ActionRow::Approved => rsx! {
            ApprovedRow { key: "{row.key}", presence: row.presence, motion }
        },
    });
    rsx! {
        {views}
    }
}

/// Inside a tree, a key pressed on an action stays on it: it is not the
/// row's key.
fn kept_on_button(event: KeyboardEvent, has_key_hints: bool) {
    if !has_key_hints {
        return;
    }
    event.stop_propagation();
}

/// The approval the agent waits on, and its Approve button.
#[component]
fn ApproveRow(
    title: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    has_key_hints: bool,
    is_pressed: bool,
    on_press: Callback<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let label = format!("Approve: {title}");
    let pressed_class = pressed_solid_of(is_pressed);
    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex flex-wrap items-center gap-x-3 gap-y-1.5 pt-1.5",
                p { class: "text-foreground/85 min-w-0 text-xs leading-5", "{title}" }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    tabindex: tab_index_of(has_key_hints),
                    onclick: move |event: MouseEvent| {
                        event.stop_propagation();
                        on_press.call(());
                    },
                    onkeydown: move |event: KeyboardEvent| kept_on_button(event, has_key_hints),
                    "aria-label": label,
                    class: pressed_class,
                    CheckIcon {}
                    "Approve"
                    if has_key_hints {
                        Kbd { class: KEY_HINT, "A" }
                    }
                }
            }
        }
    }
}

/// The Retry button of a failed agent.
#[component]
fn RetryRow(
    agent_name: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    has_key_hints: bool,
    is_pressed: bool,
    on_press: Callback<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let label = format!("Retry {agent_name}");
    let pressed_class = pressed_quiet_of(is_pressed);
    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "pt-1.5",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    tabindex: tab_index_of(has_key_hints),
                    onclick: move |event: MouseEvent| {
                        event.stop_propagation();
                        on_press.call(());
                    },
                    onkeydown: move |event: KeyboardEvent| kept_on_button(event, has_key_hints),
                    "aria-label": label,
                    class: pressed_class,
                    RotateCcwIcon {}
                    "Retry"
                    if has_key_hints {
                        Kbd { class: KEY_HINT, "R" }
                    }
                }
            }
        }
    }
}

/// The trace of an approval given.
#[component]
fn ApprovedRow(presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        p {
            class: "text-muted-foreground overflow-hidden text-xs",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: "flex items-center gap-1.5 pt-1",
                CheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
                "Approved by you"
            }
        }
    }
}

use gpui::ClickEvent;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{CheckIcon, RotateCcwIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{AgentStatus, ApprovalRequest, ApprovalStatus, RunAgent};
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;

fn key_hint_look() -> Look {
    Look::new()
        .ml_0p5()
        .hidden()
        .group_focus_visible("row", |look| look.flex())
}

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

pub fn pending_approval_of<'a>(
    approvals: &'a [ApprovalRequest],
    agent_id: &str,
) -> Option<&'a ApprovalRequest> {
    approval_with_status_of(approvals, agent_id, ApprovalStatus::Pending)
}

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

#[derive(Clone, Debug, PartialEq)]
enum ActionRow {
    Approve(String),
    Retry,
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

pub struct AgentActions {
    key: Key,
    agent: RunAgent,
    approvals: Vec<ApprovalRequest>,
    on_approve: Option<EventHandler<String>>,
    on_retry: Option<EventHandler<String>>,
    has_key_hints: bool,
    on_decided: Option<EventHandler<String>>,
    is_approve_pressed: bool,
    is_retry_pressed: bool,
}

component!(AgentActions);

#[allow(dead_code)]
impl AgentActions {
    #[track_caller]
    pub fn new(agent: RunAgent, approvals: Vec<ApprovalRequest>) -> Self {
        Self {
            key: Key::here(),
            agent,
            approvals,
            on_approve: None,
            on_retry: None,
            has_key_hints: false,
            on_decided: None,
            is_approve_pressed: false,
            is_retry_pressed: false,
        }
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Some(Callback::new(on_approve));
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(String) + 'static) -> Self {
        self.on_retry = Some(Callback::new(on_retry));
        self
    }

    pub fn has_key_hints(mut self, has_key_hints: bool) -> Self {
        self.has_key_hints = has_key_hints;
        self
    }

    pub fn on_decided(mut self, on_decided: impl Fn(String) + 'static) -> Self {
        self.on_decided = Some(Callback::new(on_decided));
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn is_retry_pressed(mut self, is_retry_pressed: bool) -> Self {
        self.is_retry_pressed = is_retry_pressed;
        self
    }
}

impl RenderOnce for AgentActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent,
            approvals,
            on_approve,
            on_retry,
            has_key_hints,
            on_decided,
            is_approve_pressed,
            is_retry_pressed,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let has_retry = on_retry.is_some();
        let rows = action_rows_of(&agent, &approvals, has_retry);
        let list = use_presence_list(window, cx, &rows, ActionRow::key, PresenceMode::Sync);
        let pending = pending_approval_of(&approvals, &agent.id);
        let pending_id = pending.map(|approval| approval.id.clone());
        let agent_id = agent.id.clone();
        let decided_id = agent.id.clone();
        let approve = use_callback(window, cx, {
            let on_decided = on_decided.clone();
            move |()| {
                let Some(pending_id) = pending_id.clone() else {
                    return;
                };
                if let Some(on_approve) = on_approve.clone() {
                    on_approve.call(pending_id);
                }
                if let Some(on_decided) = on_decided.clone() {
                    on_decided.call(decided_id.clone());
                }
            }
        });
        let retry = use_callback(window, cx, move |()| {
            if let Some(on_retry) = on_retry.clone() {
                on_retry.call(agent_id.clone());
            }
            if let Some(on_decided) = on_decided.clone() {
                on_decided.call(agent_id.clone());
            }
        });
        let views = list.rows().into_iter().map(|row| match row.item {
            ActionRow::Approve(title) => ApproveRow::new(row.presence, motion)
                .key(row.key)
                .title(title)
                .has_key_hints(has_key_hints)
                .is_pressed(is_approve_pressed)
                .on_press({
                    let approve = approve.clone();
                    move |event| approve.call(event)
                })
                .into_any_element(),
            ActionRow::Retry => RetryRow::new(row.presence, motion)
                .key(row.key)
                .agent_name(agent.name.clone())
                .has_key_hints(has_key_hints)
                .is_pressed(is_retry_pressed)
                .on_press({
                    let retry = retry.clone();
                    move |event| retry.call(event)
                })
                .into_any_element(),
            ActionRow::Approved => ApprovedRow::new(row.presence, motion)
                .key(row.key)
                .into_any_element(),
        });
        Roots::new().children(views)
    }
}

fn kept_on_button(has_key_hints: bool) {
    if !has_key_hints {
        return;
    }
    stop_propagation();
}

struct ApproveRow {
    key: Key,
    title: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    has_key_hints: bool,
    is_pressed: bool,
    on_press: Callback<()>,
}

component!(ApproveRow);

impl ApproveRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            presence,
            motion,
            has_key_hints: false,
            is_pressed: false,
            on_press: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn has_key_hints(mut self, has_key_hints: bool) -> Self {
        self.has_key_hints = has_key_hints;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_press(mut self, on_press: impl Fn(()) + 'static) -> Self {
        self.on_press = Callback::new(on_press);
        self
    }
}

impl RenderOnce for ApproveRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            presence,
            motion,
            has_key_hints,
            is_pressed,
            on_press,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let label = format!("Approve: {title}");
        let pressed_look = pressed_solid_of(is_pressed);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_1p5()
                            .pt_1p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground.opacity(0.85))
                                    .min_w_0()
                                    .text_xs()
                                    .line_height(rems(1.25)),
                            )
                            .child(title),
                    )
                    .child(
                        Button::new()
                            .look(pressed_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .when_some(tab_index_of(has_key_hints), |parent, tabindex| {
                                parent.tabindex(tabindex)
                            })
                            .on_click(move |_: ClickEvent| {
                                stop_propagation();
                                on_press.call(());
                            })
                            .on_key_down(move |_| kept_on_button(has_key_hints))
                            .aria_label(label)
                            .child(CheckIcon::new())
                            .child("Approve")
                            .when(has_key_hints, |parent| {
                                parent.child(Kbd::new().look(key_hint_look()).child("A"))
                            }),
                    ),
            )
            .carried(presence)
    }
}

struct RetryRow {
    key: Key,
    agent_name: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    has_key_hints: bool,
    is_pressed: bool,
    on_press: Callback<()>,
}

component!(RetryRow);

impl RetryRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            agent_name: String::new(),
            presence,
            motion,
            has_key_hints: false,
            is_pressed: false,
            on_press: Callback::new(|_| {}),
        }
    }

    pub fn agent_name(mut self, agent_name: impl Into<String>) -> Self {
        self.agent_name = agent_name.into();
        self
    }

    pub fn has_key_hints(mut self, has_key_hints: bool) -> Self {
        self.has_key_hints = has_key_hints;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_press(mut self, on_press: impl Fn(()) + 'static) -> Self {
        self.on_press = Callback::new(on_press);
        self
    }
}

impl RenderOnce for RetryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent_name,
            presence,
            motion,
            has_key_hints,
            is_pressed,
            on_press,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let label = format!("Retry {agent_name}");
        let pressed_look = pressed_quiet_of(is_pressed);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div().look(Look::new().pt_1p5()).child(
                    Button::new()
                        .look(pressed_look)
                        .r#type("button")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .when_some(tab_index_of(has_key_hints), |parent, tabindex| {
                            parent.tabindex(tabindex)
                        })
                        .on_click(move |_: ClickEvent| {
                            stop_propagation();
                            on_press.call(());
                        })
                        .on_key_down(move |_| kept_on_button(has_key_hints))
                        .aria_label(label)
                        .child(RotateCcwIcon::new())
                        .child("Retry")
                        .when(has_key_hints, |parent| {
                            parent.child(Kbd::new().look(key_hint_look()).child("R"))
                        }),
                ),
            )
            .carried(presence)
    }
}

struct ApprovedRow {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(ApprovedRow);

impl ApprovedRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
        }
    }
}

impl RenderOnce for ApprovedRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence, motion, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new()
                    .text_color(theme().muted_foreground)
                    .overflow_hidden()
                    .text_xs()
                    .line_height(rems(1.0)),
                presence.look(),
            ]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5().pt_1())
                    .child(
                        CheckIcon::new().look(
                            Look::new()
                                .text_color(theme().success_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    )
                    .child("Approved by you"),
            )
            .carried(presence)
    }
}

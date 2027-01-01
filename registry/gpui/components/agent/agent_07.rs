use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CheckIcon, ChevronsUpDownIcon, ListCollapseIcon, PauseIcon, PlayIcon, StopIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::agent_run::{
    AgentStatus as AgentState, ApprovalDecision, ApprovalRequest, ApprovalStatus, CallStatus,
    RiskLevel, RunAgent, RunAgentPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus, SeriesSlot,
    Timespan, ToolCall, ToolCallPatch, elapsed_of, format_duration, series_color_of,
};
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::motion_presets::{fade_presence, row_presence_of};
use crate::components::lib::run_session::{RunBatch, apply_batch_at, batch_of, resting_of};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::live_duration::{ClockGate, LiveDuration, use_live_now};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::parts::agent_status::{AgentStatusDot, AgentStatusSize};
use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::cost_figure::CostFigure;
use super::parts::crew::coder;
use super::parts::demo::DECIDE_AFTER_MS;
use super::parts::focus_later::focus_later;
use super::parts::keyed_height::KeyedHeight;
use super::parts::tool_tile::{ToolTile, ToolTileSize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MonitorMode {
    Idle,
    Running,
    Waiting,
    Paused,
    Stopped,
    Done,
    Failed,
}

const MODES: [MonitorMode; 7] = [
    MonitorMode::Idle,
    MonitorMode::Running,
    MonitorMode::Waiting,
    MonitorMode::Paused,
    MonitorMode::Stopped,
    MonitorMode::Done,
    MonitorMode::Failed,
];

impl MonitorMode {
    const fn word(self) -> &'static str {
        match self {
            Self::Idle => "Not started",
            Self::Running => "Running",
            Self::Waiting => "Waiting on you",
            Self::Paused => "Paused",
            Self::Stopped => "Stopped",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Paused => "paused",
            Self::Stopped => "stopped",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }

    const fn dot(self) -> AgentState {
        match self {
            Self::Idle | Self::Paused | Self::Stopped => AgentState::Idle,
            Self::Running => AgentState::Running,
            Self::Waiting => AgentState::Waiting,
            Self::Done => AgentState::Done,
            Self::Failed => AgentState::Failed,
        }
    }
}

fn mode_words() -> Vec<String> {
    let words = MODES.into_iter().map(|mode| mode.word().to_string());
    words.collect()
}

fn waiting_tint_look() -> Look {
    Look::new().bg(theme().warning.opacity(0.14))
}

fn failed_tint_look() -> Look {
    Look::new().bg(theme().destructive.opacity(0.12))
}

fn ticking_time_look() -> Look {
    Look::new().min_w_8()
}

fn monitor_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const TOGGLE_SELECTOR: &str = "[data-monitor-toggle]";

fn monitor_mode_of(status: RunStatus, is_paused: bool) -> MonitorMode {
    match status {
        RunStatus::Cancelled => return MonitorMode::Stopped,
        RunStatus::Done => return MonitorMode::Done,
        RunStatus::Failed => return MonitorMode::Failed,
        _ => {}
    }
    if is_paused {
        return MonitorMode::Paused;
    }
    match status {
        RunStatus::Waiting => MonitorMode::Waiting,
        RunStatus::Running => MonitorMode::Running,
        _ => MonitorMode::Idle,
    }
}

fn is_ended_mode(mode: MonitorMode) -> bool {
    matches!(
        mode,
        MonitorMode::Done | MonitorMode::Stopped | MonitorMode::Failed
    )
}

fn is_ticking_in(mode: MonitorMode) -> bool {
    matches!(mode, MonitorMode::Running | MonitorMode::Waiting)
}

fn is_open_call(call: &ToolCall) -> bool {
    matches!(call.status, CallStatus::Running | CallStatus::Waiting)
}

fn is_finished_call(call: &ToolCall) -> bool {
    matches!(call.status, CallStatus::Done | CallStatus::Failed)
}

fn current_call_of(calls: &[ToolCall]) -> Option<ToolCall> {
    let open = calls.iter().rfind(|call| is_open_call(call));
    open.cloned()
}

fn pending_approval_for(
    approvals: &[ApprovalRequest],
    call: Option<&ToolCall>,
) -> Option<ApprovalRequest> {
    let call = call?;
    let found = approvals.iter().find(|approval| {
        let is_for_call = approval.id == call.id;
        let is_pending = approval.status == ApprovalStatus::Pending;
        is_for_call && is_pending
    });
    found.cloned()
}

fn finished_duration_of(call: &ToolCall) -> String {
    let end = call.ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(call.timespan(), end);
    format_duration(elapsed)
}

fn lower_first(text: &str) -> String {
    let mut letters = text.chars();
    let Some(first) = letters.next() else {
        return String::new();
    };
    let lowered: String = first.to_lowercase().collect();
    let rest = letters.as_str();
    format!("{lowered}{rest}")
}

#[derive(Clone)]
struct StripPart {
    key: String,
    start: f64,
    share: f64,
    is_open: bool,
    look: Look,
}

const GROW_STEP_MS: u32 = 1000;

const MIN_PART_SHARE: f64 = 0.012;

fn grow_look() -> Look {
    Look::new()
        .transition(Moves::MOVE, 1000, Curve::Linear)
        .motion_reduce(|look| look.no_transition())
}

fn glide_look() -> Look {
    Look::new()
        .transition(Moves::MOVE, 300, Curve::InOutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn part_frame_look() -> Look {
    Look::new().absolute().inset_0().overflow_hidden()
}

fn part_fill_look() -> Look {
    Look::new().absolute().inset_0()
}

fn lead_of(is_ticking: bool, should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    if is_ticking {
        return f64::from(GROW_STEP_MS);
    }
    0.0
}

fn travel_of(is_ticking: bool) -> Look {
    if is_ticking {
        return grow_look();
    }
    glide_look()
}

fn waiting_part() -> Look {
    cn([
        waiting_tint_look(),
        Look::new().hatch(hatch_of(theme().warning, 60.0)),
    ])
}

fn failed_part() -> Look {
    cn([
        failed_tint_look(),
        Look::new().hatch(hatch_of(theme().destructive, 55.0)),
    ])
}

fn solid_part_of(call: &ToolCall, series: SeriesSlot, is_current: bool) -> Look {
    let color = series_color_of(series);
    if call.status == CallStatus::Failed {
        return failed_part();
    }
    if is_current {
        return Look::new().bg(color);
    }
    Look::new().bg(color.opacity(0.42))
}

fn is_gate_call(call: &ToolCall, approvals: &[ApprovalRequest]) -> bool {
    approvals.iter().any(|approval| approval.id == call.id)
}

fn part_look_of(
    call: &ToolCall,
    approvals: &[ApprovalRequest],
    series: SeriesSlot,
    current: Option<&ToolCall>,
) -> Look {
    if is_gate_call(call, approvals) {
        return waiting_part();
    }
    let current_id = current.map(|shown| shown.id.as_str());
    let is_current = current_id == Some(call.id.as_str());
    solid_part_of(call, series, is_current)
}

fn first_start_of(calls: &[ToolCall]) -> Option<f64> {
    calls.iter().find_map(|call| call.started_at)
}

fn last_moment_of(calls: &[ToolCall], reach: f64) -> f64 {
    let mut last: Option<f64> = None;
    for call in calls {
        let has_started = call.started_at.is_some();
        if !has_started {
            continue;
        }
        let end = call.ended_at.unwrap_or(reach);
        let previous = last.unwrap_or(end);
        last = Some(previous.max(end));
    }
    last.unwrap_or(reach)
}

fn strip_end_of(calls: &[ToolCall], reach: f64, is_ticking: bool) -> f64 {
    if is_ticking {
        return reach;
    }
    last_moment_of(calls, reach)
}

fn strip_parts_of(
    calls: &[ToolCall],
    approvals: &[ApprovalRequest],
    series: SeriesSlot,
    current: Option<&ToolCall>,
    reach: f64,
    end: f64,
    window_ms: f64,
) -> Vec<StripPart> {
    let first_start = first_start_of(calls);
    let origin = first_start.unwrap_or(reach);
    let lived = end - origin;
    let longest = lived.max(window_ms);
    let whole = longest.max(1.0);
    let mut parts = Vec::new();
    for call in calls {
        let Some(started_at) = call.started_at else {
            continue;
        };
        let since_origin = (started_at - origin).max(0.0);
        let elapsed = elapsed_of(call.timespan(), reach);
        let share = elapsed / whole;
        let part = StripPart {
            key: call.id.clone(),
            start: since_origin / whole,
            share: share.max(MIN_PART_SHARE),
            is_open: is_open_call(call),
            look: part_look_of(call, approvals, series, current),
        };
        parts.push(part);
    }
    parts
}

fn frame_style_of(part: &StripPart) -> Look {
    let end = part.start + part.share;
    let offset = end - 1.0;
    Look::new().translate_x(relative(offset as f32))
}

fn fill_style_of(part: &StripPart) -> Look {
    let offset = 1.0 - part.share;
    let moved = Look::new().translate_x(relative(offset as f32));
    cn([part.look.clone(), moved])
}

fn boundary_style_of(part: &StripPart) -> Look {
    Look::new().translate_x(relative(part.start as f32))
}

fn frame_birth_of(part: &StripPart) -> Look {
    if !part.is_open {
        return Look::new();
    }
    let born_at = part.start - 1.0;
    Look::new().starting(|look| look.translate_x(relative(born_at as f32)))
}

fn fill_birth_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().starting(|look| look.translate_x(relative(1.0)));
    }
    Look::new()
}

fn later_parts_of(parts: &[StripPart]) -> Vec<StripPart> {
    let later = parts.get(1..).unwrap_or_default();
    later.to_vec()
}

fn summary_of(mode: MonitorMode, finished_count: usize) -> String {
    let steps = count_of(finished_count, "step", None);
    match mode {
        MonitorMode::Done => format!("Done after {steps}"),
        MonitorMode::Stopped => format!("Stopped by you after {steps}"),
        MonitorMode::Failed => format!("Failed after {steps}"),
        MonitorMode::Idle => "Waits for its first step".to_string(),
        _ => "Thinking about the next step".to_string(),
    }
}

fn step_title_of(call: &ToolCall, pending: Option<&ApprovalRequest>) -> String {
    let Some(pending) = pending else {
        return call.label.clone();
    };
    pending.title.clone()
}

fn cost_note_of(is_ended: bool) -> &'static str {
    if is_ended {
        return "in total";
    }
    "so far"
}

fn note_of(call: &ToolCall) -> String {
    if call.status == CallStatus::Failed {
        let error = call.error.clone();
        return error.unwrap_or_default();
    }
    String::new()
}

fn failed_tone_of(is_failed: bool) -> Look {
    if is_failed {
        return Look::new().text_color(theme().muted_foreground);
    }
    Look::new()
}

fn newest_finished_of(calls: &[ToolCall]) -> Vec<ToolCall> {
    let finished = calls.iter().filter(|call| is_finished_call(call));
    let newest_first = finished.rev();
    newest_first.cloned().collect()
}

fn finished_count_of(calls: &[ToolCall]) -> usize {
    let finished = calls.iter().filter(|call| is_finished_call(call));
    finished.count()
}

fn pause_label_of(is_paused: bool, name: &str) -> String {
    if is_paused {
        return format!("Resume {name}");
    }
    format!("Pause {name}")
}

fn fold_label_of(is_folded: bool) -> &'static str {
    if is_folded {
        return "Unfold the monitor";
    }
    "Fold the monitor into a bar"
}

fn can_pause_in(mode: MonitorMode) -> bool {
    matches!(mode, MonitorMode::Running | MonitorMode::Paused)
}

fn can_stop_in(mode: MonitorMode) -> bool {
    let can_pause = can_pause_in(mode);
    let is_waiting = mode == MonitorMode::Waiting;
    can_pause || is_waiting
}

fn cost_of(agent: &RunAgent) -> f64 {
    agent.cost_usd.unwrap_or(0.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Appearance {
    Bar,
    Card,
}

fn look_of(is_folded: bool) -> Appearance {
    if is_folded {
        return Appearance::Bar;
    }
    Appearance::Card
}

fn expanded_of(is_folded: bool) -> String {
    let is_expanded = !is_folded;
    is_expanded.to_string()
}

#[derive(Clone, Debug, PartialEq)]
struct StepView {
    key: String,
    agent_name: String,
    mode: MonitorMode,
    current: Option<ToolCall>,
    pending: Option<ApprovalRequest>,
    finished_count: usize,
}

fn step_key_of(
    current: Option<&ToolCall>,
    pending: Option<&ApprovalRequest>,
    mode: MonitorMode,
) -> String {
    let current_key = current.map_or("rest", |call| call.id.as_str());
    let pending_key = pending.map_or("free", |approval| approval.id.as_str());
    format!("{current_key}-{pending_key}-{}", mode.name())
}

#[derive(Clone, Debug, PartialEq)]
struct Ask {
    call: ToolCall,
    approval: ApprovalRequest,
}

fn asks_of(current: Option<ToolCall>, pending: Option<ApprovalRequest>) -> Vec<Ask> {
    let Some(call) = current else {
        return Vec::new();
    };
    let Some(approval) = pending else {
        return Vec::new();
    };
    vec![Ask { call, approval }]
}

fn first_agent_of(run: &RunSnapshot) -> RunAgent {
    let Some(first) = run.agents.first() else {
        return RunAgent::default();
    };
    first.clone()
}

fn fold_glyph_of(is_folded: bool) -> AnyElement {
    if is_folded {
        return ChevronsUpDownIcon::new().into_any_element();
    }
    ListCollapseIcon::new().into_any_element()
}

fn pause_glyph_of(is_paused: bool) -> AnyElement {
    if is_paused {
        return PlayIcon::new().into_any_element();
    }
    PauseIcon::new().into_any_element()
}

fn card_look() -> Look {
    Look::new().flex().flex_col().gap_4().p_4()
}

fn frame_look_of(part: &StripPart, travel: Look) -> Look {
    let birth = frame_birth_of(part);
    cn([part_frame_look(), travel, birth])
}

fn fill_look_of(part: &StripPart, travel: Look) -> Look {
    let birth = fill_birth_of(part.is_open);
    cn([part_fill_look(), travel, birth])
}

fn boundary_look_of(travel: Look) -> Look {
    cn([Look::new().absolute().inset_0(), travel])
}

pub struct Agent07 {
    key: Key,
}

component!(Agent07);
ndekoui_gpui::default_new!(Agent07);

#[allow(dead_code)]
impl Agent07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let run = state.run.clone();
        let agent = first_agent_of(&run);
        let is_ended = run.ended_at.is_some();
        let can_replay = is_ended && !is_autoplaying;
        let announcement = announcement_of(&run, state.is_paused);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let is_allow_pressed = pressed == Some("allow");
        let kept = use_kept_height(window, cx);
        let change_pause = EventHandler::new({
            let session = session.clone();
            move |should_pause: bool| session.act(pause_action_of(should_pause))
        });
        let allow = EventHandler::new({
            let session = session.clone();
            move |approval_id: String| session.act(MonitorAction::Allow(approval_id))
        });
        let deny = EventHandler::new({
            let session = session.clone();
            move |approval_id: String| session.act(MonitorAction::Deny(approval_id))
        });
        let stop = EventHandler::new({
            let session = session.clone();
            move |()| session.act(MonitorAction::Stop)
        });
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(31.5))
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    AgentMonitor::new(agent, run.calls.clone(), run.status, run.approvals.clone())
                        .is_paused(state.is_paused)
                        .on_pause_change(move |event| change_pause.call(event))
                        .on_stop(move |event| stop.call(event))
                        .on_allow(move |event| allow.call(event))
                        .on_deny(move |event| deny.call(event))
                        .window_ms(WINDOW_MS)
                        .is_allow_pressed(is_allow_pressed),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Costs are illustrative"),
                    )
                    .child(ReplayButton::new().is_shown(can_replay).on_replay({
                        let session = session.clone();
                        move |_| session.restart()
                    })),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

struct AgentMonitor {
    key: Key,
    agent: RunAgent,
    calls: Vec<ToolCall>,
    status: RunStatus,
    approvals: Vec<ApprovalRequest>,
    is_paused: bool,
    on_pause_change: EventHandler<bool>,
    on_stop: EventHandler<()>,
    on_allow: EventHandler<String>,
    on_deny: EventHandler<String>,
    window_ms: f64,
    is_allow_pressed: bool,
}

component!(AgentMonitor);

impl AgentMonitor {
    #[track_caller]
    pub fn new(
        agent: RunAgent,
        calls: Vec<ToolCall>,
        status: RunStatus,
        approvals: Vec<ApprovalRequest>,
    ) -> Self {
        Self {
            key: Key::here(),
            agent,
            calls,
            status,
            approvals,
            is_paused: false,
            on_pause_change: Callback::new(|_| {}),
            on_stop: Callback::new(|_| {}),
            on_allow: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
            window_ms: 0.0,
            is_allow_pressed: false,
        }
    }

    pub fn is_paused(mut self, is_paused: bool) -> Self {
        self.is_paused = is_paused;
        self
    }

    pub fn on_pause_change(mut self, on_pause_change: impl Fn(bool) + 'static) -> Self {
        self.on_pause_change = Callback::new(on_pause_change);
        self
    }

    pub fn on_stop(mut self, on_stop: impl Fn(()) + 'static) -> Self {
        self.on_stop = Callback::new(on_stop);
        self
    }

    pub fn on_allow(mut self, on_allow: impl Fn(String) + 'static) -> Self {
        self.on_allow = Callback::new(on_allow);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn(String) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }

    pub fn window_ms(mut self, window_ms: f64) -> Self {
        self.window_ms = window_ms;
        self
    }

    pub fn is_allow_pressed(mut self, is_allow_pressed: bool) -> Self {
        self.is_allow_pressed = is_allow_pressed;
        self
    }
}

impl RenderOnce for AgentMonitor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent,
            calls,
            status,
            approvals,
            is_paused,
            on_pause_change,
            on_stop,
            on_allow,
            on_deny,
            window_ms,
            is_allow_pressed,
            ..
        } = self;

        let is_folded = use_signal(window, cx, || false);
        let folded = is_folded();
        let body_id = use_id(window, cx);
        let mode = monitor_mode_of(status, is_paused);
        let current = current_call_of(&calls);
        let pending = pending_approval_for(&approvals, current.as_ref());
        let section_label = format!("{} at work", agent.name);
        let fold_label = fold_label_of(folded);
        let expanded = expanded_of(folded);
        let folded_key = folded.to_string();
        let toggle_folded = {
            let folded = folded.clone();
            move |_: ClickEvent| is_folded.set(!folded)
        };
        let toggle_pause = EventHandler::new({
            let is_paused = is_paused.clone();
            move |_: ClickEvent| on_pause_change.call(!is_paused)
        });
        let stop = EventHandler::new(move |_: ClickEvent| {
            on_stop.call(());
            focus_later(TOGGLE_SELECTOR.to_string());
        });
        let allow = EventHandler::new(move |approval_id: String| {
            on_allow.call(approval_id);
            focus_later(TOGGLE_SELECTOR.to_string());
        });
        let deny = EventHandler::new(move |approval_id: String| {
            on_deny.call(approval_id);
            focus_later(TOGGLE_SELECTOR.to_string());
        });
        let look = look_of(folded);
        let looks = use_swap(window, cx, &look, |shown: &Appearance| *shown);
        let look_rows = looks.rows();
        let fade = fade_presence();
        div()
            .look(monitor_look())
            .role(Role::Region)
            .aria_label(section_label)
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .absolute()
                            .right_2p5()
                            .top_2p5()
                            .z(10),
                    )
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_expanded(expanded == "true")
                    .aria_label(fold_label)
                    .on_click(toggle_folded)
                    .data("monitor-toggle", true)
                    .child(
                        Swap::new()
                            .swap_key(folded_key.clone())
                            .content(move || fold_glyph_of(folded)),
                    ),
            )
            .child(
                KeyedHeight::new().change_key(folded_key).child(
                    div()
                        .look(Look::new().relative())
                        .children(look_rows.into_iter().map(|row| {
                            MonitorLook::new(
                                row.item,
                                row.presence,
                                fade,
                                agent.clone(),
                                mode,
                                calls.clone(),
                                approvals.clone(),
                            )
                            .key(format!("{:?}", row.key))
                            .body_id(body_id.clone())
                            .when_some(current.clone(), |parent, current| parent.current(current))
                            .when_some(pending.clone(), |parent, pending| parent.pending(pending))
                            .is_paused(is_paused)
                            .window_ms(window_ms)
                            .is_allow_pressed(is_allow_pressed)
                            .on_toggle_pause({
                                let toggle_pause = toggle_pause.clone();
                                move |event| toggle_pause.call(event)
                            })
                            .on_stop({
                                let stop = stop.clone();
                                move |event| stop.call(event)
                            })
                            .on_allow({
                                let allow = allow.clone();
                                move |event| allow.call(event)
                            })
                            .on_deny({
                                let deny = deny.clone();
                                move |event| deny.call(event)
                            })
                        })),
                ),
            )
    }
}

#[allow(dead_code)]
struct MonitorLook {
    key: Key,
    look: Appearance,
    presence: PresenceRow,
    motion: PresenceMotion,
    body_id: String,
    agent: RunAgent,
    mode: MonitorMode,
    current: Option<ToolCall>,
    pending: Option<ApprovalRequest>,
    is_paused: bool,
    calls: Vec<ToolCall>,
    approvals: Vec<ApprovalRequest>,
    window_ms: f64,
    is_allow_pressed: bool,
    on_toggle_pause: EventHandler<ClickEvent>,
    on_stop: EventHandler<ClickEvent>,
    on_allow: EventHandler<String>,
    on_deny: EventHandler<String>,
}

component!(MonitorLook);

#[allow(dead_code)]
impl MonitorLook {
    #[track_caller]
    pub fn new(
        look: Appearance,
        presence: PresenceRow,
        motion: PresenceMotion,
        agent: RunAgent,
        mode: MonitorMode,
        calls: Vec<ToolCall>,
        approvals: Vec<ApprovalRequest>,
    ) -> Self {
        Self {
            key: Key::here(),
            look,
            presence,
            motion,
            body_id: String::new(),
            agent,
            mode,
            current: None,
            pending: None,
            is_paused: false,
            calls,
            approvals,
            window_ms: 0.0,
            is_allow_pressed: false,
            on_toggle_pause: Callback::new(|_| {}),
            on_stop: Callback::new(|_| {}),
            on_allow: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
        }
    }

    pub fn body_id(mut self, body_id: impl Into<String>) -> Self {
        self.body_id = body_id.into();
        self
    }

    pub fn current(mut self, current: ToolCall) -> Self {
        self.current = Some(current);
        self
    }

    pub fn pending(mut self, pending: ApprovalRequest) -> Self {
        self.pending = Some(pending);
        self
    }

    pub fn is_paused(mut self, is_paused: bool) -> Self {
        self.is_paused = is_paused;
        self
    }

    pub fn window_ms(mut self, window_ms: f64) -> Self {
        self.window_ms = window_ms;
        self
    }

    pub fn is_allow_pressed(mut self, is_allow_pressed: bool) -> Self {
        self.is_allow_pressed = is_allow_pressed;
        self
    }

    pub fn on_toggle_pause(mut self, on_toggle_pause: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_toggle_pause = Callback::new(on_toggle_pause);
        self
    }

    pub fn on_stop(mut self, on_stop: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_stop = Callback::new(on_stop);
        self
    }

    pub fn on_allow(mut self, on_allow: impl Fn(String) + 'static) -> Self {
        self.on_allow = Callback::new(on_allow);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn(String) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }
}

impl RenderOnce for MonitorLook {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            look,
            presence,
            motion,
            agent,
            mode,
            current,
            pending,
            is_paused,
            calls,
            approvals,
            window_ms,
            is_allow_pressed,
            on_toggle_pause,
            on_stop,
            on_allow,
            on_deny,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let is_card = look == Appearance::Card;
        let own_card_look = is_card.then(|| card_look());
        div()
            .look(cn([own_card_look.unwrap_or_default(), presence.look()]))
            .map(|parent| {
                if is_card {
                    return parent.children(
                        MonitorCard::new(agent.clone(), mode, calls.clone(), approvals.clone())
                            .when_some(current.clone(), |parent, current| parent.current(current))
                            .when_some(pending.clone(), |parent, pending| parent.pending(pending))
                            .is_paused(is_paused)
                            .window_ms(window_ms)
                            .is_allow_pressed(is_allow_pressed)
                            .on_toggle_pause(move |event| on_toggle_pause.call(event))
                            .on_stop(move |event| on_stop.call(event))
                            .on_allow(move |event| on_allow.call(event))
                            .on_deny(move |event| on_deny.call(event))
                            .roots(window, cx),
                    );
                }
                parent.child(
                    MonitorBar::new(agent.clone(), mode)
                        .when_some(current.clone(), |parent, current| parent.current(current)),
                )
            })
            .carried(presence)
    }
}

fn bar_step_of(current: Option<ToolCall>, mode: MonitorMode, is_ticking: bool) -> Roots {
    let Some(call) = current else {
        let word = lower_first(mode.word());
        return Roots::new().child(format!("{word}, "));
    };
    let label = lower_first(&call.label);
    Roots::new()
        .child(format!("{label}, "))
        .child(
            LiveDuration::new()
                .item(call.timespan())
                .is_running(is_ticking),
        )
        .child(", ")
}

struct MonitorBar {
    key: Key,
    agent: RunAgent,
    mode: MonitorMode,
    current: Option<ToolCall>,
}

component!(MonitorBar);

impl MonitorBar {
    #[track_caller]
    pub fn new(agent: RunAgent, mode: MonitorMode) -> Self {
        Self {
            key: Key::here(),
            agent,
            mode,
            current: None,
        }
    }

    pub fn current(mut self, current: ToolCall) -> Self {
        self.current = Some(current);
        self
    }
}

impl RenderOnce for MonitorBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            agent,
            mode,
            current,
            ..
        } = self;

        let is_ticking = is_ticking_in(mode);
        let cost = cost_of(&agent);
        let step = bar_step_of(current, mode, is_ticking);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_11()
                    .items_center()
                    .gap_2p5()
                    .py_2()
                    .pl_3p5()
                    .pr_12(),
            )
            .child(AgentStatusDot::new(mode.dot()))
            .child(
                html::sentence()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(agent.name.clone()),
                    )
                    .child(", ")
                    .child(step)
                    .child(CostFigure::new().usd(cost)),
            )
    }
}

struct IconAction {
    key: Key,
    label: String,
    onclick: EventHandler<ClickEvent>,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(IconAction);

impl IconAction {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            onclick: Callback::new(|_| {}),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.onclick = Callback::new(on_click);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for IconAction {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for IconAction {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            onclick,
            look,
            children,
            ..
        } = self;

        let own_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            own_look,
            Look::new().text_color(theme().muted_foreground),
            caller_looks,
        ]);
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(looks)
                    .aria_label(label.clone())
                    .on_click(move |event| onclick.call(event))
                    .children(children),
            )
            .child(TooltipContent::new().child(label))
    }
}

struct MonitorCard {
    key: Key,
    agent: RunAgent,
    mode: MonitorMode,
    current: Option<ToolCall>,
    pending: Option<ApprovalRequest>,
    is_paused: bool,
    calls: Vec<ToolCall>,
    approvals: Vec<ApprovalRequest>,
    window_ms: f64,
    is_allow_pressed: bool,
    on_toggle_pause: EventHandler<ClickEvent>,
    on_stop: EventHandler<ClickEvent>,
    on_allow: EventHandler<String>,
    on_deny: EventHandler<String>,
}

roots!(MonitorCard);

impl MonitorCard {
    #[track_caller]
    pub fn new(
        agent: RunAgent,
        mode: MonitorMode,
        calls: Vec<ToolCall>,
        approvals: Vec<ApprovalRequest>,
    ) -> Self {
        Self {
            key: Key::here(),
            agent,
            mode,
            current: None,
            pending: None,
            is_paused: false,
            calls,
            approvals,
            window_ms: 0.0,
            is_allow_pressed: false,
            on_toggle_pause: Callback::new(|_| {}),
            on_stop: Callback::new(|_| {}),
            on_allow: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
        }
    }

    pub fn current(mut self, current: ToolCall) -> Self {
        self.current = Some(current);
        self
    }

    pub fn pending(mut self, pending: ApprovalRequest) -> Self {
        self.pending = Some(pending);
        self
    }

    pub fn is_paused(mut self, is_paused: bool) -> Self {
        self.is_paused = is_paused;
        self
    }

    pub fn window_ms(mut self, window_ms: f64) -> Self {
        self.window_ms = window_ms;
        self
    }

    pub fn is_allow_pressed(mut self, is_allow_pressed: bool) -> Self {
        self.is_allow_pressed = is_allow_pressed;
        self
    }

    pub fn on_toggle_pause(mut self, on_toggle_pause: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_toggle_pause = Callback::new(on_toggle_pause);
        self
    }

    pub fn on_stop(mut self, on_stop: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_stop = Callback::new(on_stop);
        self
    }

    pub fn on_allow(mut self, on_allow: impl Fn(String) + 'static) -> Self {
        self.on_allow = Callback::new(on_allow);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn(String) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }
}

impl RenderRoots for MonitorCard {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            agent,
            mode,
            current,
            pending,
            is_paused,
            calls,
            approvals,
            window_ms,
            is_allow_pressed,
            on_toggle_pause,
            on_stop,
            on_allow,
            on_deny,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let fade = fade_presence();
        let is_ticking = is_ticking_in(mode);
        let shows_pause = can_pause_in(mode);
        let shows_stop = can_stop_in(mode);
        let pause_label = pause_label_of(is_paused, &agent.name);
        let stop_label = format!("Stop {}", agent.name);
        let paused_key = is_paused.to_string();
        let model = agent.model.clone().unwrap_or_default();
        let finished_count = finished_count_of(&calls);
        let key = step_key_of(current.as_ref(), pending.as_ref(), mode);
        let step = StepView {
            key,
            agent_name: agent.name.clone(),
            mode,
            current: current.clone(),
            pending: pending.clone(),
            finished_count,
        };
        let steps = use_swap(window, cx, &step, |shown: &StepView| shown.key.clone());
        let step_rows = steps.rows();
        let asks = asks_of(current.clone(), pending);
        let ask_list = use_presence_list(
            window,
            cx,
            &asks,
            |ask: &Ask| ask.approval.id.clone(),
            PresenceMode::Sync,
        );
        let ask_rows = ask_list.rows();
        let cost = cost_of(&agent);
        let is_ended = is_ended_mode(mode);
        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3().pr_9())
                    .child(
                        AgentTile::new(agent.series)
                            .name(agent.name.clone())
                            .size(AgentTileSize::Lg),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(Look::new().flex().items_baseline().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(agent.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(model),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        AgentStatusDot::new(mode.dot()).size(AgentStatusSize::Sm),
                                    )
                                    .child(WordRoll::new().text(mode.word()).labels(mode_words())),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center())
                            .when(shows_pause, |parent| {
                                parent.child(
                                    IconAction::new()
                                        .label(pause_label)
                                        .on_click(move |event| on_toggle_pause.call(event))
                                        .child(
                                            Swap::new()
                                                .swap_key(paused_key)
                                                .content(move || pause_glyph_of(is_paused)),
                                        ),
                                )
                            })
                            .when(shows_stop, |parent| {
                                parent.child(
                                    IconAction::new()
                                        .look(
                                            Look::new().hover(|look| {
                                                look.text_color(theme().destructive_ink)
                                            }),
                                        )
                                        .label(stop_label)
                                        .on_click(move |event| on_stop.call(event))
                                        .child(StopIcon::new()),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .child(
                        div()
                            .look(Look::new().flex().items_start().gap_3())
                            .child(
                                div()
                                    .look(Look::new().relative().min_w_0().flex_1())
                                    .children(step_rows.into_iter().map(|row| {
                                        StepRow::new(row.item, row.presence, fade)
                                            .key(row.key.clone())
                                    })),
                            )
                            .child(MonitorFigure::new().usd(cost).is_ended(is_ended)),
                    )
                    .children(ask_rows.into_iter().map(|row| {
                        AskRow::new(row.item, row.presence, row_motion)
                            .key(row.key.clone())
                            .is_allow_pressed(is_allow_pressed)
                            .on_allow({
                                let on_allow = on_allow.clone();
                                move |event| on_allow.call(event)
                            })
                            .on_deny({
                                let on_deny = on_deny.clone();
                                move |event| on_deny.call(event)
                            })
                    })),
            )
            .child(
                TimeStrip::new(calls.clone(), approvals, agent.series)
                    .when_some(current, |parent, current| parent.current(current))
                    .is_ticking(is_ticking)
                    .window_ms(window_ms),
            )
            .child(FinishedSteps::new(calls))
    }
}

fn step_line_of(
    agent_name: &str,
    current: &ToolCall,
    is_asking: bool,
    is_ticking: bool,
) -> AnyElement {
    if is_asking {
        return div()
            .look(
                Look::new()
                    .text_color(theme().warning_foreground)
                    .text_xs()
                    .line_height(rems(1.25)),
            )
            .child(format!("{agent_name} needs your OK"))
            .into_any_element();
    }
    div()
        .look(
            Look::new()
                .text_color(theme().muted_foreground)
                .flex()
                .items_baseline()
                .gap_2()
                .text_xs()
                .line_height(rems(1.25)),
        )
        .child(
            div()
                .look(Look::new().font_family(MONO))
                .child(current.tool.clone()),
        )
        .child(
            LiveDuration::new()
                .look(ticking_time_look())
                .item(current.timespan())
                .is_running(is_ticking),
        )
        .into_any_element()
}

fn step_identity_of(step: StepView) -> AnyElement {
    let Some(current) = step.current else {
        let summary = summary_of(step.mode, step.finished_count);
        return div()
            .look(
                Look::new()
                    .flex()
                    .min_h_11()
                    .items_center()
                    .text_size(px(15.0))
                    .line_height(rems(1.5))
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(summary)
            .into_any_element();
    };
    let is_ticking = is_ticking_in(step.mode);
    let is_asking = step.pending.is_some();
    let title = step_title_of(&current, step.pending.as_ref());
    let line = step_line_of(&step.agent_name, &current, is_asking, is_ticking);
    div()
        .look(Look::new().flex().min_h_11().items_start().gap_3())
        .child(
            ToolTile::new()
                .tool(current.tool.clone())
                .size(ToolTileSize::Lg),
        )
        .child(
            div()
                .look(Look::new().min_w_0().flex_1())
                .child(line)
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_size(px(15.0))
                                .line_height(rems(1.5))
                                .font_weight(FontWeight::MEDIUM)
                                .balance(),
                        )
                        .child(title),
                ),
        )
        .into_any_element()
}

struct StepRow {
    key: Key,
    step: StepView,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(step: StepView, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            step,
            presence,
            motion,
        }
    }
}

impl RenderOnce for StepRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let identity = step_identity_of(step);
        div()
            .look(presence.look())
            .child(identity)
            .carried(presence)
    }
}

struct MonitorFigure {
    key: Key,
    usd: f64,
    is_ended: bool,
}

component!(MonitorFigure);

impl MonitorFigure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            usd: 0.0,
            is_ended: false,
        }
    }

    pub fn usd(mut self, usd: f64) -> Self {
        self.usd = usd;
        self
    }

    pub fn is_ended(mut self, is_ended: bool) -> Self {
        self.is_ended = is_ended;
        self
    }
}

impl RenderOnce for MonitorFigure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { usd, is_ended, .. } = self;

        let note = cost_note_of(is_ended);
        div()
            .look(Look::new().flex_shrink_0().text_right())
            .child(
                CostFigure::new()
                    .look(
                        Look::new()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .usd(usd),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(note),
            )
    }
}

struct AskRow {
    key: Key,
    ask: Ask,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_allow_pressed: bool,
    on_allow: EventHandler<String>,
    on_deny: EventHandler<String>,
}

component!(AskRow);

impl AskRow {
    #[track_caller]
    pub fn new(ask: Ask, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            ask,
            presence,
            motion,
            is_allow_pressed: false,
            on_allow: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
        }
    }

    pub fn is_allow_pressed(mut self, is_allow_pressed: bool) -> Self {
        self.is_allow_pressed = is_allow_pressed;
        self
    }

    pub fn on_allow(mut self, on_allow: impl Fn(String) + 'static) -> Self {
        self.on_allow = Callback::new(on_allow);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn(String) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }
}

impl RenderOnce for AskRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            ask,
            presence,
            motion,
            is_allow_pressed,
            on_allow,
            on_deny,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let asked = ask.approval.command.clone();
        let command = asked.unwrap_or_else(|| ask.call.label.clone());
        let waiting_since = Timespan {
            started_at: ask.approval.requested_at,
            ended_at: None,
        };
        let allow_id = ask.approval.id.clone();
        let deny_id = ask.approval.id.clone();
        let allow_look = pressed_solid_of(is_allow_pressed);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3().pt_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.04))
                                    .flex()
                                    .items_start()
                                    .gap_2()
                                    .rounded(theme().radius_lg)
                                    .py_2()
                                    .pl_3()
                                    .pr_1p5(),
                            )
                            .child(
                                html::inline()
                                    .look(cn([
                                        Look::new().font_family(MONO),
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .py_0p5()
                                            .font_family(MONO)
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    ]))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .select_none(),
                                            )
                                            .data("aria-hidden", true)
                                            .child("$ "),
                                    )
                                    .child(command.clone()),
                            )
                            .child(
                                CopyButton::new()
                                    .text(command.clone())
                                    .label("Copy the command"),
                            ),
                    )
                    .when_some(ask.approval.detail.clone(), |parent, detail| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                )
                                .child(detail),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_2())
                            .child(
                                Button::new()
                                    .look(allow_look)
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_: ClickEvent| on_allow.call(allow_id.clone()))
                                    .child(CheckIcon::new())
                                    .child("Allow"),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_: ClickEvent| on_deny.call(deny_id.clone()))
                                    .child("Deny"),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .ml_auto()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Waiting ")
                                    .child(
                                        LiveDuration::new()
                                            .look(ticking_time_look())
                                            .item(waiting_since)
                                            .is_running(true),
                                    ),
                            ),
                    ),
            )
            .carried(presence)
    }
}

struct FinishedSteps {
    key: Key,
    calls: Vec<ToolCall>,
}

component!(FinishedSteps);

impl FinishedSteps {
    #[track_caller]
    pub fn new(calls: Vec<ToolCall>) -> Self {
        Self {
            key: Key::here(),
            calls,
        }
    }
}

impl RenderOnce for FinishedSteps {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { calls, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let newest_first = newest_finished_of(&calls);
        let has_finished = !newest_first.is_empty();
        let list = use_presence_list(
            window,
            cx,
            &newest_first,
            |call: &ToolCall| call.id.clone(),
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(Look::new().flex().flex_col().gap_1())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Finished steps"),
            )
            .when(!has_finished, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.5)),
                        )
                        .child("Each step lands here when it ends"),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Finished steps")
                    .children(rows.into_iter().map(|row| {
                        FinishedStep::new(row.item, row.presence, motion).key(row.key.clone())
                    })),
            )
    }
}

struct FinishedStep {
    key: Key,
    call: ToolCall,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FinishedStep);

impl FinishedStep {
    #[track_caller]
    pub fn new(call: ToolCall, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            call,
            presence,
            motion,
        }
    }
}

impl RenderOnce for FinishedStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            call,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let is_failed = call.status == CallStatus::Failed;
        let label_look = cn([
            Look::new()
                .truncate()
                .text_size(px(13.0))
                .line_height(rems(1.5)),
            failed_tone_of(is_failed),
        ]);
        let note = note_of(&call);
        let has_note = !note.is_empty();
        let duration = finished_duration_of(&call);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3().py_1())
                    .child(
                        ToolTile::new()
                            .tool(call.tool.clone())
                            .size(ToolTileSize::Sm),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(div().look(label_look).child(call.label.clone()))
                            .when(has_note, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().destructive_ink)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(note),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.5))
                                    .tabular(),
                            )
                            .child(duration),
                    ),
            )
            .carried(presence)
    }
}

struct TimeStrip {
    key: Key,
    calls: Vec<ToolCall>,
    approvals: Vec<ApprovalRequest>,
    series: SeriesSlot,
    current: Option<ToolCall>,
    is_ticking: bool,
    window_ms: f64,
}

component!(TimeStrip);

impl TimeStrip {
    #[track_caller]
    pub fn new(calls: Vec<ToolCall>, approvals: Vec<ApprovalRequest>, series: SeriesSlot) -> Self {
        Self {
            key: Key::here(),
            calls,
            approvals,
            series,
            current: None,
            is_ticking: false,
            window_ms: 0.0,
        }
    }

    pub fn current(mut self, current: ToolCall) -> Self {
        self.current = Some(current);
        self
    }

    pub fn is_ticking(mut self, is_ticking: bool) -> Self {
        self.is_ticking = is_ticking;
        self
    }

    pub fn window_ms(mut self, window_ms: f64) -> Self {
        self.window_ms = window_ms;
        self
    }
}

impl RenderOnce for TimeStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            calls,
            approvals,
            series,
            current,
            is_ticking,
            window_ms,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let now = use_live_now(window, cx, u64::from(GROW_STEP_MS), is_ticking);
        let lead = lead_of(is_ticking, should_reduce_motion());
        let reach = now() + lead;
        let end = strip_end_of(&calls, reach, is_ticking);
        let parts = strip_parts_of(
            &calls,
            &approvals,
            series,
            current.as_ref(),
            reach,
            end,
            window_ms,
        );
        let later_parts = later_parts_of(&parts);
        let travel = travel_of(is_ticking);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .relative()
                    .h_1p5()
                    .overflow_hidden()
                    .rounded_full(),
            )
            .data("aria-hidden", true)
            .children(parts.into_iter().map(|part| {
                div()
                    .id(part.key.clone())
                    .look(cn([
                        frame_look_of(&part, travel.clone()),
                        frame_style_of(&part),
                    ]))
                    .child(div().look(cn([
                        fill_look_of(&part, travel.clone()),
                        fill_style_of(&part),
                    ])))
            }))
            .children(later_parts.into_iter().map(|part| {
                div()
                    .id(format!("boundary-{}", part.key))
                    .look(cn([
                        boundary_look_of(travel.clone()),
                        boundary_style_of(&part),
                    ]))
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().card)
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left_neg_px()
                                .w_0p5(),
                        ),
                    )
            }))
    }
}

const GATE_ID: &str = "tests-ask";

const ALLOWED_RUN_ID: &str = "tests-repeat";

const COMMAND: &str = "pnpm test checkout.spec.ts --repeat 20";

const CODER_ID: &str = "coder";

const WINDOW_MS: f64 = 18_000.0;

const LOOP_AFTER_MS: f64 = 3000.0;

fn gate() -> ApprovalRequest {
    ApprovalRequest {
        id: GATE_ID.to_string(),
        title: "Run the checkout tests 20 times".to_string(),
        risk: RiskLevel::Low,
        agent_id: Some(CODER_ID.to_string()),
        command: Some(COMMAND.to_string()),
        detail: Some(
            "It runs in the sandbox and writes only the test report. About 30 seconds.".to_string(),
        ),
        ..ApprovalRequest::default()
    }
}

fn initial_run() -> RunSnapshot {
    let agent = RunAgent {
        parent_id: None,
        cost_usd: Some(0.0),
        ..coder()
    };
    RunSnapshot {
        id: "coder-monitor".to_string(),
        title: "Fix the flaky checkout test".to_string(),
        agents: vec![agent],
        ..RunSnapshot::default()
    }
}

fn started(id: &str, tool: &str, label: &str) -> RunEvent {
    let call = ToolCall {
        id: id.to_string(),
        tool: tool.to_string(),
        label: label.to_string(),
        status: CallStatus::Running,
        agent_id: Some(CODER_ID.to_string()),
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn call_updated(id: &str, patch: ToolCallPatch) -> RunEvent {
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

fn finished(id: &str, label: &str) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        label: Some(label.to_string()),
        ..ToolCallPatch::default()
    };
    call_updated(id, patch)
}

fn agent_updated(patch: RunAgentPatch) -> RunEvent {
    RunEvent::AgentUpdated {
        id: CODER_ID.to_string(),
        patch,
    }
}

fn spent(cost_usd: f64) -> RunEvent {
    let patch = RunAgentPatch {
        cost_usd: Some(cost_usd),
        ..RunAgentPatch::default()
    };
    agent_updated(patch)
}

fn agent_status(status: AgentState) -> RunEvent {
    let patch = RunAgentPatch {
        status: Some(status),
        ..RunAgentPatch::default()
    };
    agent_updated(patch)
}

#[derive(Clone, Debug, PartialEq)]
struct MonitorState {
    run: RunSnapshot,
    is_paused: bool,
    paused_at: f64,
}

#[derive(Clone, Debug, PartialEq)]
enum MonitorAction {
    Events(RunBatch),
    Pause,
    Resume,
    Allow(String),
    Deny(String),
    Stop,
}

type MonitorStep = SessionStep<MonitorState, MonitorAction>;

fn initial() -> MonitorState {
    MonitorState {
        run: initial_run(),
        is_paused: false,
        paused_at: 0.0,
    }
}

fn with_events(state: &MonitorState, events: Vec<RunEvent>, now: f64) -> MonitorState {
    let run = apply_batch_at(&state.run, &batch_of(events), now);
    MonitorState {
        run,
        ..state.clone()
    }
}

fn with_resume(state: &MonitorState, now: f64) -> MonitorState {
    let resumed = MonitorState {
        is_paused: false,
        ..state.clone()
    };
    let current = current_call_of(&state.run.calls);
    let Some(current) = current else {
        return resumed;
    };
    let Some(started_at) = current.started_at else {
        return resumed;
    };
    let paused_for = now - state.paused_at;
    let patch = ToolCallPatch {
        started_at: Some(started_at + paused_for),
        ..ToolCallPatch::default()
    };
    let shifted = call_updated(&current.id, patch);
    with_events(&resumed, vec![shifted], now)
}

fn with_allow(state: &MonitorState, approval_id: &str, now: f64) -> MonitorState {
    let resolution = RunEvent::ApprovalResolved {
        id: approval_id.to_string(),
        decision: ApprovalDecision::Approved,
        scope: None,
    };
    let events = vec![
        resolution,
        finished(GATE_ID, "You allowed the 20 test runs"),
        started(
            ALLOWED_RUN_ID,
            "shell",
            "Running the checkout tests 20 times",
        ),
    ];
    with_events(state, events, now)
}

fn with_deny(state: &MonitorState, approval_id: &str, now: f64) -> MonitorState {
    let resolution = RunEvent::ApprovalResolved {
        id: approval_id.to_string(),
        decision: ApprovalDecision::Denied,
        scope: None,
    };
    let refused = ToolCallPatch {
        status: Some(CallStatus::Failed),
        label: Some("Did not run the tests 20 times".to_string()),
        error: Some("Denied by you".to_string()),
        ..ToolCallPatch::default()
    };
    let events = vec![resolution, call_updated(GATE_ID, refused)];
    with_events(state, events, now)
}

fn with_stop(state: &MonitorState, now: f64) -> MonitorState {
    let current = current_call_of(&state.run.calls);
    let mut events = Vec::new();
    if let Some(current) = current {
        let stopped = ToolCallPatch {
            status: Some(CallStatus::Failed),
            error: Some("Stopped by you".to_string()),
            ..ToolCallPatch::default()
        };
        events.push(call_updated(&current.id, stopped));
    }
    events.push(agent_status(AgentState::Idle));
    events.push(RunEvent::RunFinished(RunOutcome::Cancelled));
    let stopped = with_events(state, events, now);
    MonitorState {
        is_paused: false,
        ..stopped
    }
}

fn apply_at(state: &MonitorState, action: &MonitorAction, now: f64) -> MonitorState {
    match action {
        MonitorAction::Pause => MonitorState {
            is_paused: true,
            paused_at: now,
            ..state.clone()
        },
        MonitorAction::Resume => with_resume(state, now),
        MonitorAction::Allow(approval_id) => with_allow(state, approval_id, now),
        MonitorAction::Deny(approval_id) => with_deny(state, approval_id, now),
        MonitorAction::Stop => with_stop(state, now),
        MonitorAction::Events(events) => {
            let run = apply_batch_at(&state.run, events, now);
            MonitorState {
                run,
                ..state.clone()
            }
        }
    }
}

fn reducer(state: &MonitorState, action: &MonitorAction) -> MonitorState {
    apply_at(state, action, now_ms())
}

fn landing(after: f64, events: Vec<RunEvent>) -> MonitorStep {
    let action = MonitorAction::Events(batch_of(events));
    SessionStep::new(after, action)
}

fn is_gate_decided(state: &MonitorState) -> bool {
    let calls = &state.run.calls;
    let gate = calls.iter().find(|call| call.id == GATE_ID);
    let is_waiting = gate.is_some_and(|call| call.status == CallStatus::Waiting);
    !is_waiting
}

fn is_held(state: &MonitorState) -> bool {
    let is_stopped = state.run.status == RunStatus::Cancelled;
    state.is_paused || is_stopped
}

fn pause_action_of(should_pause: bool) -> MonitorAction {
    if should_pause {
        return MonitorAction::Pause;
    }
    MonitorAction::Resume
}

fn script() -> Vec<MonitorStep> {
    let asking = ToolCallPatch {
        status: Some(CallStatus::Waiting),
        ..ToolCallPatch::default()
    };
    let allow = MonitorAction::Allow(GATE_ID.to_string());
    vec![
        landing(
            500.0,
            vec![
                RunEvent::RunStarted { title: None },
                agent_status(AgentState::Running),
            ],
        ),
        landing(
            300.0,
            vec![started(
                "read-spec",
                "read_file",
                "Reading checkout.spec.ts",
            )],
        ),
        landing(
            1300.0,
            vec![finished("read-spec", "Read checkout.spec.ts"), spent(0.004)],
        ),
        landing(
            400.0,
            vec![started("run-tests", "shell", "Running the checkout tests")],
        ),
        landing(
            2600.0,
            vec![
                finished("run-tests", "Ran the checkout tests: 1 of 12 failed"),
                spent(0.011),
            ],
        ),
        landing(
            500.0,
            vec![started("read-mock", "read_file", "Reading payment-mock.ts")],
        ),
        landing(
            1100.0,
            vec![finished("read-mock", "Read payment-mock.ts"), spent(0.016)],
        ),
        landing(
            400.0,
            vec![started(
                "edit-mock",
                "edit_file",
                "Raising the payment timeout to 8s",
            )],
        ),
        landing(
            1500.0,
            vec![
                finished("edit-mock", "Raised the payment timeout to 8s"),
                spent(0.024),
            ],
        ),
        landing(
            400.0,
            vec![
                started(GATE_ID, "shell", "Asking to run the tests 20 times"),
                call_updated(GATE_ID, asking),
                RunEvent::ApprovalRequested(gate()),
            ],
        ),
        SessionStep::new(DECIDE_AFTER_MS, allow)
            .by(StepBy::Person)
            .press("allow")
            .answered_when(is_gate_decided),
        landing(
            3000.0,
            vec![
                finished(
                    ALLOWED_RUN_ID,
                    "Ran the checkout tests 20 times: all passed",
                ),
                spent(0.031),
            ],
        ),
        landing(
            500.0,
            vec![started(
                "changelog",
                "edit_file",
                "Writing the fix into CHANGELOG.md",
            )],
        ),
        landing(
            1200.0,
            vec![
                finished("changelog", "Wrote the fix into CHANGELOG.md"),
                spent(0.035),
            ],
        ),
        landing(300.0, vec![started("commit", "git", "Committing the fix")]),
        landing(
            900.0,
            vec![
                finished(
                    "commit",
                    "Committed \u{201c}Raise the payment mock timeout\u{201d}",
                ),
                spent(0.038),
                agent_status(AgentState::Done),
                RunEvent::RunFinished(RunOutcome::Done),
            ],
        ),
    ]
}

fn session_config() -> SessionConfig<MonitorState, MonitorAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_at);
    let config = SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS);
    config.hold_while(is_held)
}

fn announcement_of(run: &RunSnapshot, is_paused: bool) -> String {
    let mode = monitor_mode_of(run.status, is_paused);
    let current = current_call_of(&run.calls);
    let word = mode.word();
    let name = coder().name;
    let Some(current) = current else {
        return format!("{name}: {word}");
    };
    format!("{name}: {word}. {}", current.label)
}

use std::collections::BTreeMap;

use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, RotateCcwIcon};
use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    CallStatus, RunEvent, RunOutcome, RunSnapshot, Timespan, ToolCall, ToolCallPatch, reduce_run,
};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::run_session::{RunBatch, apply_batch_at, batch_of, resting_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::{CallStatusMark, call_status_word_of};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::json_view::{JsonView, json_text_of};
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::collapse::Collapse;
use super::parts::scenario::{
    PAGE_ERROR, RUN_TITLE, page_input, page_output, search_input, search_output, sheet_input,
    sheet_output,
};

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn ticking_time_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .min_w_8()
        .text_right()
        .text_xs()
        .line_height(rems(1.0))
}

const RETRY_MS: u64 = 1300;

const RETRY_AFTER_MS: f64 = 2500.0;

const LOOP_AFTER_MS: f64 = 3000.0;

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn is_active_status(status: CallStatus) -> bool {
    let is_queued = status == CallStatus::Queued;
    let is_running = status == CallStatus::Running;
    let is_waiting = status == CallStatus::Waiting;
    is_queued || is_running || is_waiting
}

fn retry_word_of(status: CallStatus) -> &'static str {
    if status == CallStatus::Running {
        return "Second try";
    }
    if status == CallStatus::Failed {
        return "Failed again";
    }
    "Retried"
}

fn time_key_of(status: CallStatus) -> &'static str {
    if status == CallStatus::Queued {
        return "queued";
    }
    if status == CallStatus::Waiting {
        return "waiting";
    }
    "timed"
}

struct CallTime {
    key: Key,
    call: ToolCall,
}

component!(CallTime);

impl CallTime {
    #[track_caller]
    pub fn new(call: ToolCall) -> Self {
        Self {
            key: Key::here(),
            call,
        }
    }
}

impl RenderOnce for CallTime {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { call, .. } = self;

        let is_running = call.status == CallStatus::Running;
        let has_started = call.started_at.is_some();
        if call.status == CallStatus::Queued {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("Queued")
                .into_any_element();
        }
        if call.status == CallStatus::Waiting {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().warning_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("Waiting")
                .into_any_element();
        }
        if !has_started {
            return Empty.into_any_element();
        }
        LiveDuration::new()
            .look(ticking_time_look())
            .item(call.timespan())
            .is_running(is_running)
            .into_any_element()
    }
}

struct SectionHeader {
    key: Key,
    title: &'static str,
    copy_text: String,
    copy_label: String,
}

component!(SectionHeader);

impl SectionHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            copy_text: String::new(),
            copy_label: String::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn copy_text(mut self, copy_text: impl Into<String>) -> Self {
        self.copy_text = copy_text.into();
        self
    }

    pub fn copy_label(mut self, copy_label: impl Into<String>) -> Self {
        self.copy_label = copy_label.into();
        self
    }
}

impl RenderOnce for SectionHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            copy_text,
            copy_label,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .h_6()
                    .items_center()
                    .justify_between()
                    .gap_2(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(CopyButton::new().text(copy_text).label(copy_label))
    }
}

fn input_of(call: &ToolCall) -> JsonValue {
    let members = call.input.clone();
    let members = members.unwrap_or_default();
    JsonValue::Object(members)
}

struct CallDetails {
    key: Key,
    call: ToolCall,
}

component!(CallDetails);

impl CallDetails {
    #[track_caller]
    pub fn new(call: ToolCall) -> Self {
        Self {
            key: Key::here(),
            call,
        }
    }
}

impl RenderOnce for CallDetails {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { call, .. } = self;

        let input = input_of(&call);
        let input_text = json_text_of(Some(&input));
        let output_text = json_text_of(call.output.as_ref());
        let error_text = call.error.clone().unwrap_or_default();
        let has_output = call.output.is_some();
        let is_failed = call.status == CallStatus::Failed;
        let is_pending = is_active_status(call.status);
        let tool = call.tool.clone();
        div()
            .look(Look::new().flex().flex_col().gap_2p5().pl_9().pr_2().pb_3())
            .child(
                div()
                    .child(
                        SectionHeader::new()
                            .title("Arguments")
                            .copy_text(input_text)
                            .copy_label(format!("Copy the arguments of {tool}")),
                    )
                    .child(JsonView::new().value(input)),
            )
            .when(has_output, |parent| {
                parent.child(
                    div()
                        .child(
                            SectionHeader::new()
                                .title("Result")
                                .copy_text(output_text)
                                .copy_label(format!("Copy the result of {tool}")),
                        )
                        .child(JsonView::new().value(call.output.clone())),
                )
            })
            .when(is_failed, |parent| {
                parent.child(
                    div()
                        .child(
                            SectionHeader::new()
                                .title("Error")
                                .copy_text(error_text.clone())
                                .copy_label(format!("Copy the error of {tool}")),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().destructive.opacity(0.1))
                                        .text_color(theme().destructive_ink)
                                        .rounded(theme().radius_lg)
                                        .p_2p5()
                                        .font_family(MONO)
                                        .text_xs()
                                        .line_height(relative(1.625)),
                                )
                                .child(error_text),
                        ),
                )
            })
            .when(is_pending, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("The result shows here once the call returns"),
                )
            })
    }
}

fn kept_error_of(call: &ToolCall, previous: &str) -> String {
    let error = call.error.clone();
    error.unwrap_or_else(|| previous.to_string())
}

struct ToolCallCard {
    key: Key,
    call: ToolCall,
    attempt: u32,
    on_retry: Option<EventHandler<String>>,
    result_line: Option<&'static str>,
    is_retry_pressed: bool,
}

component!(ToolCallCard);

impl ToolCallCard {
    #[track_caller]
    pub fn new(call: ToolCall) -> Self {
        Self {
            key: Key::here(),
            call,
            attempt: 0,
            on_retry: None,
            result_line: None,
            is_retry_pressed: false,
        }
    }

    pub fn attempt(mut self, attempt: u32) -> Self {
        self.attempt = attempt;
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(String) + 'static) -> Self {
        self.on_retry = Some(Callback::new(on_retry));
        self
    }

    pub fn result_line(mut self, result_line: &'static str) -> Self {
        self.result_line = Some(result_line);
        self
    }

    pub fn is_retry_pressed(mut self, is_retry_pressed: bool) -> Self {
        self.is_retry_pressed = is_retry_pressed;
        self
    }
}

impl RenderOnce for ToolCallCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            call,
            attempt,
            on_retry,
            result_line,
            is_retry_pressed,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let panel_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let is_failed = call.status == CallStatus::Failed;
        let is_done = call.status == CallStatus::Done;
        let has_result_line = result_line.is_some();
        let shows_result = is_done && has_result_line;
        let was_retried = attempt > 1;
        let retry_word = retry_word_of(call.status);
        let can_retry = on_retry.is_some();
        let error_presence = use_presence(window, cx, is_failed, row_motion);
        let result_presence = use_presence(window, cx, shows_result, row_motion);
        let kept_error = use_hook(window, cx, || CopyValue::new(String::new()));
        let previous_error = kept_error.peek().clone();
        let error = kept_error_of(&call, &previous_error);
        *kept_error.write() = error.clone();
        let open = is_open();
        let chevron_turn = chevron_turn_of(open);
        let own_chevron_look = cn([chevron_look(), chevron_turn]);
        let status = call.status;
        let tool = call.tool.clone();
        let label = call.label.clone();
        let retry_label = format!("Retry {tool}");
        let result_text = result_line.unwrap_or_default();
        let call_id = call.id.clone();
        let timed_call = call.clone();
        let retry = move |_: ClickEvent| {
            let Some(on_retry) = on_retry.clone() else {
                return;
            };
            on_retry.call(call_id.clone());
        };
        div()
            .look(Look::new().rounded(theme().radius_lg))
            .child(
                html::button()
                    .look(
                        Look::new()
                            .container()
                            .flex()
                            .min_h_10()
                            .w_full()
                            .cursor_pointer()
                            .items_center()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .px_2()
                            .py_2()
                            .text_left()
                            .hover(|look| look.bg(theme().foreground.opacity(0.03)))
                            .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .aria_expanded(open)
                    .on_click(move |_| is_open.toggle())
                    .child(CallStatusMark::new().status(status))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .gap_0p5()
                                    .at_container(px(448.0), |look| {
                                        look.flex_row().items_baseline().gap_2()
                                    }),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .order(1)
                                            .flex_shrink_0()
                                            .font_family(MONO)
                                            .text_size(px(11.0))
                                            .at_container(px(448.0), |look| {
                                                look.order(0).text_xs().line_height(rems(1.0))
                                            }),
                                    )
                                    .child(tool),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().truncate().text_size(px(13.0)))
                                    .child(label),
                            ),
                    )
                    .when(was_retried, |parent| {
                        parent.child(
                            Badge::new().variant(BadgeVariant::Secondary).child(
                                Swap::new().swap_key(retry_word).content(move || retry_word),
                            ),
                        )
                    })
                    .child(
                        Swap::new()
                            .look(Look::new().flex_shrink_0())
                            .swap_key(time_key_of(status))
                            .content(move || CallTime::new(timed_call.clone())),
                    )
                    .child(ChevronDownIcon::new().look(own_chevron_look)),
            )
            .when(error_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), error_presence.look()]))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .pl_9()
                                        .pr_2()
                                        .pb_2(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().destructive_ink)
                                                .min_w_0()
                                                .flex_1()
                                                .text_xs()
                                                .line_height(rems(1.25)),
                                        )
                                        .child(error),
                                )
                                .when(can_retry, |parent| {
                                    parent.child(
                                        Button::new()
                                            .look(pressed_quiet_of(is_retry_pressed))
                                            .r#type("button")
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .on_click(retry)
                                            .aria_label(retry_label)
                                            .child(RotateCcwIcon::new())
                                            .child("Retry"),
                                    )
                                }),
                        )
                        .carried(error_presence),
                )
            })
            .when(result_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .overflow_hidden()
                                .text_xs()
                                .line_height(rems(1.0)),
                            result_presence.look(),
                        ]))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .block()
                                        .truncate()
                                        .pl_9()
                                        .pr_2()
                                        .pb_2()
                                        .line_height(rems(1.25)),
                                )
                                .child(result_text),
                        )
                        .carried(result_presence),
                )
            })
            .child(
                Fold::new()
                    .open(open)
                    .id(panel_id)
                    .child(CallDetails::new(call)),
            )
    }
}

fn group_status_of(calls: &[ToolCall]) -> CallStatus {
    if calls.is_empty() {
        return CallStatus::Queued;
    }
    let has_active = calls.iter().any(|call| is_active_status(call.status));
    if has_active {
        return CallStatus::Running;
    }
    let has_failed = calls.iter().any(|call| call.status == CallStatus::Failed);
    if has_failed {
        return CallStatus::Failed;
    }
    CallStatus::Done
}

fn tool_word_of(count: usize) -> String {
    if count == 1 {
        return "1 tool".to_string();
    }
    format!("{count} tools")
}

fn verb_of(status: CallStatus) -> &'static str {
    if status == CallStatus::Running {
        return "Using";
    }
    "Used"
}

fn group_summary_of(calls: &[ToolCall]) -> String {
    let status = group_status_of(calls);
    if status == CallStatus::Queued {
        return "Waiting for the first tool".to_string();
    }
    let verb = verb_of(status);
    let tools = tool_word_of(calls.len());
    let failed_calls = calls
        .iter()
        .filter(|call| call.status == CallStatus::Failed);
    let failed_count = failed_calls.count();
    if failed_count == 0 {
        return format!("{verb} {tools}");
    }
    format!("{verb} {tools}, {failed_count} failed")
}

fn earlier_of(current: Option<f64>, candidate: f64) -> f64 {
    let Some(current) = current else {
        return candidate;
    };
    current.min(candidate)
}

fn later_of(current: Option<f64>, candidate: f64) -> f64 {
    let Some(current) = current else {
        return candidate;
    };
    current.max(candidate)
}

fn span_of(calls: &[ToolCall]) -> Timespan {
    let mut started_at = None;
    let mut ended_at = None;
    for call in calls {
        if let Some(start) = call.started_at {
            started_at = Some(earlier_of(started_at, start));
        }
        if let Some(end) = call.ended_at {
            ended_at = Some(later_of(ended_at, end));
        }
    }
    let has_active = calls.iter().any(|call| is_active_status(call.status));
    if has_active {
        return Timespan {
            started_at,
            ended_at: None,
        };
    }
    Timespan {
        started_at,
        ended_at,
    }
}

fn attempt_in(attempts: &BTreeMap<String, u32>, call_id: &str) -> u32 {
    let attempt = attempts.get(call_id);
    attempt.copied().unwrap_or(1)
}

fn result_line_of(call_id: &str) -> Option<&'static str> {
    match call_id {
        "search" => Some("5 results, the price list first"),
        "page" => Some("Wholesale pricing, 3 tables"),
        "sheet" => Some("117 rows, $48,210.50 in total"),
        _ => None,
    }
}

pub struct ToolCallGroup {
    key: Key,
    calls: Vec<ToolCall>,
    attempts: BTreeMap<String, u32>,
    on_retry: Option<EventHandler<String>>,
    pressed_retry_id: Option<&'static str>,
}

component!(ToolCallGroup);

#[allow(dead_code)]
impl ToolCallGroup {
    #[track_caller]
    pub fn new(calls: Vec<ToolCall>) -> Self {
        Self {
            key: Key::here(),
            calls,
            attempts: Default::default(),
            on_retry: None,
            pressed_retry_id: None,
        }
    }

    pub fn attempts(mut self, attempts: BTreeMap<String, u32>) -> Self {
        self.attempts = attempts;
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(String) + 'static) -> Self {
        self.on_retry = Some(Callback::new(on_retry));
        self
    }

    pub fn pressed_retry_id(mut self, pressed_retry_id: &'static str) -> Self {
        self.pressed_retry_id = Some(pressed_retry_id);
        self
    }
}

impl RenderOnce for ToolCallGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            calls,
            attempts,
            on_retry,
            pressed_retry_id,
            ..
        } = self;

        let is_open = use_signal(window, cx, || true);
        let list_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let status = group_status_of(&calls);
        let summary = group_summary_of(&calls);
        let span = span_of(&calls);
        let is_running = status == CallStatus::Running;
        let has_started = span.started_at.is_some();
        let open = is_open();
        let chevron_turn = chevron_turn_of(open);
        let own_chevron_look = cn([chevron_look(), chevron_turn]);
        let list = use_presence_list(
            window,
            cx,
            &calls,
            |call: &ToolCall| call.id.clone(),
            PresenceMode::Sync,
        );
        let items = list.rows().into_iter().map(|item| {
            let call_id = item.item.id.clone();
            let attempt = attempt_in(&attempts, &call_id);
            let result_line = result_line_of(&call_id);
            let is_retry_pressed = pressed_retry_id == Some(call_id.as_str());
            CallItem::new(item.item, item.presence, row_motion)
                .key(item.key.clone())
                .attempt(attempt)
                .when_some(on_retry.clone(), |parent, on_retry| {
                    parent.on_retry(move |event| on_retry.call(event))
                })
                .when_some(result_line, |parent, result_line| {
                    parent.result_line(result_line)
                })
                .is_retry_pressed(is_retry_pressed)
                .into_any_element()
        });
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .rounded(theme().radius_xl)
                    .p_1p5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label("Tool calls")
            .child(
                html::button()
                    .look(
                        Look::new()
                            .flex()
                            .h_9()
                            .w_full()
                            .cursor_pointer()
                            .items_center()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .px_2()
                            .text_left()
                            .hover(|look| look.bg(theme().foreground.opacity(0.03)))
                            .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .aria_expanded(open)
                    .on_click(move |_| is_open.toggle())
                    .child(CallStatusMark::new().status(status))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(WordRoll::new().text(summary)),
                    )
                    .when(has_started, |parent| {
                        parent.child(
                            LiveDuration::new()
                                .look(ticking_time_look())
                                .item(span)
                                .is_running(is_running),
                        )
                    })
                    .child(ChevronDownIcon::new().look(own_chevron_look)),
            )
            .child(
                Collapse::new().open(open).id(list_id).child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .role(Role::List)
                        .children(items),
                ),
            )
    }
}

struct CallItem {
    key: Key,
    call: ToolCall,
    presence: PresenceRow,
    motion: PresenceMotion,
    attempt: u32,
    on_retry: Option<EventHandler<String>>,
    result_line: Option<&'static str>,
    is_retry_pressed: bool,
}

component!(CallItem);

impl CallItem {
    #[track_caller]
    pub fn new(call: ToolCall, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            call,
            presence,
            motion,
            attempt: 0,
            on_retry: None,
            result_line: None,
            is_retry_pressed: false,
        }
    }

    pub fn attempt(mut self, attempt: u32) -> Self {
        self.attempt = attempt;
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(String) + 'static) -> Self {
        self.on_retry = Some(Callback::new(on_retry));
        self
    }

    pub fn result_line(mut self, result_line: &'static str) -> Self {
        self.result_line = Some(result_line);
        self
    }

    pub fn is_retry_pressed(mut self, is_retry_pressed: bool) -> Self {
        self.is_retry_pressed = is_retry_pressed;
        self
    }
}

impl RenderOnce for CallItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            call,
            presence,
            motion,
            attempt,
            on_retry,
            result_line,
            is_retry_pressed,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                ToolCallCard::new(call.clone())
                    .attempt(attempt)
                    .when_some(on_retry, |parent, on_retry| {
                        parent.on_retry(move |event| on_retry.call(event))
                    })
                    .when_some(result_line, |parent, result_line| {
                        parent.result_line(result_line)
                    })
                    .is_retry_pressed(is_retry_pressed),
            )
            .carried(presence)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct CallsState {
    run: RunSnapshot,
    attempts: BTreeMap<String, u32>,
}

#[derive(Clone, Debug, PartialEq)]
enum CallsAction {
    Events(RunBatch),
    Retry(String),
    Retried(String),
}

type CallsStep = SessionStep<CallsState, CallsAction>;

fn initial() -> CallsState {
    let run = RunSnapshot {
        id: "brightmoor-turn".to_string(),
        title: RUN_TITLE.to_string(),
        ..RunSnapshot::default()
    };
    CallsState {
        run,
        attempts: BTreeMap::new(),
    }
}

fn call_of<'a>(state: &'a CallsState, call_id: &str) -> Option<&'a ToolCall> {
    let calls = &state.run.calls;
    calls.iter().find(|call| call.id == call_id)
}

fn attempt_of(state: &CallsState, call_id: &str) -> u32 {
    attempt_in(&state.attempts, call_id)
}

fn retry_output_of(call_id: &str) -> Option<JsonValue> {
    if call_id == "page" {
        return Some(page_output());
    }
    None
}

fn without_first_try(run: RunSnapshot, call_id: &str) -> RunSnapshot {
    let mut next = run;
    for call in next.calls.iter_mut() {
        if call.id == call_id {
            call.error = None;
            call.started_at = None;
            call.ended_at = None;
        }
    }
    next
}

fn call_patch(call_id: &str, patch: ToolCallPatch) -> RunEvent {
    RunEvent::CallUpdated {
        id: call_id.to_string(),
        patch,
    }
}

fn status_patch(call_id: &str, status: CallStatus) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(status),
        ..ToolCallPatch::default()
    };
    call_patch(call_id, patch)
}

fn with_retry(state: &CallsState, call_id: &str, now: f64) -> CallsState {
    let call = call_of(state, call_id);
    let is_failed = call.is_some_and(|call| call.status == CallStatus::Failed);
    if !is_failed {
        return state.clone();
    }
    let previous = attempt_of(state, call_id);
    let mut attempts = state.attempts.clone();
    attempts.insert(call_id.to_string(), previous + 1);
    let cleared = without_first_try(state.run.clone(), call_id);
    let second_try = status_patch(call_id, CallStatus::Running);
    let run = reduce_run(cleared, second_try, now);
    CallsState { run, attempts }
}

fn with_retry_landed(state: &CallsState, call_id: &str, now: f64) -> CallsState {
    let call = call_of(state, call_id);
    let is_running = call.is_some_and(|call| call.status == CallStatus::Running);
    let attempt = attempt_of(state, call_id);
    let was_retried = attempt > 1;
    let is_retrying = is_running && was_retried;
    if !is_retrying {
        return state.clone();
    }
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        output: retry_output_of(call_id),
        ..ToolCallPatch::default()
    };
    let landed = call_patch(call_id, patch);
    let run = reduce_run(state.run.clone(), landed, now);
    CallsState {
        run,
        ..state.clone()
    }
}

fn apply_at(state: &CallsState, action: &CallsAction, now: f64) -> CallsState {
    match action {
        CallsAction::Retry(call_id) => with_retry(state, call_id, now),
        CallsAction::Retried(call_id) => with_retry_landed(state, call_id, now),
        CallsAction::Events(events) => {
            let run = apply_batch_at(&state.run, events, now);
            CallsState {
                run,
                ..state.clone()
            }
        }
    }
}

fn reducer(state: &CallsState, action: &CallsAction) -> CallsState {
    apply_at(state, action, now_ms())
}

fn landing(after: f64, events: Vec<RunEvent>) -> CallsStep {
    let action = CallsAction::Events(batch_of(events));
    SessionStep::new(after, action)
}

fn has_retried_page(state: &CallsState) -> bool {
    let attempt = attempt_of(state, "page");
    attempt > 1
}

fn call_started(call: ToolCall) -> RunEvent {
    RunEvent::CallStarted(call)
}

fn search_call() -> ToolCall {
    ToolCall {
        id: "search".to_string(),
        tool: "web_search".to_string(),
        label: "Searched the web for Brightmoor prices".to_string(),
        status: CallStatus::Running,
        input: Some(search_input()),
        ..ToolCall::default()
    }
}

fn page_call() -> ToolCall {
    ToolCall {
        id: "page".to_string(),
        tool: "fetch_page".to_string(),
        label: "Read the Brightmoor pricing page".to_string(),
        status: CallStatus::Queued,
        input: Some(page_input()),
        ..ToolCall::default()
    }
}

fn sheet_call() -> ToolCall {
    ToolCall {
        id: "sheet".to_string(),
        tool: "read_sheet".to_string(),
        label: "Read the Q3 invoices spreadsheet".to_string(),
        status: CallStatus::Queued,
        input: Some(sheet_input()),
        ..ToolCall::default()
    }
}

fn done_with(call_id: &str, output: JsonValue) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        output: Some(output),
        ..ToolCallPatch::default()
    };
    call_patch(call_id, patch)
}

fn page_failed() -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Failed),
        error: Some(PAGE_ERROR.to_string()),
        ..ToolCallPatch::default()
    };
    call_patch("page", patch)
}

fn script() -> Vec<CallsStep> {
    let retry = CallsAction::Retry("page".to_string());
    let retried = CallsAction::Retried("page".to_string());
    vec![
        landing(500.0, vec![RunEvent::RunStarted { title: None }]),
        landing(200.0, vec![call_started(search_call())]),
        landing(150.0, vec![call_started(page_call())]),
        landing(150.0, vec![call_started(sheet_call())]),
        landing(
            900.0,
            vec![
                done_with("search", search_output()),
                status_patch("page", CallStatus::Running),
            ],
        ),
        landing(
            1100.0,
            vec![page_failed(), status_patch("sheet", CallStatus::Running)],
        ),
        landing(
            800.0,
            vec![
                done_with("sheet", sheet_output()),
                RunEvent::RunFinished(RunOutcome::Done),
            ],
        ),
        SessionStep::new(RETRY_AFTER_MS, retry)
            .by(StepBy::Person)
            .press("page")
            .answered_when(has_retried_page),
        SessionStep::new(RETRY_MS as f64, retried),
    ]
}

fn session_config() -> SessionConfig<CallsState, CallsAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_at);
    SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS)
}

fn last_change_of(call: &ToolCall) -> f64 {
    if let Some(end) = call.ended_at {
        return end;
    }
    if let Some(start) = call.started_at {
        return start;
    }
    f64::NEG_INFINITY
}

fn latest_of(calls: &[ToolCall]) -> Option<&ToolCall> {
    let mut latest = None;
    let mut latest_time = f64::NEG_INFINITY;
    for call in calls {
        let time = last_change_of(call);
        if time >= latest_time {
            latest = Some(call);
            latest_time = time;
        }
    }
    latest
}

fn announcement_of(calls: &[ToolCall]) -> String {
    let Some(latest) = latest_of(calls) else {
        return String::new();
    };
    let word = call_status_word_of(latest.status);
    format!("{}: {word}", latest.label)
}

pub struct Run01 {
    key: Key,
}

component!(Run01);
ndekoui_gpui::default_new!(Run01);

#[allow(dead_code)]
impl Run01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timeouts = use_timeouts(window, cx);
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let calls = state.run.calls;
        let announcement = announcement_of(&calls);
        let can_replay = session.is_finished() && !is_autoplaying;
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let kept = use_kept_height(window, cx);
        let retry = EventHandler::new({
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |call_id: String| {
                let landed_id = call_id.clone();
                session.act(CallsAction::Retry(call_id));
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(CallsAction::Retried(landed_id))
                    },
                    RETRY_MS,
                );
            }
        });
        let replay = {
            let session = session.clone();
            move |()| {
                timeouts.clear_all();
                session.restart();
            }
        };
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(22.0))
                    .w_full()
                    .max_w(rems(34.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    ToolCallGroup::new(calls)
                        .attempts(state.attempts)
                        .on_retry(move |event| retry.call(event))
                        .when_some(session.pressed(), |parent, pressed_retry_id| {
                            parent.pressed_retry_id(pressed_retry_id)
                        }),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay(replay)),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

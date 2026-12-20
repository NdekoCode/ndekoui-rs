use std::collections::BTreeMap;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, RotateCcwIcon};
use ndekoui_leptos::json::JsonValue;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

const CHEVRON: &str = "text-muted-foreground size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

/// A duration that ticks keeps its width, so nothing beside it shifts ten
/// times a second.
const TICKING_TIME: &str = "text-muted-foreground inline-block min-w-8 text-end text-xs";

const RETRY_MS: u64 = 1300;

/// A call that waits on a person is retried by the demonstration after this
/// long.
const RETRY_AFTER_MS: f64 = 2500.0;

const LOOP_AFTER_MS: f64 = 3000.0;

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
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

/// A running call and a finished one share one key, so the clock keeps
/// counting instead of swapping.
fn time_key_of(status: CallStatus) -> &'static str {
    if status == CallStatus::Queued {
        return "queued";
    }
    if status == CallStatus::Waiting {
        return "waiting";
    }
    "timed"
}

/// What the time of a call shows.
#[derive(Clone, Copy, PartialEq)]
enum TimeLook {
    Queued,
    Waiting,
    Unstarted,
    Timed,
}

fn time_look_of(call: &ToolCall) -> TimeLook {
    if call.status == CallStatus::Queued {
        return TimeLook::Queued;
    }
    if call.status == CallStatus::Waiting {
        return TimeLook::Waiting;
    }
    let has_started = call.started_at.is_some();
    if !has_started {
        return TimeLook::Unstarted;
    }
    TimeLook::Timed
}

fn time_view_of(
    look: TimeLook,
    timespan: Signal<Timespan>,
    is_running: Signal<bool>,
) -> Option<AnyView> {
    match look {
        TimeLook::Queued => {
            let queued = view! { <span class="text-muted-foreground text-xs">"Queued"</span> };
            Some(queued.into_any())
        }
        TimeLook::Waiting => {
            let waiting = view! { <span class="text-warning-foreground text-xs">"Waiting"</span> };
            Some(waiting.into_any())
        }
        TimeLook::Unstarted => None,
        TimeLook::Timed => {
            let timed = view! {
                <LiveDuration item=timespan is_running=is_running class=TICKING_TIME />
            };
            Some(timed.into_any())
        }
    }
}

/// How long a call took, or the word for a call that has not started.
#[component]
fn CallTime(#[prop(into)] call: Signal<ToolCall>) -> impl IntoView {
    let look = Memo::new(move |_| call.with(time_look_of));
    let timespan = Signal::derive(move || call.with(ToolCall::timespan));
    let is_running =
        Signal::derive(move || call.with(|current| current.status == CallStatus::Running));
    move || time_view_of(look.get(), timespan, is_running)
}

/// The title of a section of a call, with a button that copies it.
#[component]
fn SectionHeader(
    title: &'static str,
    #[prop(into)] copy_text: Signal<String>,
    #[prop(into)] copy_label: Signal<String>,
) -> impl IntoView {
    view! {
        <div class="flex h-6 items-center justify-between gap-2">
            <span class="text-muted-foreground text-xs font-medium">{title}</span>
            <CopyButton text=copy_text label=copy_label />
        </div>
    }
}

/// What the call was given: an object, empty when nothing was given.
fn input_of(call: &ToolCall) -> JsonValue {
    let members = call.input.clone();
    let members = members.unwrap_or_default();
    JsonValue::Object(members)
}

fn input_text_of(call: &ToolCall) -> String {
    let input = input_of(call);
    json_text_of(Some(&input))
}

fn output_text_of(call: &ToolCall) -> String {
    json_text_of(call.output.as_ref())
}

fn error_text_of(call: &ToolCall) -> String {
    let error = call.error.clone();
    error.unwrap_or_default()
}

/// What a call was given and what it gave back, or the error it ended on.
#[component]
fn CallDetails(#[prop(into)] call: Signal<ToolCall>) -> impl IntoView {
    let tool = move || call.with(|current| current.tool.clone());
    let input = Signal::derive(move || call.with(input_of));
    let input_text = Signal::derive(move || call.with(input_text_of));
    let output = Signal::derive(move || call.with(|current| current.output.clone()));
    let output_text = Signal::derive(move || call.with(output_text_of));
    let error_text = Signal::derive(move || call.with(error_text_of));
    let has_output = move || call.with(|current| current.output.is_some());
    let is_failed = move || call.with(|current| current.status == CallStatus::Failed);
    let is_pending = move || call.with(|current| is_active_status(current.status));
    let input_label = Signal::derive(move || format!("Copy the arguments of {}", tool()));
    let output_label = Signal::derive(move || format!("Copy the result of {}", tool()));
    let error_label = Signal::derive(move || format!("Copy the error of {}", tool()));
    view! {
        <div class="flex flex-col gap-2.5 ps-9 pe-2 pb-3">
            <div>
                <SectionHeader title="Arguments" copy_text=input_text copy_label=input_label />
                <JsonView value=input />
            </div>
            <Show when=has_output>
                <div>
                    <SectionHeader title="Result" copy_text=output_text copy_label=output_label />
                    <JsonView value=output />
                </div>
            </Show>
            <Show when=is_failed>
                <div>
                    <SectionHeader title="Error" copy_text=error_text copy_label=error_label />
                    <p class="bg-destructive/10 text-destructive-ink rounded-lg p-2.5 font-mono text-xs leading-relaxed">
                        {move || error_text.get()}
                    </p>
                </div>
            </Show>
            <Show when=is_pending>
                <p class="text-muted-foreground text-xs">
                    "The result shows here once the call returns"
                </p>
            </Show>
        </div>
    }
}

/// The error a failed call shows keeps its last words while it leaves.
fn kept_error_of(call: &ToolCall, previous: Option<&String>) -> String {
    let error = call.error.clone();
    let kept = error.or_else(|| previous.cloned());
    kept.unwrap_or_default()
}

/// One tool call: a row that opens on its arguments and its result, says
/// when it failed and offers a retry.
#[component]
fn ToolCallCard(
    #[prop(into)] call: Signal<ToolCall>,
    /// How many times the call has run. From the second, the row says it
    /// was retried.
    #[prop(into)]
    attempt: Signal<u32>,
    on_retry: Option<Callback<String>>,
    /// One line on what came back. It slides in under the call when it is
    /// done.
    result_line: Option<&'static str>,
    /// Shows Retry held down, for a demonstration that presses it.
    #[prop(into)]
    is_retry_pressed: Signal<bool>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let panel_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let status = Signal::derive(move || call.with(|current| current.status));
    let is_failed = Signal::derive(move || status.get() == CallStatus::Failed);
    let shows_result = Signal::derive(move || {
        let is_done = status.get() == CallStatus::Done;
        let has_result_line = result_line.is_some();
        is_done && has_result_line
    });
    let was_retried = move || attempt.get() > 1;
    let retry_word = Signal::derive(move || retry_word_of(status.get()).to_string());
    let time_key = Signal::derive(move || time_key_of(status.get()).to_string());
    let error_presence = use_presence(is_failed, row_motion);
    let result_presence = use_presence(shows_result, row_motion);
    let error = Memo::new(move |previous: Option<&String>| {
        call.with(|current| kept_error_of(current, previous))
    });
    let tool = move || call.with(|current| current.tool.clone());
    let label = move || call.with(|current| current.label.clone());
    let retry_label = move || format!("Retry {}", tool());
    let retry_class = Signal::derive(move || pressed_quiet_of(is_retry_pressed.get()).to_string());
    let chevron_class = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[CHEVRON, turn])
    });
    let toggle = move |_| is_open.update(|open| *open = !*open);
    let retry = move |_: ev::MouseEvent| {
        let Some(on_retry) = on_retry else {
            return;
        };
        let call_id = call.with_untracked(|current| current.id.clone());
        on_retry.run(call_id);
    };
    let can_retry = on_retry.is_some();
    let panel = panel_id.clone();
    view! {
        <div data-status=move || status.get().name() class="rounded-lg">
            <button
                type="button"
                aria-expanded=move || is_open.get().to_string()
                aria-controls=panel_id
                on:click=toggle
                class="hover:bg-foreground/[0.03] focus-visible:ring-ring/25 @container flex min-h-10 w-full cursor-pointer items-center gap-3 rounded-lg px-2 py-2 text-start outline-none focus-visible:ring-[3px]"
            >
                <CallStatusMark status=status />
                <span class="flex min-w-0 flex-1 flex-col gap-0.5 @md:flex-row @md:items-baseline @md:gap-2">
                    <span class="text-muted-foreground order-1 shrink-0 font-mono text-[11px] @md:order-none @md:text-xs">
                        {tool}
                    </span>
                    <span class="min-w-0 truncate text-[13px]">{label}</span>
                </span>
                <Show when=was_retried>
                    <Badge variant=BadgeVariant::Secondary>
                        <Swap swap_key=retry_word>{move || retry_word.get()}</Swap>
                    </Badge>
                </Show>
                <Swap swap_key=time_key class="shrink-0">
                    <CallTime call=call />
                </Swap>
                <ChevronDownIcon class=chevron_class />
            </button>
            <Show when=move || error_presence.is_mounted()>
                <div
                    class="overflow-hidden"
                    style=move || error_presence.style()
                    node_ref=error_presence.node()
                >
                    <div class="flex items-center gap-3 ps-9 pe-2 pb-2">
                        <p class="text-destructive-ink min-w-0 flex-1 text-xs leading-5">
                            {move || error.get()}
                        </p>
                        <Show when=move || can_retry>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                on_click=retry
                                attr:aria-label=retry_label
                                class=retry_class
                            >
                                <RotateCcwIcon />
                                "Retry"
                            </Button>
                        </Show>
                    </div>
                </div>
            </Show>
            <Show when=move || result_presence.is_mounted()>
                <p
                    class="text-muted-foreground overflow-hidden text-xs"
                    style=move || result_presence.style()
                    node_ref=result_presence.node()
                >
                    <span class="block truncate ps-9 pe-2 pb-2 leading-5">{result_line}</span>
                </p>
            </Show>
            <Fold open=is_open id=panel>
                <CallDetails call=call />
            </Fold>
        </div>
    }
    .into_any()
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

/// `RESULT_LINES`: one line per call on what came back.
fn result_line_of(call_id: &str) -> Option<&'static str> {
    match call_id {
        "search" => Some("5 results, the price list first"),
        "page" => Some("Wholesale pricing, 3 tables"),
        "sheet" => Some("117 rows, $48,210.50 in total"),
        _ => None,
    }
}

/// The call as the run has it now, or its last look once it leaves.
fn current_call_of(calls: &[ToolCall], fallback: &ToolCall) -> ToolCall {
    let found = calls.iter().find(|call| call.id == fallback.id);
    let found = found.cloned();
    found.unwrap_or_else(|| fallback.clone())
}

/// A group of tool calls that folds under one line: how many ran, how many
/// failed and how long they took.
#[component]
pub fn ToolCallGroup(
    #[prop(into)] calls: Signal<Vec<ToolCall>>,
    #[prop(into)] attempts: Signal<BTreeMap<String, u32>>,
    on_retry: Option<Callback<String>>,
    /// The call whose Retry a demonstration holds down.
    #[prop(into)]
    pressed_retry_id: Signal<Option<&'static str>>,
) -> impl IntoView {
    let is_open = RwSignal::new(true);
    let list_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let status = Signal::derive(move || calls.with(|all| group_status_of(all)));
    let summary = Signal::derive(move || calls.with(|all| group_summary_of(all)));
    let span = Signal::derive(move || calls.with(|all| span_of(all)));
    let is_running = Signal::derive(move || status.get() == CallStatus::Running);
    let has_started = move || span.with(|current| current.started_at.is_some());
    let chevron_class = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[CHEVRON, turn])
    });
    let toggle = move |_| is_open.update(|open| *open = !*open);
    let list = use_presence_list(calls, |call: &ToolCall| call.id.clone(), PresenceMode::Sync);
    let panel = list_id.clone();
    view! {
        <section
            aria-label="Tool calls"
            class="bg-card hairline-ring ring-border rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <button
                type="button"
                aria-expanded=move || is_open.get().to_string()
                aria-controls=list_id
                on:click=toggle
                class="hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex h-9 w-full cursor-pointer items-center gap-3 rounded-lg px-2 text-start outline-none focus-visible:ring-[3px]"
            >
                <CallStatusMark status=status />
                <span class="min-w-0 flex-1 truncate text-[13px] font-medium">
                    <WordRoll text=summary />
                </span>
                <Show when=has_started>
                    <LiveDuration item=span is_running=is_running class=TICKING_TIME />
                </Show>
                <ChevronDownIcon class=chevron_class />
            </button>
            <Collapse open=is_open id=panel>
                <ul class="flex flex-col">
                    <For each=move || list.rows() key=|row| row.key.clone() let:row>
                        <CallItem
                            fallback=row.item
                            calls=calls
                            presence=row.presence
                            motion=row_motion
                            attempts=attempts
                            on_retry=on_retry
                            pressed_retry_id=pressed_retry_id
                        />
                    </For>
                </ul>
            </Collapse>
        </section>
    }
    .into_any()
}

/// One call of the group, entering, at rest or leaving.
#[component]
fn CallItem(
    fallback: ToolCall,
    calls: Signal<Vec<ToolCall>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    attempts: Signal<BTreeMap<String, u32>>,
    on_retry: Option<Callback<String>>,
    pressed_retry_id: Signal<Option<&'static str>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let attempt_id = fallback.id.clone();
    let pressed_id = fallback.id.clone();
    let result_line = result_line_of(&fallback.id);
    let call = Signal::derive(move || calls.with(|all| current_call_of(all, &fallback)));
    let attempt = Signal::derive(move || attempts.with(|all| attempt_in(all, &attempt_id)));
    let is_retry_pressed = Signal::derive(move || {
        let pressed = pressed_retry_id.get();
        pressed == Some(pressed_id.as_str())
    });
    view! {
        <li
            class="overflow-hidden"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <ToolCallCard
                call=call
                attempt=attempt
                on_retry=on_retry
                result_line=result_line
                is_retry_pressed=is_retry_pressed
            />
        </li>
    }
}

/// What the calls show, as the script and the person move them.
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

/// `RETRY_OUTPUTS`: what a second try gives back.
fn retry_output_of(call_id: &str) -> Option<JsonValue> {
    if call_id == "page" {
        return Some(page_output());
    }
    None
}

/// A second try starts its clock again: the error and the times of the
/// first try go.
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

/// The script and the hand of a person may both land the same retry: only
/// the first one counts.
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

/// Times are stamped when an action lands, as a backend would stream it.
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

/// A group of tool calls an agent made, each opening on its arguments and
/// its result; a call that failed offers a retry.
#[component]
pub fn Run01() -> impl IntoView {
    let timeouts = use_timeouts();
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let calls = Signal::derive(move || state.with(|current| current.run.calls.clone()));
    let attempts = Signal::derive(move || state.with(|current| current.attempts.clone()));
    let can_replay = Signal::derive(move || {
        let is_person_left = !is_autoplaying.get();
        is_finished.get() && is_person_left
    });
    let spoken = Signal::derive(move || {
        let announcement = calls.with(|all| announcement_of(all));
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let retry = Callback::new(move |call_id: String| {
        act.run(CallsAction::Retry(call_id.clone()));
        timeouts.schedule(move || act.run(CallsAction::Retried(call_id)), RETRY_MS);
    });
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[22rem] w-full max-w-[34rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <ToolCallGroup
                    calls=calls
                    attempts=attempts
                    on_retry=Some(retry)
                    pressed_retry_id=session.pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=replay />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}

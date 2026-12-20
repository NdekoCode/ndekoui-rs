use std::f64::consts::PI;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, RefreshCwIcon, StopIcon, XIcon};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::{cn, use_id};

use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::demonstration::{pressed_quiet_of, pressed_solid_of, spoken_unless};
use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::{Fold, Swap};
use crate::components::copy_button::CopyButton;
use crate::components::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;

use self::parts::use_open_state::use_open_state;
use self::parts::use_own_clock::{use_interval, use_is_own_clock_on, use_timeout};

/// Where a failed step stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RetryPhase {
    Waiting,
    Retrying,
    Recovered,
    Stopped,
}

impl RetryPhase {
    const fn key(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Retrying => "retrying",
            Self::Recovered => "recovered",
            Self::Stopped => "stopped",
        }
    }
}

const RING_SIZE: f64 = 36.0;

const RING_STROKE: f64 = 3.0;

const RING_RADIUS: f64 = (RING_SIZE - RING_STROKE) / 2.0;

const RING_CENTER: f64 = RING_SIZE / 2.0;

const CIRCUMFERENCE: f64 = 2.0 * PI * RING_RADIUS;

const SPINNING_SHARE: f64 = 0.28;

const WAITING_RING: &str = "stroke-warning duration-1000 ease-linear";

const RETRYING_RING: &str = "stroke-primary duration-500 ease-(--ease-out-strong)";

const QUIET_RING: &str = "stroke-transparent duration-300 ease-(--ease-out-strong)";

const RING_FILL: &str = "transition-[stroke-dashoffset,stroke] motion-reduce:transition-none";

const DETAILS_TOGGLE: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex h-6 w-fit cursor-pointer items-center gap-1 rounded-md text-xs transition-[color,scale] outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "size-3.5 transition-transform duration-200 ease-(--ease-out-strong)";

const MAX_ATTEMPTS: u32 = 4;

/// Each failed attempt lengthens the wait before the next one.
const WAITS_SECONDS: [u32; 3] = [4, 8, 16];

const RECOVERS_ON_ATTEMPT: u32 = 3;

const TICK_MS: u64 = 1000;

const RETRY_MS: f64 = 1300.0;

const LOOP_AFTER_MS: f64 = 3000.0;

const TITLE: &str = "Could not read the pricing page";

const RECOVERED_TITLE: &str = "Read the pricing page";

const CAUSE: &str = "The supplier site answered \"too many requests\". The agent waits a little longer after each failed try, then asks again on its own.";

const DETAILS: &str = "HTTP 429 Too Many Requests\nGET https://pricing.brightmoor.example/wholesale\nretry-after: 8\nx-request-id: 7f3c0d1a";

fn ring_fill_of(phase: RetryPhase) -> &'static str {
    if phase == RetryPhase::Waiting {
        return WAITING_RING;
    }
    if phase == RetryPhase::Retrying {
        return RETRYING_RING;
    }
    QUIET_RING
}

/// The ring runs one second ahead of the figure, so it is empty the moment
/// the next try starts.
fn ring_share_of(phase: RetryPhase, seconds_left: u32, wait_seconds: u32) -> f64 {
    if phase == RetryPhase::Retrying {
        return SPINNING_SHARE;
    }
    if phase != RetryPhase::Waiting {
        return 0.0;
    }
    let seconds_after_this_one = seconds_left.saturating_sub(1);
    f64::from(seconds_after_this_one) / f64::from(wait_seconds)
}

fn spin_of(phase: RetryPhase) -> &'static str {
    if phase == RetryPhase::Retrying {
        return "animate-spin";
    }
    ""
}

fn dash_offset_of(phase: RetryPhase, seconds_left: u32, wait_seconds: u32) -> String {
    let share = ring_share_of(phase, seconds_left, wait_seconds);
    let offset = CIRCUMFERENCE * (1.0 - share);
    number_text(offset)
}

fn headline_of(phase: RetryPhase) -> &'static str {
    match phase {
        RetryPhase::Waiting => TITLE,
        RetryPhase::Retrying => "Trying again",
        RetryPhase::Recovered => RECOVERED_TITLE,
        RetryPhase::Stopped => "Stopped retrying",
    }
}

fn attempt_badge_of(phase: RetryPhase) -> BadgeVariant {
    if phase == RetryPhase::Recovered {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn primary_label_of(phase: RetryPhase) -> &'static str {
    if phase == RetryPhase::Stopped {
        return "Try again";
    }
    "Retry now"
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn can_stop_in(phase: RetryPhase) -> bool {
    let is_stopped = phase == RetryPhase::Stopped;
    let is_recovered = phase == RetryPhase::Recovered;
    !is_stopped && !is_recovered
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct RetryState {
    phase: RetryPhase,
    attempt: u32,
    seconds_left: u32,
    wait_seconds: u32,
    is_details_open: bool,
    is_handled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum RetryAction {
    Tick,
    Settle,
    RetryNow,
    Stop,
    Details(bool),
    Hold,
}

type RetryStep = SessionStep<RetryState, RetryAction>;

const INITIAL: RetryState = RetryState {
    phase: RetryPhase::Waiting,
    attempt: 1,
    seconds_left: 4,
    wait_seconds: 4,
    is_details_open: false,
    is_handled: false,
};

const RESTING: RetryState = RetryState {
    phase: RetryPhase::Waiting,
    attempt: 2,
    seconds_left: 5,
    wait_seconds: 8,
    is_details_open: false,
    is_handled: false,
};

fn wait_seconds_of(failed_attempts: u32) -> u32 {
    let last_index = WAITS_SECONDS.len() - 1;
    let failed_index = failed_attempts.saturating_sub(1) as usize;
    let index = failed_index.min(last_index);
    WAITS_SECONDS[index]
}

fn tried(state: RetryState) -> RetryState {
    RetryState {
        phase: RetryPhase::Retrying,
        attempt: state.attempt + 1,
        ..state
    }
}

fn ticked(state: RetryState) -> RetryState {
    if state.phase != RetryPhase::Waiting {
        return state;
    }
    let seconds_left = state.seconds_left.saturating_sub(1);
    let is_over = seconds_left == 0;
    if is_over {
        return tried(state);
    }
    RetryState {
        seconds_left,
        ..state
    }
}

fn settled(state: RetryState) -> RetryState {
    if state.phase != RetryPhase::Retrying {
        return state;
    }
    let has_recovered = state.attempt >= RECOVERS_ON_ATTEMPT;
    if has_recovered {
        return RetryState {
            phase: RetryPhase::Recovered,
            ..state
        };
    }
    let wait_seconds = wait_seconds_of(state.attempt);
    RetryState {
        phase: RetryPhase::Waiting,
        seconds_left: wait_seconds,
        wait_seconds,
        ..state
    }
}

fn retried_now(state: RetryState) -> RetryState {
    let is_waiting = state.phase == RetryPhase::Waiting;
    let is_stopped = state.phase == RetryPhase::Stopped;
    let can_retry = is_waiting || is_stopped;
    if !can_retry {
        return state;
    }
    RetryState {
        is_handled: true,
        ..tried(state)
    }
}

fn stopped(state: RetryState) -> RetryState {
    let is_waiting = state.phase == RetryPhase::Waiting;
    let is_retrying = state.phase == RetryPhase::Retrying;
    let can_stop = is_waiting || is_retrying;
    if !can_stop {
        return state;
    }
    RetryState {
        phase: RetryPhase::Stopped,
        is_handled: true,
        ..state
    }
}

fn reducer(state: &RetryState, action: &RetryAction) -> RetryState {
    match action {
        RetryAction::Tick => ticked(*state),
        RetryAction::Settle => settled(*state),
        RetryAction::RetryNow => retried_now(*state),
        RetryAction::Stop => stopped(*state),
        RetryAction::Details(is_open) => RetryState {
            is_details_open: *is_open,
            ..*state
        },
        RetryAction::Hold => *state,
    }
}

fn tick_step(after: f64) -> RetryStep {
    let step = SessionStep::new(after, RetryAction::Tick);
    step.by(StepBy::Demo)
}

fn details_step(after: f64, is_open: bool) -> RetryStep {
    let step = SessionStep::new(after, RetryAction::Details(is_open));
    step.by(StepBy::Demo).press("details")
}

fn settle_step() -> RetryStep {
    let step = SessionStep::new(RETRY_MS, RetryAction::Settle);
    step.by(StepBy::Demo)
}

fn has_second_try_started(state: &RetryState) -> bool {
    let is_stopped = state.phase == RetryPhase::Stopped;
    let is_past_second_try = state.attempt >= RECOVERS_ON_ATTEMPT;
    is_stopped || is_past_second_try
}

fn script() -> Vec<RetryStep> {
    let retry_now = SessionStep::new(500.0, RetryAction::RetryNow)
        .by(StepBy::Person)
        .press("retry");
    vec![
        tick_step(1200.0),
        details_step(100.0, true),
        tick_step(900.0),
        tick_step(1000.0),
        details_step(100.0, false),
        tick_step(900.0),
        settle_step(),
        tick_step(1000.0),
        tick_step(1000.0),
        tick_step(1000.0),
        retry_now.answered_when(has_second_try_started),
        settle_step(),
        SessionStep::new(4200.0, RetryAction::Hold).by(StepBy::Demo),
    ]
}

fn session_config() -> SessionConfig<RetryState, RetryAction> {
    SessionConfig::new(reducer, INITIAL, RESTING, script(), LOOP_AFTER_MS)
}

fn announcement_of(state: &RetryState) -> String {
    match state.phase {
        RetryPhase::Waiting => {
            let failed = format!("Attempt {} failed", state.attempt);
            let wait = count_of(state.wait_seconds as usize, "second", None);
            format!("{failed}. The next try is in {wait}")
        }
        RetryPhase::Retrying => {
            format!("Trying again, attempt {} of {MAX_ATTEMPTS}", state.attempt)
        }
        RetryPhase::Recovered => format!("It worked on attempt {}", state.attempt),
        RetryPhase::Stopped => "Stopped retrying".to_string(),
    }
}

fn is_settled_phase(phase: RetryPhase) -> bool {
    let is_recovered = phase == RetryPhase::Recovered;
    let is_stopped = phase == RetryPhase::Stopped;
    is_recovered || is_stopped
}

/// A ring that empties toward the next try, spins while one runs and
/// rests once it is over.
#[component]
fn CountdownRing(phase: RetryPhase, seconds_left: u32, wait_seconds: u32) -> Element {
    let span_class = cn(&["inline-flex", spin_of(phase)]);
    let fill_class = cn(&[RING_FILL, ring_fill_of(phase)]);
    let dash_offset = dash_offset_of(phase, seconds_left, wait_seconds);
    let circumference = number_text(CIRCUMFERENCE);
    let radius = number_text(RING_RADIUS);
    rsx! {
        span { "aria-hidden": "true", class: span_class,
            svg {
                width: "{RING_SIZE}",
                height: "{RING_SIZE}",
                "viewBox": "0 0 {RING_SIZE} {RING_SIZE}",
                class: "-rotate-90",
                circle {
                    "cx": "{RING_CENTER}",
                    "cy": "{RING_CENTER}",
                    "r": "{radius}",
                    "fill": "none",
                    "stroke-width": "{RING_STROKE}",
                    class: "stroke-foreground/10",
                }
                circle {
                    "cx": "{RING_CENTER}",
                    "cy": "{RING_CENTER}",
                    "r": "{radius}",
                    "fill": "none",
                    "stroke-width": "{RING_STROKE}",
                    "stroke-linecap": "round",
                    "stroke-dasharray": circumference,
                    "stroke-dashoffset": dash_offset,
                    class: fill_class,
                }
            }
        }
    }
}

/// What sits in the ring: the seconds left, a spinning arrow, a check or a
/// stop sign.
#[component]
fn RingCenter(phase: RetryPhase, seconds_left: u32) -> Element {
    match phase {
        RetryPhase::Waiting => rsx! {
            span { class: "text-warning-foreground text-xs font-medium tabular-nums",
                "{seconds_left}"
            }
        },
        RetryPhase::Retrying => rsx! {
            RefreshCwIcon { class: "text-primary-ink size-3.5" }
        },
        RetryPhase::Recovered => rsx! {
            DrawnCheck {
                tone: DrawnCheckTone::Success,
                entrance: DrawnCheckEntrance::Draw,
                label: "Recovered",
            }
        },
        RetryPhase::Stopped => rsx! {
            StopIcon { class: "text-muted-foreground size-3.5" }
        },
    }
}

#[component]
fn PhaseWords(phase: RetryPhase, seconds_left: u32) -> Element {
    match phase {
        RetryPhase::Waiting => rsx! {
            span { class: "tabular-nums", "Next try in {seconds_left}s" }
        },
        RetryPhase::Retrying => rsx! {
            span { "Trying now" }
        },
        RetryPhase::Recovered => rsx! {
            span { "Back on track" }
        },
        RetryPhase::Stopped => rsx! {
            span { "No more automatic tries" }
        },
    }
}

/// A failed step that tries again on its own: a ring counts down to the
/// next try, Retry now skips the wait and Stop retrying gives up.
#[component]
fn RetryCard(
    state: RetryState,
    on_retry_now: EventHandler<()>,
    on_stop: EventHandler<()>,
    on_details_open_change: EventHandler<bool>,
    is_retry_pressed: bool,
    is_details_pressed: bool,
) -> Element {
    let details_id = use_id();
    let details_state = use_open_state(
        Some(state.is_details_open),
        false,
        Some(on_details_open_change),
    );
    let phase = state.phase;
    let is_open = details_state.is_open;
    let headline = headline_of(phase);
    let primary_label = primary_label_of(phase);
    let details_class = cn(&[DETAILS_TOGGLE, pressed_quiet_of(is_details_pressed)]);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_open)]);
    let controls = details_id.clone();
    rsx! {
        section {
            "aria-label": "Agent error",
            class: "bg-card hairline-ring ring-border rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex items-center gap-3",
                span { class: "relative inline-flex size-9 shrink-0 items-center justify-center",
                    span { class: "absolute inset-0",
                        CountdownRing {
                            phase,
                            seconds_left: state.seconds_left,
                            wait_seconds: state.wait_seconds,
                        }
                    }
                    Swap { swap_key: phase.key(), class: "relative",
                        RingCenter { phase, seconds_left: state.seconds_left }
                    }
                }
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    p { class: "min-w-0 truncate text-[13px] font-medium",
                        WordRoll { text: headline }
                    }
                    p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 text-xs",
                        Badge { variant: attempt_badge_of(phase),
                            "Attempt "
                            MotionNumber { value: f64::from(state.attempt) }
                            " of {MAX_ATTEMPTS}"
                        }
                        Swap { swap_key: phase.key(),
                            PhaseWords { phase, seconds_left: state.seconds_left }
                        }
                    }
                }
            }
            Fold { open: phase != RetryPhase::Recovered,
                div { class: "flex flex-col gap-3 pt-3",
                    p { class: "text-muted-foreground text-xs leading-5", "{CAUSE}" }
                    div { class: "flex flex-wrap items-center gap-2",
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            disabled: phase == RetryPhase::Retrying,
                            focusable_when_disabled: true,
                            onclick: move |_: MouseEvent| on_retry_now.call(()),
                            class: pressed_solid_of(is_retry_pressed),
                            RefreshCwIcon {}
                            Swap { swap_key: primary_label, "{primary_label}" }
                        }
                        if can_stop_in(phase) {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_: MouseEvent| on_stop.call(()),
                                XIcon {}
                                "Stop retrying"
                            }
                        }
                    }
                    div { class: "flex flex-col",
                        button {
                            r#type: "button",
                            "aria-expanded": "{is_open}",
                            "aria-controls": controls,
                            onclick: move |_| details_state.toggle(),
                            class: details_class,
                            "Details"
                            ChevronDownIcon { class: chevron_class }
                        }
                        Fold { open: is_open, id: details_id,
                            div { class: "bg-foreground/[0.04] dark:bg-foreground/[0.06] mt-1 flex items-start gap-2 rounded-lg p-2.5",
                                pre { class: "relative min-w-0 flex-1 overflow-x-auto font-mono text-xs leading-5",
                                    "{DETAILS}"
                                }
                                CopyButton {
                                    text: DETAILS,
                                    label: "Copy the error details",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A failed step retried with a growing wait: the ring counts down, Retry
/// now skips the wait and the third try gets through.
#[component]
pub fn Run11() -> Element {
    let session = use_session(session_config());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let is_clock_on = use_is_own_clock_on(session.is_in_view(), is_autoplaying, state.is_handled);
    let is_waiting = state.phase == RetryPhase::Waiting;
    let is_retrying = state.phase == RetryPhase::Retrying;
    let is_ticking = is_clock_on && is_waiting;
    let is_settling = is_clock_on && is_retrying;
    let can_replay = is_settled_phase(state.phase) && !is_autoplaying;
    let announcement = announcement_of(&state);
    let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
    let pressed = session.pressed();
    let tick = use_callback(move |()| session.act(RetryAction::Tick));
    let settle = use_callback(move |()| session.act(RetryAction::Settle));
    use_interval(tick, TICK_MS, is_ticking);
    use_timeout(settle, RETRY_MS as u64, is_settling);
    let kept = use_kept_height();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[21rem] w-full max-w-[28rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                RetryCard {
                    state,
                    on_retry_now: move |()| session.act(RetryAction::RetryNow),
                    on_stop: move |()| session.act(RetryAction::Stop),
                    on_details_open_change: move |is_open: bool| session.act(RetryAction::Details(is_open)),
                    is_retry_pressed: pressed == Some("retry"),
                    is_details_pressed: pressed == Some("details"),
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: move |()| session.restart(),
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

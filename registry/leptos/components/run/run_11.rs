use std::f64::consts::PI;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, RefreshCwIcon, StopIcon, XIcon};
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of, spoken_unless};
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::use_open_state::use_open_state;
use super::parts::use_own_clock::{use_interval, use_is_own_clock_on, use_timeout};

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
fn CountdownRing(state: Signal<RetryState>) -> impl IntoView {
    let view_box = format!("0 0 {RING_SIZE} {RING_SIZE}");
    let span_class = move || cn(&["inline-flex", spin_of(state.get().phase)]);
    let fill_class = move || cn(&[RING_FILL, ring_fill_of(state.get().phase)]);
    let dash_offset = move || {
        let state = state.get();
        dash_offset_of(state.phase, state.seconds_left, state.wait_seconds)
    };
    let circumference = number_text(CIRCUMFERENCE);
    let radius = number_text(RING_RADIUS);
    view! {
        <span aria-hidden="true" class=span_class>
            <svg width=RING_SIZE height=RING_SIZE viewBox=view_box class="-rotate-90">
                <circle
                    cx=RING_CENTER
                    cy=RING_CENTER
                    r=radius.clone()
                    fill="none"
                    stroke-width=RING_STROKE
                    class="stroke-foreground/10"
                ></circle>
                <circle
                    cx=RING_CENTER
                    cy=RING_CENTER
                    r=radius
                    fill="none"
                    stroke-width=RING_STROKE
                    stroke-linecap="round"
                    stroke-dasharray=circumference
                    stroke-dashoffset=dash_offset
                    class=fill_class
                ></circle>
            </svg>
        </span>
    }
}

/// What sits in the ring: the seconds left, a spinning arrow, a check or a
/// stop sign.
fn ring_center_of(state: RetryState) -> AnyView {
    match state.phase {
        RetryPhase::Waiting => view! {
            <span class="text-warning-foreground text-xs font-medium tabular-nums">
                {state.seconds_left}
            </span>
        }
        .into_any(),
        RetryPhase::Retrying => view! { <RefreshCwIcon class="text-primary-ink size-3.5" /> }.into_any(),
        RetryPhase::Recovered => view! {
            <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw label="Recovered" />
        }
        .into_any(),
        RetryPhase::Stopped => view! { <StopIcon class="text-muted-foreground size-3.5" /> }.into_any(),
    }
}

fn phase_words_of(state: RetryState) -> AnyView {
    match state.phase {
        RetryPhase::Waiting => view! {
            <span class="tabular-nums">"Next try in " {state.seconds_left} "s"</span>
        }
        .into_any(),
        RetryPhase::Retrying => view! { <span>"Trying now"</span> }.into_any(),
        RetryPhase::Recovered => view! { <span>"Back on track"</span> }.into_any(),
        RetryPhase::Stopped => view! { <span>"No more automatic tries"</span> }.into_any(),
    }
}

/// A failed step that tries again on its own: a ring counts down to the
/// next try, Retry now skips the wait and Stop retrying gives up.
#[component]
fn RetryCard(
    state: Signal<RetryState>,
    on_retry_now: Callback<()>,
    on_stop: Callback<()>,
    on_details_open_change: Callback<bool>,
    is_retry_pressed: Signal<bool>,
    is_details_pressed: Signal<bool>,
) -> impl IntoView {
    let details_id = use_id();
    let is_details_open = Signal::derive(move || state.get().is_details_open);
    let details_state = use_open_state(is_details_open.into(), false, Some(on_details_open_change));
    let is_open = details_state.is_open;
    let toggle = details_state.toggle;
    let phase = Signal::derive(move || state.get().phase);
    let phase_key = Signal::derive(move || phase.get().key().to_string());
    let attempt = Signal::derive(move || f64::from(state.get().attempt));
    let headline = Signal::derive(move || headline_of(phase.get()).to_string());
    let primary_label = Signal::derive(move || primary_label_of(phase.get()).to_string());
    let is_retrying = Signal::derive(move || phase.get() == RetryPhase::Retrying);
    let is_not_recovered = Signal::derive(move || phase.get() != RetryPhase::Recovered);
    let can_stop = move || can_stop_in(phase.get());
    let badge_variant = Signal::derive(move || attempt_badge_of(phase.get()));
    let retry_class = Signal::derive(move || pressed_solid_of(is_retry_pressed.get()).to_string());
    let details_class = move || cn(&[DETAILS_TOGGLE, pressed_quiet_of(is_details_pressed.get())]);
    let chevron_class = Signal::derive(move || cn(&[CHEVRON, chevron_turn_of(is_open.get())]));
    let expanded = move || is_open.get().to_string();
    let controls = details_id.clone();
    view! {
        <section
            aria-label="Agent error"
            class="bg-card hairline-ring ring-border rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class="flex items-center gap-3">
                <span class="relative inline-flex size-9 shrink-0 items-center justify-center">
                    <span class="absolute inset-0">
                        <CountdownRing state=state />
                    </span>
                    <Swap swap_key=phase_key class="relative">
                        {move || ring_center_of(state.get())}
                    </Swap>
                </span>
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <p class="min-w-0 truncate text-[13px] font-medium">
                        <WordRoll text=headline />
                    </p>
                    <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 text-xs">
                        <Badge variant=badge_variant>
                            "Attempt " <MotionNumber value=attempt /> " of " {MAX_ATTEMPTS}
                        </Badge>
                        <Swap swap_key=phase_key>{move || phase_words_of(state.get())}</Swap>
                    </p>
                </div>
            </div>
            <Fold open=is_not_recovered>
                <div class="flex flex-col gap-3 pt-3">
                    <p class="text-muted-foreground text-xs leading-5">{CAUSE}</p>
                    <div class="flex flex-wrap items-center gap-2">
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            disabled=is_retrying
                            focusable_when_disabled=true
                            on_click=move |_: ev::MouseEvent| on_retry_now.run(())
                            class=retry_class
                        >
                            <RefreshCwIcon />
                            <Swap swap_key=primary_label>{move || primary_label.get()}</Swap>
                        </Button>
                        <Show when=can_stop>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                on_click=move |_: ev::MouseEvent| on_stop.run(())
                            >
                                <XIcon />
                                "Stop retrying"
                            </Button>
                        </Show>
                    </div>
                    <div class="flex flex-col">
                        <button
                            type="button"
                            aria-expanded=expanded
                            aria-controls=controls
                            on:click=move |_| toggle.run(())
                            class=details_class
                        >
                            "Details"
                            <ChevronDownIcon class=chevron_class />
                        </button>
                        <Fold open=is_open id=details_id>
                            <div class="bg-foreground/[0.04] dark:bg-foreground/[0.06] mt-1 flex items-start gap-2 rounded-lg p-2.5">
                                <pre class="relative min-w-0 flex-1 overflow-x-auto font-mono text-xs leading-5">
                                    {DETAILS}
                                </pre>
                                <CopyButton text=DETAILS.to_string() label="Copy the error details".to_string() />
                            </div>
                        </Fold>
                    </div>
                </div>
            </Fold>
        </section>
    }
}

/// A failed step retried with a growing wait: the ring counts down, Retry
/// now skips the wait and the third try gets through.
#[component]
pub fn Run11() -> impl IntoView {
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_handled = Signal::derive(move || state.get().is_handled);
    let is_clock_on = use_is_own_clock_on(session.is_in_view, is_autoplaying, is_handled);
    let is_ticking = Signal::derive(move || {
        let is_waiting = state.get().phase == RetryPhase::Waiting;
        is_clock_on.get() && is_waiting
    });
    let is_settling = Signal::derive(move || {
        let is_retrying = state.get().phase == RetryPhase::Retrying;
        is_clock_on.get() && is_retrying
    });
    let can_replay = Signal::derive(move || {
        let is_settled = is_settled_phase(state.get().phase);
        is_settled && !is_autoplaying.get()
    });
    let spoken = Signal::derive(move || {
        let announcement = announcement_of(&state.get());
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let retry_now = Callback::new(move |()| act.run(RetryAction::RetryNow));
    let stop = Callback::new(move |()| act.run(RetryAction::Stop));
    let change_details = Callback::new(move |is_open: bool| act.run(RetryAction::Details(is_open)));
    let is_retry_pressed = Signal::derive(move || pressed.get() == Some("retry"));
    let is_details_pressed = Signal::derive(move || pressed.get() == Some("details"));
    use_interval(move || act.run(RetryAction::Tick), TICK_MS, is_ticking);
    use_timeout(
        move || act.run(RetryAction::Settle),
        RETRY_MS as u64,
        is_settling,
    );
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[21rem] w-full max-w-[28rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <RetryCard
                    state=state
                    on_retry_now=retry_now
                    on_stop=stop
                    on_details_open_change=change_details
                    is_retry_pressed=is_retry_pressed
                    is_details_pressed=is_details_pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=session.restart />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}

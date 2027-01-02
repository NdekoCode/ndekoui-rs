use std::f64::consts::PI;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{ChevronDownIcon, RefreshCwIcon, StopIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;
use ndekoui_gpui::{html, paint};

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

fn waiting_ring_look() -> Look {
    Look::new()
        .stroke(theme().warning)
        .transition_duration(1000)
        .transition_curve(Curve::Linear)
}

fn retrying_ring_look() -> Look {
    Look::new()
        .stroke(theme().primary)
        .transition_duration(500)
        .transition_curve(Curve::OutStrong)
}

fn quiet_ring_look() -> Look {
    Look::new()
        .stroke(transparent_black())
        .transition_duration(300)
        .transition_curve(Curve::OutStrong)
}

fn ring_fill_look() -> Look {
    Look::new()
        .transition(Moves::SIZE | Moves::COLORS, 150, Curve::Default)
        .motion_reduce(|look| look.no_transition())
}

fn details_toggle_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_6()
        .w_fit()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

const MAX_ATTEMPTS: u32 = 4;

const WAITS_SECONDS: [u32; 3] = [4, 8, 16];

const RECOVERS_ON_ATTEMPT: u32 = 3;

const TICK_MS: u64 = 1000;

const RETRY_MS: f64 = 1300.0;

const LOOP_AFTER_MS: f64 = 3000.0;

const TITLE: &str = "Could not read the pricing page";

const RECOVERED_TITLE: &str = "Read the pricing page";

const CAUSE: &str = "The supplier site answered \"too many requests\". The agent waits a little longer after each failed try, then asks again on its own.";

const DETAILS: &str = "HTTP 429 Too Many Requests\nGET https://pricing.brightmoor.example/wholesale\nretry-after: 8\nx-request-id: 7f3c0d1a";

fn ring_fill_of(phase: RetryPhase) -> Look {
    if phase == RetryPhase::Waiting {
        return waiting_ring_look();
    }
    if phase == RetryPhase::Retrying {
        return retrying_ring_look();
    }
    quiet_ring_look()
}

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

fn spin_of(phase: RetryPhase) -> Look {
    if phase == RetryPhase::Retrying {
        return Look::new().animate(Animation::Spin);
    }
    Look::new()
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

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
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

struct CountdownRing {
    key: Key,
    phase: RetryPhase,
    seconds_left: u32,
    wait_seconds: u32,
}

component!(CountdownRing);

impl CountdownRing {
    #[track_caller]
    pub fn new(phase: RetryPhase) -> Self {
        Self {
            key: Key::here(),
            phase,
            seconds_left: 0,
            wait_seconds: 0,
        }
    }

    pub fn seconds_left(mut self, seconds_left: u32) -> Self {
        self.seconds_left = seconds_left;
        self
    }

    pub fn wait_seconds(mut self, wait_seconds: u32) -> Self {
        self.wait_seconds = wait_seconds;
        self
    }
}

impl RenderOnce for CountdownRing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            phase,
            seconds_left,
            wait_seconds,
            ..
        } = self;

        let span_look = cn([Look::new().flex(), spin_of(phase)]);
        let fill_look = cn([ring_fill_look(), ring_fill_of(phase)]);
        let dash_offset = dash_offset_of(phase, seconds_left, wait_seconds);
        let circumference = number_text(CIRCUMFERENCE);
        let radius = number_text(RING_RADIUS);
        div().look(span_look).data("aria-hidden", true).child(
            paint::vector(RING_SIZE as f32, RING_SIZE as f32)
                .look(cn([
                    Look::new().h(px(RING_SIZE as f32)),
                    Look::new().w(px(RING_SIZE as f32)),
                    Look::new().rotate(-90.0),
                ]))
                .shape(
                    paint::circle(
                        RING_CENTER as f32,
                        RING_CENTER as f32,
                        paint::number(&radius),
                    )
                    .look(Look::new().stroke(theme().foreground.opacity(0.1)))
                    .attribute("fill", "none")
                    .attribute("stroke-width", RING_STROKE),
                )
                .shape(
                    paint::circle(
                        RING_CENTER as f32,
                        RING_CENTER as f32,
                        paint::number(&radius),
                    )
                    .look(fill_look)
                    .attribute("fill", "none")
                    .attribute("stroke-width", RING_STROKE)
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-dasharray", circumference)
                    .attribute("stroke-dashoffset", dash_offset),
                ),
        )
    }
}

struct RingCenter {
    key: Key,
    phase: RetryPhase,
    seconds_left: u32,
}

component!(RingCenter);

impl RingCenter {
    #[track_caller]
    pub fn new(phase: RetryPhase) -> Self {
        Self {
            key: Key::here(),
            phase,
            seconds_left: 0,
        }
    }

    pub fn seconds_left(mut self, seconds_left: u32) -> Self {
        self.seconds_left = seconds_left;
        self
    }
}

impl RenderOnce for RingCenter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            phase,
            seconds_left,
            ..
        } = self;

        match phase {
            RetryPhase::Waiting => div()
                .look(
                    Look::new()
                        .text_color(theme().warning_foreground)
                        .text_xs()
                        .line_height(rems(1.0))
                        .font_weight(FontWeight::MEDIUM)
                        .tabular(),
                )
                .child(seconds_left.to_string())
                .into_any_element(),
            RetryPhase::Retrying => RefreshCwIcon::new()
                .look(Look::new().text_color(theme().primary_ink).size_3p5())
                .into_any_element(),
            RetryPhase::Recovered => DrawnCheck::new()
                .tone(DrawnCheckTone::Success)
                .entrance(DrawnCheckEntrance::Draw)
                .label("Recovered")
                .into_any_element(),
            RetryPhase::Stopped => StopIcon::new()
                .look(Look::new().text_color(theme().muted_foreground).size_3p5())
                .into_any_element(),
        }
    }
}

struct PhaseWords {
    key: Key,
    phase: RetryPhase,
    seconds_left: u32,
}

component!(PhaseWords);

impl PhaseWords {
    #[track_caller]
    pub fn new(phase: RetryPhase) -> Self {
        Self {
            key: Key::here(),
            phase,
            seconds_left: 0,
        }
    }

    pub fn seconds_left(mut self, seconds_left: u32) -> Self {
        self.seconds_left = seconds_left;
        self
    }
}

impl RenderOnce for PhaseWords {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            phase,
            seconds_left,
            ..
        } = self;

        match phase {
            RetryPhase::Waiting => div()
                .look(Look::new().tabular())
                .child(format!("Next try in {seconds_left}s"))
                .into_any_element(),
            RetryPhase::Retrying => div().child("Trying now").into_any_element(),
            RetryPhase::Recovered => div().child("Back on track").into_any_element(),
            RetryPhase::Stopped => div().child("No more automatic tries").into_any_element(),
        }
    }
}

struct RetryCard {
    key: Key,
    state: RetryState,
    on_retry_now: EventHandler<()>,
    on_stop: EventHandler<()>,
    on_details_open_change: EventHandler<bool>,
    is_retry_pressed: bool,
    is_details_pressed: bool,
}

component!(RetryCard);

impl RetryCard {
    #[track_caller]
    pub fn new(state: RetryState) -> Self {
        Self {
            key: Key::here(),
            state,
            on_retry_now: Callback::new(|_| {}),
            on_stop: Callback::new(|_| {}),
            on_details_open_change: Callback::new(|_| {}),
            is_retry_pressed: false,
            is_details_pressed: false,
        }
    }

    pub fn on_retry_now(mut self, on_retry_now: impl Fn(()) + 'static) -> Self {
        self.on_retry_now = Callback::new(on_retry_now);
        self
    }

    pub fn on_stop(mut self, on_stop: impl Fn(()) + 'static) -> Self {
        self.on_stop = Callback::new(on_stop);
        self
    }

    pub fn on_details_open_change(
        mut self,
        on_details_open_change: impl Fn(bool) + 'static,
    ) -> Self {
        self.on_details_open_change = Callback::new(on_details_open_change);
        self
    }

    pub fn is_retry_pressed(mut self, is_retry_pressed: bool) -> Self {
        self.is_retry_pressed = is_retry_pressed;
        self
    }

    pub fn is_details_pressed(mut self, is_details_pressed: bool) -> Self {
        self.is_details_pressed = is_details_pressed;
        self
    }
}

impl RenderOnce for RetryCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            on_retry_now,
            on_stop,
            on_details_open_change,
            is_retry_pressed,
            is_details_pressed,
            ..
        } = self;

        let details_id = use_id(window, cx);
        let details_state = use_open_state(
            window,
            cx,
            Some(state.is_details_open),
            false,
            Some(on_details_open_change),
        );
        let phase = state.phase;
        let is_open = details_state.is_open;
        let headline = headline_of(phase);
        let primary_label = primary_label_of(phase);
        let own_details_look = cn([details_toggle_look(), pressed_quiet_of(is_details_pressed)]);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_open)]);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label("Agent error")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .flex()
                                    .size_9()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center(),
                            )
                            .child(
                                div().look(Look::new().absolute().inset_0()).child(
                                    CountdownRing::new(phase)
                                        .seconds_left(state.seconds_left)
                                        .wait_seconds(state.wait_seconds),
                                ),
                            )
                            .child(
                                Swap::new()
                                    .look(Look::new().relative())
                                    .swap_key(phase.key())
                                    .content({
                                        let phase = phase.clone();
                                        let state = state.clone();
                                        move || {
                                            RingCenter::new(phase).seconds_left(state.seconds_left)
                                        }
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(WordRoll::new().text(headline)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(attempt_badge_of(phase))
                                            .child("Attempt ")
                                            .child(
                                                MotionNumber::new().value(f64::from(state.attempt)),
                                            )
                                            .child(format!(" of {MAX_ATTEMPTS}")),
                                    )
                                    .child(Swap::new().swap_key(phase.key()).content({
                                        let phase = phase.clone();
                                        move || {
                                            PhaseWords::new(phase).seconds_left(state.seconds_left)
                                        }
                                    })),
                            ),
                    ),
            )
            .child(
                Fold::new().open(phase != RetryPhase::Recovered).child(
                    div()
                        .look(Look::new().flex().flex_col().gap_3().pt_3())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                )
                                .child(CAUSE),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                .child(
                                    Button::new()
                                        .look(pressed_solid_of(is_retry_pressed))
                                        .r#type("button")
                                        .size(ButtonSize::Sm)
                                        .disabled(phase == RetryPhase::Retrying)
                                        .focusable_when_disabled(true)
                                        .on_click(move |_: ClickEvent| on_retry_now.call(()))
                                        .child(RefreshCwIcon::new())
                                        .child(
                                            Swap::new()
                                                .swap_key(primary_label)
                                                .content(move || primary_label),
                                        ),
                                )
                                .when(can_stop_in(phase), |parent| {
                                    parent.child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_: ClickEvent| on_stop.call(()))
                                            .child(XIcon::new())
                                            .child("Stop retrying"),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col())
                                .child(
                                    html::button()
                                        .look(own_details_look)
                                        .aria_expanded(is_open)
                                        .on_click(move |_| details_state.toggle())
                                        .child("Details")
                                        .child(ChevronDownIcon::new().look(own_chevron_look)),
                                )
                                .child(
                                    Fold::new().open(is_open).id(details_id).child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.04))
                                                    .mt_1()
                                                    .flex()
                                                    .items_start()
                                                    .gap_2()
                                                    .rounded(theme().radius_lg)
                                                    .p_2p5()
                                                    .dark(|look| {
                                                        look.bg(theme().foreground.opacity(0.06))
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .look(cn([
                                                        Look::new().font_family(MONO),
                                                        Look::new()
                                                            .relative()
                                                            .min_w_0()
                                                            .flex_1()
                                                            .overflow_x_scroll()
                                                            .font_family(MONO)
                                                            .text_xs()
                                                            .line_height(rems(1.25)),
                                                    ]))
                                                    .child(DETAILS),
                                            )
                                            .child(
                                                CopyButton::new()
                                                    .text(DETAILS)
                                                    .label("Copy the error details"),
                                            ),
                                    ),
                                ),
                        ),
                ),
            )
    }
}

pub struct Run11 {
    key: Key,
}

component!(Run11);
ndekoui_gpui::default_new!(Run11);

#[allow(dead_code)]
impl Run11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_clock_on = use_is_own_clock_on(
            window,
            cx,
            session.is_in_view(),
            is_autoplaying,
            state.is_handled,
        );
        let is_waiting = state.phase == RetryPhase::Waiting;
        let is_retrying = state.phase == RetryPhase::Retrying;
        let is_ticking = is_clock_on && is_waiting;
        let is_settling = is_clock_on && is_retrying;
        let can_replay = is_settled_phase(state.phase) && !is_autoplaying;
        let announcement = announcement_of(&state);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let pressed = session.pressed();
        let tick = use_callback(window, cx, {
            let session = session.clone();
            move |()| session.act(RetryAction::Tick)
        });
        let settle = use_callback(window, cx, {
            let session = session.clone();
            move |()| session.act(RetryAction::Settle)
        });
        use_interval(window, cx, tick, TICK_MS, is_ticking);
        use_timeout(window, cx, settle, RETRY_MS as u64, is_settling);
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(21.0))
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    RetryCard::new(state)
                        .on_retry_now({
                            let session = session.clone();
                            move |()| session.act(RetryAction::RetryNow)
                        })
                        .on_stop({
                            let session = session.clone();
                            move |()| session.act(RetryAction::Stop)
                        })
                        .on_details_open_change({
                            let session = session.clone();
                            move |is_open: bool| session.act(RetryAction::Details(is_open))
                        })
                        .is_retry_pressed(pressed == Some("retry"))
                        .is_details_pressed(pressed == Some("details")),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay({
                        let session = session.clone();
                        move |()| session.restart()
                    })),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

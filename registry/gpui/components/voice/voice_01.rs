use std::f64::consts::{FRAC_PI_2, TAU};

use gpui::{Bounds, Pixels, canvas, fill, point, size};
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::icons::{CircleAlertIcon, LoaderIcon, MicIcon, MicOffIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::speech_envelope::speech_level_at;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::canvas::{Spoke, paint_spokes, place_around, round_stroke};
use super::parts::use_play_while_seen::use_play_while_seen;
use super::parts::voice_state::{
    StateWeights, VOICE_STATES, VoiceState, voice_state_labels, voice_state_word_of,
};

const ORB_SIDE: f32 = 176.0;

const BAR_COUNT: usize = 72;

const TICK_COUNT: usize = 120;

const LONG_TICK_EVERY: usize = 10;

const BAR_WIDTH: f64 = 1.6;

const TICK_WIDTH: f64 = 1.0;

const ARC_WIDTH: f64 = 2.5;

const BASE_BAR_ALPHA: f64 = 0.24;

const TICK_ALPHA: f32 = 0.16;

const SPOKEN_ALPHA: f64 = 0.85;

const SPOKEN_REACH: f64 = 0.7;

const SWEEP_LIFT: f64 = 0.45;

const BREATH_HERTZ: f64 = 0.22;

const BREATH_DEPTH: f64 = 0.02;

const LEVEL_DEPTH: f64 = 0.03;

const BAR_DRIFT: f64 = 0.05;

const TICK_DRIFT: f64 = -0.1;

const SWEEP_SPEED: f64 = 1.6;

const SWEEP_WIDTH: f64 = 0.62;

const ARC_SPAN: f64 = 0.7;

const FAINTEST: f64 = 0.01;

const STILL_INPUT: f64 = 0.55;

const STILL_OUTPUT: f64 = 0.5;

const STILL_SECONDS: f64 = 0.4;

const MS_PER_SECOND: f64 = 1000.0;

const MAX_STEP_S: f64 = 0.05;

const STATE_EASE_S: f64 = 0.22;

const ATTACK: f64 = 0.45;

const RELEASE: f64 = 0.12;

const INPUT_SEED: f64 = 0.4;

const MICROPHONE_SEED: f64 = 1.1;

const OUTPUT_SEED: f64 = 2.2;

const STATE_HOLD_MS: f64 = 2400.0;

const START_STATE: VoiceState = VoiceState::Listening;

const MIC_OPENING_MS: u64 = 700;

#[allow(
    dead_code,
    reason = "an app that opens a real microphone sets the four problems"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicStatus {
    Off,
    Starting,
    On,
    Refused,
    Missing,
    Failed,
    Unsupported,
}

fn value_of(state: VoiceState) -> &'static str {
    match state {
        VoiceState::Idle => "idle",
        VoiceState::Listening => "listening",
        VoiceState::Thinking => "thinking",
        VoiceState::Speaking => "speaking",
    }
}

fn state_of(value: &str) -> VoiceState {
    let found = VOICE_STATES
        .into_iter()
        .find(|state| value_of(*state) == value);
    found.unwrap_or(START_STATE)
}

fn segments() -> Vec<Segment> {
    VOICE_STATES
        .map(|state| Segment {
            value: value_of(state).to_string(),
            label: voice_state_word_of(state).to_string(),
            is_disabled: false,
        })
        .to_vec()
}

fn status_word_of(status: MicStatus) -> &'static str {
    match status {
        MicStatus::Off => "off",
        MicStatus::Starting => "starting",
        MicStatus::On => "on",
        MicStatus::Refused => "refused",
        MicStatus::Missing => "missing",
        MicStatus::Failed => "failed",
        MicStatus::Unsupported => "unsupported",
    }
}

fn problem_of(status: MicStatus) -> Option<&'static str> {
    match status {
        MicStatus::Refused => Some(
            "Microphone access was refused. Allow it for this app in the system settings, then try again.",
        ),
        MicStatus::Missing => Some("No microphone was found. Connect one and try again."),
        MicStatus::Failed => Some("The microphone could not start. Try again."),
        MicStatus::Unsupported => Some("This computer cannot open a microphone for this app."),
        _ => None,
    }
}

fn mic_announcement_of(status: MicStatus) -> &'static str {
    match status {
        MicStatus::Starting => "Asking for the microphone",
        MicStatus::On => "Microphone on, the orb follows a simulated voice",
        MicStatus::Off => "",
        _ => problem_of(status).unwrap_or_default(),
    }
}

fn mic_key_of(status: MicStatus) -> &'static str {
    match status {
        MicStatus::On => "stop",
        MicStatus::Starting => "starting",
        _ => "use",
    }
}

fn mic_label_of(status: MicStatus) -> &'static str {
    match status {
        MicStatus::On => "Stop microphone",
        MicStatus::Starting => "Asking for access",
        _ => "Use microphone",
    }
}

fn mic_icon_of(status: MicStatus) -> AnyElement {
    match status {
        MicStatus::On => MicOffIcon::new().into_any_element(),
        MicStatus::Starting => LoaderIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        _ => MicIcon::new().into_any_element(),
    }
}

fn source_word_of(status: MicStatus) -> &'static str {
    if status == MicStatus::On {
        return "Simulated microphone";
    }
    "Simulated voice"
}

/// What the dial shows at one moment: the level heard, the level said, and the time.
#[derive(Clone, Copy, Debug, PartialEq)]
struct DialFrame {
    weights: StateWeights,
    input: f64,
    output: f64,
    seconds: f64,
}

impl DialFrame {
    fn still_of(state: VoiceState) -> Self {
        Self {
            weights: StateWeights::only(state),
            input: STILL_INPUT,
            output: STILL_OUTPUT,
            seconds: STILL_SECONDS,
        }
    }

    fn disc_scale(&self) -> f64 {
        let breath_angle = self.seconds * TAU * BREATH_HERTZ;
        let breath = breath_angle.sin() * BREATH_DEPTH;
        let calm = self.weights.idle + self.weights.thinking;
        let heard = self.weights.listening * self.input;
        let spoken = self.weights.speaking * self.output;
        let level = heard + spoken;
        1.0 + calm * breath + level * LEVEL_DEPTH
    }
}

struct Geometry {
    disc: f64,
    ring_start: f64,
    rest_length: f64,
    max_length: f64,
    tick_ring: f64,
    tick_length: f64,
    long_tick_length: f64,
}

fn geometry_of(side: f64) -> Geometry {
    let disc = side * 0.235;
    Geometry {
        disc,
        ring_start: disc + side * 0.055,
        rest_length: side * 0.022,
        max_length: side * 0.125,
        tick_ring: side * 0.455,
        tick_length: side * 0.012,
        long_tick_length: side * 0.028,
    }
}

fn turned_angle_of(index: usize, count: usize, turned: f64) -> f64 {
    let share = index as f64 / count as f64;
    share * TAU + turned - FRAC_PI_2
}

fn sweep_angle_of(seconds: f64) -> f64 {
    seconds * SWEEP_SPEED - FRAC_PI_2
}

fn shape_of(index: usize, seconds: f64) -> f64 {
    let place = index as f64;
    let wobble = (place * 0.55 + seconds * 2.1).sin();
    let ripple = (place * 1.7 - seconds * 3.3).sin();
    let mixed = wobble * 0.6 + ripple * 0.4;
    let lifted = (mixed + 1.0) / 2.0;
    0.35 + lifted * 0.65
}

fn angular_distance(first: f64, second: f64) -> f64 {
    let wrapped = (first - second).abs() % TAU;
    let other_way = TAU - wrapped;
    wrapped.min(other_way)
}

fn sweep_of(bar_angle: f64, seconds: f64) -> f64 {
    let distance = angular_distance(bar_angle, sweep_angle_of(seconds));
    let closeness = 1.0 - distance / SWEEP_WIDTH;
    let bounded = closeness.max(0.0);
    bounded * bounded
}

fn tick_of(index: usize, seconds: f64, geometry: &Geometry) -> Spoke {
    let is_long = index.is_multiple_of(LONG_TICK_EVERY);
    let mut length = geometry.tick_length;
    if is_long {
        length = geometry.long_tick_length;
    }
    Spoke {
        angle: turned_angle_of(index, TICK_COUNT, seconds * TICK_DRIFT),
        from: geometry.tick_ring,
        to: geometry.tick_ring + length,
    }
}

/// A bar of the ring, and how much the sweep of the thinking state lights it.
struct Bar {
    spoke: Spoke,
    lit: f64,
}

fn bar_of(index: usize, frame: &DialFrame, geometry: &Geometry) -> Bar {
    let weights = &frame.weights;
    let angle = turned_angle_of(index, BAR_COUNT, frame.seconds * BAR_DRIFT);
    let shape = shape_of(index, frame.seconds);
    let lit = sweep_of(angle, frame.seconds) * weights.thinking;
    let heard = weights.listening * frame.input * shape;
    let spoken = weights.speaking * frame.output * SPOKEN_REACH * shape;
    let reach = heard + spoken + lit * SWEEP_LIFT;
    let rest = geometry.ring_start + geometry.rest_length;
    let spoke = Spoke {
        angle,
        from: geometry.ring_start,
        to: rest + reach * geometry.max_length,
    };
    Bar { spoke, lit }
}

fn paint_bars(window: &mut Window, bounds: Bounds<Pixels>, frame: &DialFrame, geometry: &Geometry) {
    let centre = bounds.center();
    let bars: Vec<Bar> = (0..BAR_COUNT)
        .map(|index| bar_of(index, frame, geometry))
        .collect();
    let spokes: Vec<Spoke> = bars.iter().map(|bar| bar.spoke).collect();
    let quiet = theme().foreground.opacity(BASE_BAR_ALPHA as f32);
    paint_spokes(window, centre, &spokes, BAR_WIDTH, quiet);
    let spoken = frame.weights.speaking * SPOKEN_ALPHA;
    if spoken >= FAINTEST {
        let color = theme().primary.opacity(spoken as f32);
        paint_spokes(window, centre, &spokes, BAR_WIDTH, color);
    }
    let lit_bars = bars.iter().filter(|bar| bar.lit >= FAINTEST);
    for bar in lit_bars {
        let color = theme().primary.opacity(bar.lit as f32);
        paint_spokes(window, centre, &[bar.spoke], BAR_WIDTH, color);
    }
}

fn paint_thinking_arc(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    frame: &DialFrame,
    geometry: &Geometry,
) {
    let strength = frame.weights.thinking;
    if strength < FAINTEST {
        return;
    }
    let centre = bounds.center();
    let head = sweep_angle_of(frame.seconds);
    let radius = geometry.tick_ring + geometry.long_tick_length / 2.0;
    let reach = px(radius as f32);
    let start = place_around(centre, head - ARC_SPAN, radius);
    let end = place_around(centre, head, radius);
    let mut path = round_stroke(ARC_WIDTH);
    path.move_to(start);
    path.arc_to(point(reach, reach), px(0.0), false, true, end);
    if let Ok(path) = path.build() {
        window.paint_path(path, theme().primary.opacity(strength as f32));
    }
}

fn paint_disc(window: &mut Window, bounds: Bounds<Pixels>, frame: &DialFrame, geometry: &Geometry) {
    let radius = px((geometry.disc * frame.disc_scale()) as f32);
    let centre = bounds.center();
    let corner = point(centre.x - radius, centre.y - radius);
    let disc = Bounds::new(corner, size(radius * 2.0, radius * 2.0));
    window.paint_quad(fill(disc, theme().primary).corner_radii(radius));
}

fn paint_dial(window: &mut Window, bounds: Bounds<Pixels>, frame: &DialFrame) {
    let side = f64::from(f32::from(bounds.size.width));
    let geometry = geometry_of(side);
    let ticks: Vec<Spoke> = (0..TICK_COUNT)
        .map(|index| tick_of(index, frame.seconds, &geometry))
        .collect();
    let quiet = theme().foreground.opacity(TICK_ALPHA);
    paint_spokes(window, bounds.center(), &ticks, TICK_WIDTH, quiet);
    paint_bars(window, bounds, frame, &geometry);
    paint_thinking_arc(window, bounds, frame, &geometry);
    paint_disc(window, bounds, frame, &geometry);
}

/// The levels as they follow the sound, from one frame to the next.
#[derive(Clone, Copy)]
struct Hearing {
    weights: StateWeights,
    input: f64,
    output: f64,
    last_time: f64,
}

impl Hearing {
    fn start(state: VoiceState) -> Self {
        Self {
            weights: StateWeights::only(state),
            input: 0.0,
            output: 0.0,
            last_time: 0.0,
        }
    }

    fn advance(&mut self, state: VoiceState, time: f64, input_seed: f64) {
        let since_last = time - self.last_time;
        let step = (since_last / MS_PER_SECOND).min(MAX_STEP_S);
        self.last_time = time;
        let ease = 1.0 - (-step / STATE_EASE_S).exp();
        self.weights.ease_to(state, ease);
        self.input = followed(self.input, speech_level_at(time, input_seed));
        self.output = followed(self.output, speech_level_at(time, OUTPUT_SEED));
    }

    fn frame(&self, time: f64) -> DialFrame {
        DialFrame {
            weights: self.weights,
            input: self.input,
            output: self.output,
            seconds: time / MS_PER_SECOND,
        }
    }
}

fn followed(current: f64, target: f64) -> f64 {
    let gap = target - current;
    let is_rising = gap > 0.0;
    if is_rising {
        return current + gap * ATTACK;
    }
    current + gap * RELEASE
}

fn input_seed_of(hears_microphone: bool) -> f64 {
    if hears_microphone {
        return MICROPHONE_SEED;
    }
    INPUT_SEED
}

struct VoiceOrb {
    key: Key,
    state: VoiceState,
    hears_microphone: bool,
}

component!(VoiceOrb);

impl VoiceOrb {
    #[track_caller]
    fn new(state: VoiceState) -> Self {
        Self {
            key: Key::here(),
            state,
            hears_microphone: false,
        }
    }

    fn hears_microphone(mut self, hears_microphone: bool) -> Self {
        self.hears_microphone = hears_microphone;
        self
    }
}

impl RenderOnce for VoiceOrb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state;
        let seen = use_play_while_seen(window, cx);
        let time = use_running_time(window, cx, seen.is_playing);
        let kept = use_hook(window, cx, || CopyValue::new(Hearing::start(state)));
        let mut frame = DialFrame::still_of(state);
        if seen.is_playing {
            let mut hearing = kept.get();
            hearing.advance(state, time, input_seed_of(self.hears_microphone));
            kept.set(hearing);
            frame = hearing.frame(time);
        }
        let dial = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| paint_dial(window, bounds, &frame),
        );
        div()
            .look(Look::new().relative().size(px(ORB_SIDE)))
            .child(dial.size_full())
            .child(seen.probe())
    }
}

pub struct Voice01 {
    key: Key,
}

component!(Voice01);
ndekoui_gpui::default_new!(Voice01);

#[allow(dead_code)]
impl Voice01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Voice01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_signal(window, cx, || START_STATE);
        let status = use_signal(window, cx, || MicStatus::Off);
        let timeouts = use_timeouts(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(STATE_HOLD_MS, move || state.set(VoiceState::Thinking)),
                AutoplayStep::new(STATE_HOLD_MS, move || state.set(VoiceState::Speaking)),
                AutoplayStep::new(STATE_HOLD_MS, move || state.set(VoiceState::Idle)),
            ],
            AutoplayOptions::new()
                .loop_after(STATE_HOLD_MS)
                .on_reset(move || state.set(START_STATE)),
        );
        let kept = use_kept_height(window, cx);
        let toggle_microphone = move |_| {
            let is_on = *status.peek() == MicStatus::On;
            if is_on {
                status.set(MicStatus::Off);
                return;
            }
            state.set(VoiceState::Listening);
            status.set(MicStatus::Starting);
            timeouts.schedule(move || status.set(MicStatus::On), MIC_OPENING_MS);
        };
        let choose = move |value: String| state.set(state_of(&value));
        let current_state = state();
        let current_status = status();
        let is_starting = current_status == MicStatus::Starting;
        let state_word = voice_state_word_of(current_state);
        let mic_announcement = mic_announcement_of(current_status);
        let announcement = format!("{state_word}. {mic_announcement}");
        let is_autoplaying = autoplay.is_autoplaying();
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        let source_word = source_word_of(current_status);
        let mic_label = mic_label_of(current_status);
        let problem = problem_of(current_status);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(22.0))
                    .flex_col()
                    .items_center()
                    .gap_4(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .w_full()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .rounded(theme().radius_xl)
                            .px_4()
                            .pt_6()
                            .pb_4()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .child(
                        VoiceOrb::new(current_state)
                            .hears_microphone(current_status == MicStatus::On),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_center().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(
                                        WordRoll::new()
                                            .text(state_word)
                                            .labels(voice_state_labels()),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        Swap::new()
                                            .swap_key(status_word_of(current_status))
                                            .content(move || source_word),
                                    ),
                            ),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().w_full().max_w(rems(19.0)))
                            .value(value_of(current_state))
                            .segments(segments())
                            .on_value_change(choose)
                            .label("Voice state"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .w_full()
                            .flex_col()
                            .items_center()
                            .gap_2(),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(is_starting)
                            .focusable_when_disabled(true)
                            .on_click(toggle_microphone)
                            .child(
                                AnimatedSize::new()
                                    .r#as(AnimatedSizeAs::Span)
                                    .axis(SizeAxis::Width)
                                    .content_look(Look::new().flex().items_center())
                                    .child(
                                        Swap::new().swap_key(mic_key_of(current_status)).content(
                                            move || {
                                                div()
                                                    .look(
                                                        Look::new().flex().items_center().gap_1p5(),
                                                    )
                                                    .child(mic_icon_of(current_status))
                                                    .child(mic_label)
                                            },
                                        ),
                                    ),
                            ),
                    )
                    .child(AnimatedSize::new().look(Look::new().w_full()).when_some(
                        problem,
                        |parent, problem| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_start()
                                            .justify_center()
                                            .gap_2()
                                            .px_2()
                                            .text_center()
                                            .text_xs()
                                            .line_height(rems(1.25))
                                            .balance(),
                                    )
                                    .child(
                                        CircleAlertIcon::new().look(
                                            Look::new()
                                                .text_color(theme().warning_foreground)
                                                .mt_0p5()
                                                .size_3p5()
                                                .flex_shrink_0(),
                                        ),
                                    )
                                    .child(problem),
                            )
                        },
                    )),
            )
            .child(LiveRegion::new().message(message))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

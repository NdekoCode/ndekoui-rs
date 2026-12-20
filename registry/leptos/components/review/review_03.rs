use leptos::ev::{KeyboardEvent, MouseEvent, PointerEvent};
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusOptions};
use ndekoui_leptos::icons::CircleAlertIcon;
use ndekoui_leptos::motion::{Spring, SpringOptions};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::RiskLevel;
use crate::components::lib::demonstration::{hold, spoken_unless};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::risk_badge::RiskBadge;

/// How much the agent may do without asking first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AutonomyLevel {
    Ask,
    Risky,
    Auto,
}

impl AutonomyLevel {
    fn name(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Risky => "risky",
            Self::Auto => "auto",
        }
    }
}

/// How much one tool may do on its own: the default's level, or its own.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ToolRule {
    id: &'static str,
    label: &'static str,
    /// A risky tool never acts on its own without a confirmation, and caps
    /// at Ask when risky by default.
    risk: Option<RiskLevel>,
    follows_default: bool,
    level: AutonomyLevel,
}

const LEVELS: [AutonomyLevel; 3] = [
    AutonomyLevel::Ask,
    AutonomyLevel::Risky,
    AutonomyLevel::Auto,
];

const LAST_INDEX: usize = LEVELS.len() - 1;

/// A spring just short of settling in one go: the knob runs a hair past
/// its stop and comes back to it.
const CATCH: SpringOptions = SpringOptions::physical(420.0, 34.0, 1.0);

/// How far a flick carries, in seconds of its release velocity.
const PROJECTION_S: f64 = 0.16;

/// Past either end the knob follows the finger at this fraction of the
/// distance.
const EDGE_RESISTANCE: f64 = 0.18;

/// How long the knob looks held when it is moved from outside: the time of
/// its glide.
const HELD_MS: u64 = 420;

/// How much a held knob grows.
const HELD_SCALE: f64 = 1.15;

/// The knob grows and shrinks over 0.12 s on motion's default ease-out.
const LIFT_TRANSITION: &str = "scale 120ms cubic-bezier(0, 0, 0.58, 1)";

/// How recent the share's last change must be, in milliseconds, to give it
/// a speed, as motion's motion value counts it.
const VELOCITY_WINDOW_MS: f64 = 30.0;

const START_LEVEL: AutonomyLevel = AutonomyLevel::Risky;

fn stop_label_of(level: AutonomyLevel) -> &'static str {
    match level {
        AutonomyLevel::Ask => "Ask every time",
        AutonomyLevel::Risky => "Ask when risky",
        AutonomyLevel::Auto => "Act on its own",
    }
}

/// Short enough to stay on one line at phone width: the sentence rolls word
/// by word.
fn level_sentence_of(level: AutonomyLevel) -> &'static str {
    match level {
        AutonomyLevel::Ask => "It asks you before every action.",
        AutonomyLevel::Risky => "It acts alone, asks before risky steps.",
        AutonomyLevel::Auto => "It acts alone and tells you after.",
    }
}

fn level_phrase_of(level: AutonomyLevel) -> &'static str {
    match level {
        AutonomyLevel::Ask => "Asks every time",
        AutonomyLevel::Risky => "Asks when risky",
        AutonomyLevel::Auto => "Acts on its own",
    }
}

fn level_named(name: &str) -> AutonomyLevel {
    match name {
        "ask" => AutonomyLevel::Ask,
        "auto" => AutonomyLevel::Auto,
        _ => AutonomyLevel::Risky,
    }
}

fn segments_of() -> Vec<Segment> {
    vec![
        Segment::new(AutonomyLevel::Ask.name(), "Ask"),
        Segment::new(AutonomyLevel::Risky.name(), "If risky"),
        Segment::new(AutonomyLevel::Auto.name(), "On its own"),
    ]
}

fn index_of_level(level: AutonomyLevel) -> usize {
    match level {
        AutonomyLevel::Ask => 0,
        AutonomyLevel::Risky => 1,
        AutonomyLevel::Auto => 2,
    }
}

fn level_at(index: i64) -> AutonomyLevel {
    let last = LAST_INDEX as i64;
    let bounded = index.clamp(0, last);
    LEVELS[bounded as usize]
}

fn share_of_index(index: usize) -> f64 {
    let last = LAST_INDEX as f64;
    index as f64 / last
}

fn percent_of_index(index: usize) -> f64 {
    let share = share_of_index(index);
    share * 100.0
}

fn nearest_index_of(share: f64) -> i64 {
    let position = share * LAST_INDEX as f64;
    position.round() as i64
}

/// The knob travels by transform: its share of the width of the track,
/// which is a size container.
fn knob_offset_of(share: f64) -> String {
    format!("calc({share} * 100cqw)")
}

fn clamped_share(share: f64) -> f64 {
    share.clamp(0.0, 1.0)
}

fn rubber_band(share: f64) -> f64 {
    if share < 0.0 {
        return share * EDGE_RESISTANCE;
    }
    if share > 1.0 {
        let overshoot = share - 1.0;
        return 1.0 + overshoot * EDGE_RESISTANCE;
    }
    share
}

fn held_scale_of(is_held: bool, should_reduce_motion: bool) -> f64 {
    let can_scale = is_held && !should_reduce_motion;
    if can_scale {
        return HELD_SCALE;
    }
    1.0
}

/// The knob's scale once it has been held at least once, and none before.
fn lift_of(has_lifted: bool, scale: f64) -> Option<f64> {
    if !has_lifted {
        return None;
    }
    Some(scale)
}

/// Until the knob is first held it is drawn as motion draws it at rest.
/// From then on it moves by `translate` and grows by `scale`, so the growth
/// takes a transition that never slows the drag, and stays centred on the
/// knob as motion's `translateX(...) scale(...)` does.
fn knob_style_of(share: f64, lift: Option<f64>) -> String {
    let offset = knob_offset_of(share);
    let Some(scale) = lift else {
        return format!("transform:translateX({offset})");
    };
    format!("translate:{offset};scale:{scale};transition:{LIFT_TRANSITION}")
}

fn fill_style_of(share: f64) -> String {
    let filled = clamped_share(share);
    format!("transform:scaleX({filled})")
}

fn dot_style_of(index: usize) -> String {
    let percent = percent_of_index(index);
    format!("left:{percent}%")
}

fn cursor_of(is_grabbing: bool) -> &'static str {
    if is_grabbing {
        return "cursor-grabbing";
    }
    "cursor-grab"
}

fn dial_class_of(is_grabbing: bool) -> String {
    let cursor = cursor_of(is_grabbing);
    format!("relative h-8 touch-none px-2.5 select-none {cursor}")
}

fn is_risky(rule: &ToolRule) -> bool {
    let is_medium = rule.risk == Some(RiskLevel::Medium);
    let is_high = rule.risk == Some(RiskLevel::High);
    is_medium || is_high
}

/// Following the default, a risky tool stays at Ask when risky even when
/// the default lets the agent act alone.
fn effective_level_of(rule: &ToolRule, default_level: AutonomyLevel) -> AutonomyLevel {
    if !rule.follows_default {
        return rule.level;
    }
    let is_auto_default = default_level == AutonomyLevel::Auto;
    let is_capped = is_risky(rule) && is_auto_default;
    if is_capped {
        return AutonomyLevel::Risky;
    }
    default_level
}

fn rule_line_of(rule: &ToolRule, default_level: AutonomyLevel) -> String {
    let effective = effective_level_of(rule, default_level);
    let phrase = level_phrase_of(effective);
    if !rule.follows_default {
        return format!("{phrase}, set for this tool");
    }
    let is_capped = effective != default_level;
    if is_capped {
        return format!("{phrase}, capped for a risky tool");
    }
    format!("{phrase}, like the default")
}

fn stop_align_of(index: usize) -> &'static str {
    if index == 0 {
        return "start-0 text-start";
    }
    if index == LAST_INDEX {
        return "end-0 text-end";
    }
    "start-1/2 -translate-x-1/2 text-center"
}

fn stop_tone_of(is_current: bool) -> &'static str {
    if is_current {
        return "text-foreground";
    }
    "text-muted-foreground hover:text-foreground"
}

fn stop_class_of(index: usize, level: AutonomyLevel, value: AutonomyLevel) -> String {
    let align = stop_align_of(index);
    let is_current = level == value;
    let tone = stop_tone_of(is_current);
    format!(
        "absolute top-0 cursor-pointer whitespace-nowrap transition-[color,scale] duration-150 active:scale-[0.97] {align} {tone}"
    )
}

/// The badge of a risky tool: none for a tool without risk or a low one.
fn risk_badge_of(rule: &ToolRule) -> Option<RiskLevel> {
    let risk = rule.risk?;
    if risk == RiskLevel::Low {
        return None;
    }
    Some(risk)
}

fn key_target_of(key: &str, index: i64) -> Option<i64> {
    match key {
        "ArrowLeft" | "ArrowDown" => Some(index - 1),
        "ArrowRight" | "ArrowUp" => Some(index + 1),
        "Home" => Some(0),
        "End" => Some(LAST_INDEX as i64),
        _ => None,
    }
}

/// The knob's share of the track and how fast it moves, as motion's motion
/// value measures it: from its last change and the last change of an
/// earlier moment, while the last is under 30 ms old.
#[derive(Clone, Copy)]
struct ShareTrace {
    current: f64,
    updated_at: f64,
    previous: Option<f64>,
    previous_at: f64,
}

impl ShareTrace {
    fn new(value: f64, time: f64) -> Self {
        Self {
            current: value,
            updated_at: time,
            previous: None,
            previous_at: time,
        }
    }

    /// The changes of one moment share its time, and the speed reads the
    /// last of them.
    fn record(&mut self, value: f64, time: f64) {
        let is_new_moment = self.updated_at != time;
        if is_new_moment {
            self.previous = Some(self.current);
            self.previous_at = self.updated_at;
        }
        self.current = value;
        self.updated_at = time;
    }

    /// In shares per second.
    fn velocity(&self, time: f64) -> f64 {
        let Some(previous) = self.previous else {
            return 0.0;
        };
        let age = time - self.updated_at;
        let is_stale = age > VELOCITY_WINDOW_MS;
        if is_stale {
            return 0.0;
        }
        let gap = self.updated_at - self.previous_at;
        let span = gap.min(VELOCITY_WINDOW_MS);
        if span == 0.0 {
            return 0.0;
        }
        let change = self.current - previous;
        let per_second = 1000.0 / span;
        change * per_second
    }
}

/// The knob's share of the track, as a motion value: set by the hand, or
/// moved frame by frame by the catch until a newer glide or a grab stops it.
#[derive(Clone, Copy)]
struct KnobShare {
    value: RwSignal<f64>,
    trace: StoredValue<ShareTrace>,
    run: StoredValue<u64>,
}

impl KnobShare {
    fn new(value: f64) -> Self {
        let trace = ShareTrace::new(value, now_ms());
        Self {
            value: RwSignal::new(value),
            trace: StoredValue::new(trace),
            run: StoredValue::new(0),
        }
    }

    fn get_untracked(&self) -> f64 {
        self.value.get_untracked()
    }

    fn set(&self, next: f64) {
        let now = now_ms();
        self.trace.update_value(|trace| trace.record(next, now));
        self.value.set(next);
    }

    fn velocity(&self) -> f64 {
        let now = now_ms();
        self.trace.with_value(|trace| trace.velocity(now))
    }

    fn stop(&self) {
        self.run.update_value(|run| *run += 1);
    }

    /// Sends the knob to `target` with the catch, starting at `velocity`,
    /// or puts it there at once when motion is reduced.
    fn glide_to(&self, target: f64, velocity: f64, should_reduce_motion: bool) {
        self.stop();
        if should_reduce_motion {
            self.set(target);
            return;
        }
        let from = self.get_untracked();
        let spring = Spring::new(&CATCH, from, target, velocity);
        let run = self.run.get_value();
        let started_at = now_ms();
        play_frame(*self, spring, run, started_at);
    }
}

/// Moves the share along the spring on the next frame, and asks for the
/// one after until the spring is done or another run has begun.
fn play_frame(share: KnobShare, spring: Spring, run: u64, started_at: f64) {
    request_animation_frame(move || {
        let is_current = share.run.get_value() == run;
        if !is_current {
            return;
        }
        let elapsed = now_ms() - started_at;
        let sample = spring.sample(elapsed);
        share.set(sample.value);
        if sample.is_done {
            return;
        }
        play_frame(share, spring, run, started_at);
    });
}

/// Where the pointer sits on the track, as a share of its width, past the
/// ends only by the rubber band.
fn share_at(track: NodeRef<Div>, client_x: f64, fallback: f64) -> f64 {
    let Some(track) = track.get_untracked() else {
        return fallback;
    };
    let rect = track.get_bounding_client_rect();
    let offset = client_x - rect.left();
    let raw = offset / rect.width();
    rubber_band(raw)
}

/// Keeps the pointer on the dial while it drags, as `setPointerCapture`
/// does in React.
fn capture_pointer(event: &PointerEvent) {
    let Some(target) = event.current_target() else {
        return;
    };
    let Ok(element) = target.dyn_into::<Element>() else {
        return;
    };
    let _ = element.set_pointer_capture(event.pointer_id());
}

fn focus_knob(knob: NodeRef<Span>) {
    let Some(knob) = knob.get_untracked() else {
        return;
    };
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = knob.focus_with_options(&options);
}

/// Moves the dial from outside, for a demonstration: the knob glides to a
/// stop, held the way a finger holds it, and catches there.
#[derive(Clone, Copy)]
struct DialHandle {
    lift: StoredValue<Option<Callback<AutonomyLevel>>>,
}

impl DialHandle {
    fn new() -> Self {
        Self {
            lift: StoredValue::new(None),
        }
    }

    fn move_to(&self, level: AutonomyLevel) {
        let Some(lift) = self.lift.get_value() else {
            return;
        };
        lift.run(level);
    }
}

/// The default level as a knob on a track with three stops: dragged, with
/// the catch carrying a flick on, past the ends on a rubber band, moved by
/// the arrow keys, or picked by the name of a stop.
#[component]
fn AutonomyDial(
    #[prop(into)] value: Signal<AutonomyLevel>,
    on_value_change: Callback<AutonomyLevel>,
    label: String,
    handle: DialHandle,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let index = Memo::new(move |_| index_of_level(value.get()));
    let start = index.get_untracked();
    let share = KnobShare::new(share_of_index(start));
    let is_grabbing = RwSignal::new(false);
    let is_lifted = RwSignal::new(false);
    let has_lifted = RwSignal::new(false);
    let timeouts = use_timeouts();
    let track_ref = NodeRef::<Div>::new();
    let knob_ref = NodeRef::<Span>::new();
    let is_dragging = StoredValue::new(false);
    let released_at = StoredValue::new(None::<usize>);
    let value_text = move || {
        let level = value.get();
        let stop = stop_label_of(level);
        let sentence = level_sentence_of(level);
        format!("{stop}. {sentence}")
    };

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let current = index.get();
        let reduces_motion = should_reduce_motion.get();
        let is_dragged = is_dragging.get_value();
        if is_dragged {
            return;
        }
        let was_released_here = released_at.get_value() == Some(current);
        released_at.set_value(None);
        // A release already sent the knob to this stop with the speed of
        // the hand: it is left to land.
        if was_released_here {
            return;
        }
        let target = share_of_index(current);
        share.glide_to(target, 0.0, reduces_motion);
    });

    let start_drag = move |event: PointerEvent| {
        if event.button() != 0 {
            return;
        }
        capture_pointer(&event);
        share.stop();
        is_dragging.set_value(true);
        is_grabbing.set(true);
        has_lifted.set(true);
        focus_knob(knob_ref);
        let client_x = f64::from(event.client_x());
        let fallback = share.get_untracked();
        let next = share_at(track_ref, client_x, fallback);
        share.set(next);
    };
    let move_drag = move |event: PointerEvent| {
        let is_dragged = is_dragging.get_value();
        if !is_dragged {
            return;
        }
        let client_x = f64::from(event.client_x());
        let fallback = share.get_untracked();
        let next = share_at(track_ref, client_x, fallback);
        share.set(next);
    };
    let end_drag = move || {
        let is_dragged = is_dragging.get_value();
        if !is_dragged {
            return;
        }
        is_dragging.set_value(false);
        is_grabbing.set(false);
        let velocity = share.velocity();
        let carried = velocity * PROJECTION_S;
        let projected = share.get_untracked() + carried;
        let nearest = nearest_index_of(projected);
        let level = level_at(nearest);
        let stop_index = index_of_level(level);
        let target = share_of_index(stop_index);
        released_at.set_value(Some(stop_index));
        let reduces_motion = should_reduce_motion.get_untracked();
        share.glide_to(target, velocity, reduces_motion);
        on_value_change.run(level);
    };
    let move_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let current = index.get_untracked() as i64;
        let Some(target) = key_target_of(&key, current) else {
            return;
        };
        event.prevent_default();
        on_value_change.run(level_at(target));
    };
    let move_to = move |level: AutonomyLevel| {
        timeouts.clear_all();
        is_lifted.set(true);
        has_lifted.set(true);
        timeouts.schedule(move || is_lifted.set(false), HELD_MS);
        on_value_change.run(level);
    };
    handle.lift.set_value(Some(Callback::new(move_to)));

    let knob_style = move || {
        let current = share.value.get();
        let is_held = is_grabbing.get() || is_lifted.get();
        let reduces_motion = should_reduce_motion.get();
        let scale = held_scale_of(is_held, reduces_motion);
        let was_lifted = has_lifted.get();
        let lift = lift_of(was_lifted, scale);
        knob_style_of(current, lift)
    };
    let fill_style = move || fill_style_of(share.value.get());
    let dial_class = move || dial_class_of(is_grabbing.get());
    let dots = (0..LEVELS.len())
        .map(|stop_index| {
            view! {
                <span
                    aria-hidden="true"
                    class="bg-foreground/25 absolute top-1/2 size-1.5 -translate-x-1/2 -translate-y-1/2 rounded-full"
                    style=dot_style_of(stop_index)
                ></span>
            }
        })
        .collect_view();
    let stops = LEVELS
        .into_iter()
        .enumerate()
        .map(|(stop_index, level)| {
            let stop_class = move || stop_class_of(stop_index, level, value.get());
            view! {
                <button
                    type="button"
                    tabindex="-1"
                    on:click=move |_| on_value_change.run(level)
                    class=stop_class
                >
                    {stop_label_of(level)}
                </button>
            }
        })
        .collect_view();

    view! {
        <div class="flex flex-col gap-2">
            <div
                on:pointerdown=start_drag
                on:pointermove=move_drag
                on:pointerup=move |_| end_drag()
                on:pointercancel=move |_| end_drag()
                class=dial_class
            >
                <div node_ref=track_ref class="@container relative h-full">
                    <span class="bg-foreground/[0.08] absolute inset-x-0 top-1/2 h-1.5 -translate-y-1/2 rounded-full"></span>
                    <span
                        aria-hidden="true"
                        class="bg-primary/80 absolute inset-x-0 top-1/2 h-1.5 origin-left -translate-y-1/2 rounded-full"
                        style=fill_style
                    ></span>
                    {dots}
                    <span
                        node_ref=knob_ref
                        role="slider"
                        tabindex="0"
                        aria-label=label
                        aria-valuemin="0"
                        aria-valuemax=LAST_INDEX.to_string()
                        aria-valuenow=move || index.get().to_string()
                        aria-valuetext=value_text
                        on:keydown=move_from_keys
                        class="bg-card hairline-ring ring-foreground/15 dark:bg-foreground/90 focus-visible:ring-ring focus-visible:ring-offset-background absolute top-1/2 left-0 -mt-2.5 -ml-2.5 size-5 rounded-full shadow-[0_1px_3px_rgb(0_0_0/0.18)] outline-none focus-visible:ring-2 focus-visible:ring-offset-2"
                        style=knob_style
                    ></span>
                </div>
            </div>
            <div class="relative h-5 text-xs">{stops}</div>
        </div>
    }
    .into_any()
}

/// One tool's level: the default's, capped for a risky tool, or its own.
/// Letting a risky tool act on its own unfolds a confirmation first.
#[component]
fn ToolRow(
    rule: Signal<ToolRule>,
    #[prop(into)] default_level: Signal<AutonomyLevel>,
    on_change: Callback<ToolRule>,
) -> impl IntoView {
    let is_confirming = RwSignal::new(false);
    let confirm_id = use_id();
    let checkbox_id = use_id();
    let first = rule.get_untracked();
    let label = first.label;
    let risk_badge = risk_badge_of(&first);
    let effective = Memo::new(move |_| {
        let current = rule.get();
        let level = default_level.get();
        effective_level_of(&current, level)
    });
    let line = Signal::derive(move || {
        let current = rule.get();
        let level = default_level.get();
        rule_line_of(&current, level)
    });
    let line_value = Signal::derive(move || {
        let index = index_of_level(effective.get());
        index as f64
    });
    let segment_value = Signal::derive(move || {
        let level = effective.get();
        level.name().to_string()
    });
    let follows = Signal::derive(move || rule.get().follows_default);
    let pick = Callback::new(move |name: String| {
        let level = level_named(&name);
        let current = rule.get_untracked();
        let is_auto = level == AutonomyLevel::Auto;
        let needs_confirm = is_risky(&current) && is_auto;
        if needs_confirm {
            is_confirming.set(true);
            return;
        }
        is_confirming.set(false);
        on_change.run(ToolRule {
            follows_default: false,
            level,
            ..current
        });
    });
    let confirm_auto = Callback::new(move |_: MouseEvent| {
        is_confirming.set(false);
        let current = rule.get_untracked();
        on_change.run(ToolRule {
            follows_default: false,
            level: AutonomyLevel::Auto,
            ..current
        });
    });
    let cancel_auto = Callback::new(move |_: MouseEvent| is_confirming.set(false));
    let change_follows = Callback::new(move |checked: bool| {
        is_confirming.set(false);
        let current = rule.get_untracked();
        if checked {
            on_change.run(ToolRule {
                follows_default: true,
                ..current
            });
            return;
        }
        let level = effective.get_untracked();
        on_change.run(ToolRule {
            follows_default: false,
            level,
            ..current
        });
    });
    let label_for = checkbox_id.clone();
    let segments_label = format!("{label}: how much it may do on its own");
    let confirm_label = format!("Confirm that {label} may act on its own");
    let warning = format!(
        "{label} on its own means no one checks it before it happens. Some of it cannot be undone."
    );
    view! {
        <div class="flex flex-col gap-2 py-3">
            <div class="flex flex-wrap items-center gap-x-2 gap-y-1">
                <span class="text-[13px] font-medium">{label}</span>
                {risk_badge.map(|risk| view! { <RiskBadge risk=risk /> })}
            </div>
            <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
                <Segments
                    value=segment_value
                    segments=segments_of()
                    on_value_change=pick
                    label=segments_label
                />
                <label
                    for=label_for
                    class="text-muted-foreground flex cursor-pointer items-center gap-2 text-xs"
                >
                    <Checkbox id=checkbox_id checked=follows on_checked_change=change_follows />
                    "Same as default"
                </label>
            </div>
            <p class="text-muted-foreground text-xs">
                <WordRoll text=line value=line_value />
            </p>
            <Fold open=is_confirming id=confirm_id>
                <div
                    role="group"
                    aria-label=confirm_label
                    class="bg-destructive/10 flex flex-col gap-2.5 rounded-lg p-3"
                >
                    <p class="text-destructive-ink flex items-start gap-2 text-xs leading-5">
                        <CircleAlertIcon class="mt-0.5 size-3.5 shrink-0" />
                        {warning}
                    </p>
                    <div class="flex flex-wrap items-center gap-2">
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Destructive
                            on_click=confirm_auto
                        >
                            "Let it act on its own"
                        </Button>
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Ghost
                            on_click=cancel_auto
                        >
                            "Keep asking"
                        </Button>
                    </div>
                </div>
            </Fold>
        </div>
    }
    .into_any()
}

/// The rule of `kept`'s tool as the list holds it now.
fn latest_rule_of(rules: &[ToolRule], kept: ToolRule) -> ToolRule {
    let found = rules.iter().find(|rule| rule.id == kept.id);
    found.copied().unwrap_or(kept)
}

/// What an agent may do on its own: a default level on the dial, and each
/// tool following it or set apart.
#[component]
fn AutonomySettings(
    #[prop(into)] default_level: Signal<AutonomyLevel>,
    on_default_level_change: Callback<AutonomyLevel>,
    #[prop(into)] rules: Signal<Vec<ToolRule>>,
    on_rule_change: Callback<ToolRule>,
    agent_name: &'static str,
    dial: DialHandle,
) -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let title = format!("What {agent_name} may do on its own");
    let dial_label = format!("Default autonomy of {agent_name}");
    let sentence = Signal::derive(move || {
        let level = default_level.get();
        level_sentence_of(level).to_string()
    });
    let level_index = Signal::derive(move || {
        let index = index_of_level(default_level.get());
        index as f64
    });
    let row_of = move |rule: ToolRule| {
        let live = Signal::derive(move || latest_rule_of(&rules.get(), rule));
        view! {
            <li>
                <ToolRow rule=live default_level=default_level on_change=on_rule_change />
            </li>
        }
    };
    view! {
        <section
            aria-labelledby=labelled_by
            class="bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header>
                <h3 id=title_id class="text-sm font-medium">
                    {title}
                </h3>
                <p class="text-muted-foreground text-xs">
                    "The default applies to every tool that follows it."
                </p>
            </header>
            <div class="flex flex-col gap-3">
                <AutonomyDial
                    value=default_level
                    on_value_change=on_default_level_change
                    label=dial_label
                    handle=dial
                />
                <p class="bg-foreground/[0.03] rounded-lg px-3 py-2 text-[13px] leading-5">
                    <WordRoll text=sentence value=level_index />
                </p>
            </div>
            <ul aria-label="Tools" class="flex flex-col gap-1">
                <For each=move || rules.get() key=|rule| rule.id children=row_of />
            </ul>
        </section>
    }
    .into_any()
}

fn initial_rules() -> Vec<ToolRule> {
    vec![
        ToolRule {
            id: "search",
            label: "Search the web",
            risk: None,
            follows_default: true,
            level: AutonomyLevel::Risky,
        },
        ToolRule {
            id: "read",
            label: "Read files",
            risk: None,
            follows_default: true,
            level: AutonomyLevel::Risky,
        },
        ToolRule {
            id: "write",
            label: "Write files",
            risk: Some(RiskLevel::Medium),
            follows_default: true,
            level: AutonomyLevel::Risky,
        },
        ToolRule {
            id: "commands",
            label: "Run commands",
            risk: Some(RiskLevel::High),
            follows_default: false,
            level: AutonomyLevel::Ask,
        },
        ToolRule {
            id: "email",
            label: "Send email",
            risk: Some(RiskLevel::High),
            follows_default: true,
            level: AutonomyLevel::Risky,
        },
    ]
}

fn replace_rule(rules: &mut [ToolRule], next: ToolRule) {
    for rule in rules.iter_mut() {
        if rule.id == next.id {
            *rule = next;
        }
    }
}

fn rule_announcement_of(rule: &ToolRule, default_level: AutonomyLevel) -> String {
    let line = rule_line_of(rule, default_level);
    format!("{}: {line}", rule.label)
}

/// How much an agent may do on its own: a dial for the default, whose knob
/// glides with the hand and catches on the nearest stop, and each tool
/// following it, capped when risky, or set apart. The demonstration moves
/// the dial between its stops.
#[component]
pub fn Review03() -> impl IntoView {
    let default_level = RwSignal::new(START_LEVEL);
    let rules = RwSignal::new(initial_rules());
    let message = RwSignal::new(String::new());
    let dial = DialHandle::new();
    let change_default = Callback::new(move |level: AutonomyLevel| {
        default_level.set(level);
        let stop = stop_label_of(level);
        message.set(format!("Default set to {stop}"));
    });
    let change_rule = Callback::new(move |next: ToolRule| {
        rules.update(|current| replace_rule(current, next));
        let current_default = default_level.get_untracked();
        message.set(rule_announcement_of(&next, current_default));
    });
    let reset_demo = move || {
        default_level.set(START_LEVEL);
        rules.set(initial_rules());
    };
    let steps = vec![
        AutoplayStep::new(1600.0, move || dial.move_to(AutonomyLevel::Auto)),
        AutoplayStep::new(2400.0, move || dial.move_to(AutonomyLevel::Risky)),
        AutoplayStep::new(800.0, move || dial.move_to(AutonomyLevel::Ask)),
        AutoplayStep::new(2400.0, move || dial.move_to(AutonomyLevel::Risky)),
        AutoplayStep::new(1200.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2600.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let announcement = Signal::derive(move || {
        let is_autoplaying = demo.is_autoplaying.get();
        let current = message.get();
        spoken_unless(is_autoplaying, &current).to_string()
    });
    view! {
        <div node_ref=demo.node_ref class="flex w-full max-w-[30rem] flex-col gap-2">
            <ClockGate is_active=demo.is_in_view>
                <AutonomySettings
                    agent_name="Researcher"
                    default_level=default_level
                    on_default_level_change=change_default
                    rules=rules
                    on_rule_change=change_rule
                    dial=dial
                />
            </ClockGate>
            <LiveRegion message=announcement />
        </div>
    }
}

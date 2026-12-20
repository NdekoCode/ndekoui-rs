use std::rc::Rc;

use dioxus::core::Task;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::CircleAlertIcon;
use ndekoui_dioxus::motion::{Spring, SpringOptions};
use ndekoui_dioxus::time::{Frames, now_ms};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_timeouts::use_timeouts;
use crate::components::agent_run::RiskLevel;
use crate::components::demonstration::{hold, spoken_unless};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::checkbox::Checkbox;
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

use self::parts::risk_badge::RiskBadge;

/// Keeps the pointer on the dial while it drags, as `setPointerCapture`
/// does in React: the element under the pointer takes it, and its events
/// still reach the dial's handlers.
const CAPTURE: &str = r#"
const element = document.elementFromPoint(__X__, __Y__);
try {
  element?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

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

fn key_target_of(key: &Key, index: i64) -> Option<i64> {
    match key {
        Key::ArrowLeft | Key::ArrowDown => Some(index - 1),
        Key::ArrowRight | Key::ArrowUp => Some(index + 1),
        Key::Home => Some(0),
        Key::End => Some(LAST_INDEX as i64),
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
/// moved by the catch on the page's frames until a newer glide or a grab
/// stops it.
#[derive(Clone, Copy)]
struct KnobShare {
    value: Signal<f64>,
    trace: CopyValue<ShareTrace>,
    settling: Signal<Option<Task>>,
}

impl KnobShare {
    /// The share, followed as it changes.
    fn current(&self) -> f64 {
        let value = self.value;
        value()
    }

    fn peek(&self) -> f64 {
        *self.value.peek()
    }

    fn set(&self, next: f64) {
        let now = now_ms();
        let mut trace = self.trace;
        trace.with_mut(|trace| trace.record(next, now));
        let mut value = self.value;
        value.set(next);
    }

    fn velocity(&self) -> f64 {
        let now = now_ms();
        self.trace.peek().velocity(now)
    }

    fn stop(&self) {
        let mut settling = self.settling;
        let running = settling.take();
        let Some(running) = running else {
            return;
        };
        running.cancel();
    }

    /// Sends the knob to `target` with the catch, starting at `velocity`,
    /// or puts it there at once when motion is reduced.
    fn glide_to(&self, target: f64, velocity: f64, should_reduce_motion: bool) {
        self.stop();
        if should_reduce_motion {
            self.set(target);
            return;
        }
        let from = self.peek();
        let spring = Spring::new(&CATCH, from, target, velocity);
        let task = spawn(settle(*self, spring));
        let mut settling = self.settling;
        settling.set(Some(task));
    }
}

fn use_knob_share(initial: f64) -> KnobShare {
    let value = use_signal(|| initial);
    let trace = use_hook(|| CopyValue::new(ShareTrace::new(initial, now_ms())));
    let settling = use_signal(|| None::<Task>);
    KnobShare {
        value,
        trace,
        settling,
    }
}

/// Moves the share along the spring, a frame at a time, until it is done.
async fn settle(share: KnobShare, spring: Spring) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let time = elapsed.max(0.0);
        let sample = spring.sample(time);
        share.set(sample.value);
        if sample.is_done {
            return;
        }
    }
}

/// The left edge and the width of the track, read when a drag starts.
#[derive(Clone, Copy, PartialEq)]
struct TrackBox {
    left: f64,
    width: f64,
}

async fn track_box_of(track: Option<Rc<MountedData>>) -> Option<TrackBox> {
    let track = track?;
    let rect = track.get_client_rect().await.ok()?;
    let found = TrackBox {
        left: rect.origin.x,
        width: rect.size.width,
    };
    Some(found)
}

/// Where the pointer sits on the track, as a share of its width, past the
/// ends only by the rubber band.
fn share_at(track: TrackBox, client_x: f64) -> f64 {
    let offset = client_x - track.left;
    let raw = offset / track.width;
    rubber_band(raw)
}

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let pointer = event.pointer_id().to_string();
    let x = point.x.to_string();
    let y = point.y.to_string();
    let with_x = CAPTURE.replace("__X__", &x);
    let with_y = with_x.replace("__Y__", &y);
    let script = with_y.replace("__POINTER__", &pointer);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

fn focus_knob(knob: Signal<Option<Rc<MountedData>>>) {
    let mounted = knob.peek().clone();
    let Some(mounted) = mounted else {
        return;
    };
    spawn(async move {
        let _ = mounted.set_focus(true).await;
    });
}

/// Moves the dial from outside, for a demonstration: the knob glides to a
/// stop, held the way a finger holds it, and catches there.
#[derive(Clone, Copy, PartialEq)]
struct DialHandle {
    lift: CopyValue<Option<Callback<AutonomyLevel>>>,
}

impl DialHandle {
    fn move_to(&self, level: AutonomyLevel) {
        let Some(lift) = self.lift.cloned() else {
            return;
        };
        lift.call(level);
    }
}

fn use_dial_handle() -> DialHandle {
    let lift = use_hook(|| CopyValue::new(None));
    DialHandle { lift }
}

/// The default level as a knob on a track with three stops: dragged, with
/// the catch carrying a flick on, past the ends on a rubber band, moved by
/// the arrow keys, or picked by the name of a stop.
#[component]
fn AutonomyDial(
    value: AutonomyLevel,
    on_value_change: EventHandler<AutonomyLevel>,
    label: String,
    handle: DialHandle,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let index = index_of_level(value);
    let share = use_knob_share(share_of_index(index));
    let mut is_grabbing = use_signal(|| false);
    let mut is_lifted = use_signal(|| false);
    let mut has_lifted = use_signal(|| false);
    let timeouts = use_timeouts();
    let mut track = use_signal(|| None::<Rc<MountedData>>);
    let mut knob = use_signal(|| None::<Rc<MountedData>>);
    let mut track_box = use_signal(|| None::<TrackBox>);
    let mut is_dragging = use_hook(|| CopyValue::new(false));
    let mut released_at = use_hook(|| CopyValue::new(None::<usize>));
    let reduces_motion = should_reduce_motion();
    let stop = stop_label_of(value);
    let sentence = level_sentence_of(value);
    let value_text = format!("{stop}. {sentence}");

    // Effects run after mount, and never on the server.
    use_effect(use_reactive(
        (&index, &reduces_motion),
        move |(index, reduces_motion)| {
            let is_dragged = *is_dragging.peek();
            if is_dragged {
                return;
            }
            let was_released_here = *released_at.peek() == Some(index);
            released_at.set(None);
            // A release already sent the knob to this stop with the speed
            // of the hand: it is left to land.
            if was_released_here {
                return;
            }
            let target = share_of_index(index);
            share.glide_to(target, 0.0, reduces_motion);
        },
    ));

    let start_drag = move |event: PointerEvent| {
        let button = event.trigger_button();
        let is_primary = button == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        capture_pointer(&event);
        share.stop();
        is_dragging.set(true);
        is_grabbing.set(true);
        has_lifted.set(true);
        focus_knob(knob);
        let client_x = event.client_coordinates().x;
        let mounted = track.peek().clone();
        // The track's box comes back from the page: the knob jumps under
        // the pointer once it is known, if the hand still holds it.
        spawn(async move {
            let found = track_box_of(mounted).await;
            let Some(found) = found else {
                return;
            };
            track_box.set(Some(found));
            let is_dragged = *is_dragging.peek();
            if !is_dragged {
                return;
            }
            let next = share_at(found, client_x);
            share.set(next);
        });
    };
    let move_drag = move |event: PointerEvent| {
        let is_dragged = *is_dragging.peek();
        if !is_dragged {
            return;
        }
        let Some(found) = *track_box.peek() else {
            return;
        };
        let client_x = event.client_coordinates().x;
        let next = share_at(found, client_x);
        share.set(next);
    };
    let mut end_drag = move || {
        let is_dragged = *is_dragging.peek();
        if !is_dragged {
            return;
        }
        is_dragging.set(false);
        is_grabbing.set(false);
        let velocity = share.velocity();
        let carried = velocity * PROJECTION_S;
        let projected = share.peek() + carried;
        let nearest = nearest_index_of(projected);
        let level = level_at(nearest);
        let stop_index = index_of_level(level);
        let target = share_of_index(stop_index);
        released_at.set(Some(stop_index));
        share.glide_to(target, velocity, reduces_motion);
        on_value_change.call(level);
    };
    let move_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let current = index as i64;
        let Some(target) = key_target_of(&key, current) else {
            return;
        };
        event.prevent_default();
        on_value_change.call(level_at(target));
    };
    let move_to = use_callback(move |level: AutonomyLevel| {
        timeouts.clear_all();
        is_lifted.set(true);
        has_lifted.set(true);
        timeouts.schedule(move || is_lifted.set(false), HELD_MS);
        on_value_change.call(level);
    });
    let mut lift = handle.lift;
    lift.set(Some(move_to));

    let current_share = share.current();
    let is_held = is_grabbing() || is_lifted();
    let scale = held_scale_of(is_held, reduces_motion);
    let lift_scale = lift_of(has_lifted(), scale);
    let knob_style = knob_style_of(current_share, lift_scale);
    let fill_style = fill_style_of(current_share);
    let dial_class = dial_class_of(is_grabbing());
    rsx! {
        div { class: "flex flex-col gap-2",
            div {
                onpointerdown: start_drag,
                onpointermove: move_drag,
                onpointerup: move |_| end_drag(),
                onpointercancel: move |_| end_drag(),
                class: "{dial_class}",
                div {
                    class: "@container relative h-full",
                    onmounted: move |event: MountedEvent| track.set(Some(event.data())),
                    span { class: "bg-foreground/[0.08] absolute inset-x-0 top-1/2 h-1.5 -translate-y-1/2 rounded-full" }
                    span {
                        "aria-hidden": "true",
                        class: "bg-primary/80 absolute inset-x-0 top-1/2 h-1.5 origin-left -translate-y-1/2 rounded-full",
                        style: "{fill_style}",
                    }
                    for stop_index in 0..LEVELS.len() {
                        span {
                            key: "{stop_index}",
                            "aria-hidden": "true",
                            class: "bg-foreground/25 absolute top-1/2 size-1.5 -translate-x-1/2 -translate-y-1/2 rounded-full",
                            style: dot_style_of(stop_index),
                        }
                    }
                    span {
                        role: "slider",
                        tabindex: "0",
                        "aria-label": label,
                        "aria-valuemin": "0",
                        "aria-valuemax": "{LAST_INDEX}",
                        "aria-valuenow": "{index}",
                        "aria-valuetext": value_text,
                        onkeydown: move_from_keys,
                        onmounted: move |event: MountedEvent| knob.set(Some(event.data())),
                        class: "bg-card hairline-ring ring-foreground/15 dark:bg-foreground/90 focus-visible:ring-ring focus-visible:ring-offset-background absolute top-1/2 left-0 -mt-2.5 -ml-2.5 size-5 rounded-full shadow-[0_1px_3px_rgb(0_0_0/0.18)] outline-none focus-visible:ring-2 focus-visible:ring-offset-2",
                        style: "{knob_style}",
                    }
                }
            }
            div { class: "relative h-5 text-xs",
                for (stop_index, level) in LEVELS.into_iter().enumerate() {
                    button {
                        key: "{stop_index}",
                        r#type: "button",
                        tabindex: "-1",
                        onclick: move |_| on_value_change.call(level),
                        class: stop_class_of(stop_index, level, value),
                        {stop_label_of(level)}
                    }
                }
            }
        }
    }
}

/// One tool's level: the default's, capped for a risky tool, or its own.
/// Letting a risky tool act on its own unfolds a confirmation first.
#[component]
fn ToolRow(
    rule: ToolRule,
    default_level: AutonomyLevel,
    on_change: EventHandler<ToolRule>,
) -> Element {
    let mut is_confirming = use_signal(|| false);
    let confirm_id = use_id();
    let checkbox_id = use_id();
    let effective = effective_level_of(&rule, default_level);
    let line = rule_line_of(&rule, default_level);
    let line_value = index_of_level(effective) as f64;
    let risky = is_risky(&rule);
    let risk_badge = risk_badge_of(&rule);
    let pick = move |name: String| {
        let level = level_named(&name);
        let is_auto = level == AutonomyLevel::Auto;
        let needs_confirm = risky && is_auto;
        if needs_confirm {
            is_confirming.set(true);
            return;
        }
        is_confirming.set(false);
        on_change.call(ToolRule {
            follows_default: false,
            level,
            ..rule
        });
    };
    let confirm_auto = move |_: MouseEvent| {
        is_confirming.set(false);
        on_change.call(ToolRule {
            follows_default: false,
            level: AutonomyLevel::Auto,
            ..rule
        });
    };
    let cancel_auto = move |_: MouseEvent| is_confirming.set(false);
    let change_follows = move |checked: bool| {
        is_confirming.set(false);
        if checked {
            on_change.call(ToolRule {
                follows_default: true,
                ..rule
            });
            return;
        }
        on_change.call(ToolRule {
            follows_default: false,
            level: effective,
            ..rule
        });
    };
    let tool_label = rule.label;
    let segments_label = format!("{tool_label}: how much it may do on its own");
    let confirm_label = format!("Confirm that {tool_label} may act on its own");
    let label_for = checkbox_id.clone();
    let is_open = is_confirming();
    rsx! {
        div { class: "flex flex-col gap-2 py-3",
            div { class: "flex flex-wrap items-center gap-x-2 gap-y-1",
                span { class: "text-[13px] font-medium", "{tool_label}" }
                if let Some(risk) = risk_badge {
                    RiskBadge { risk }
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-x-3 gap-y-2",
                Segments {
                    value: effective.name(),
                    segments: segments_of(),
                    on_value_change: pick,
                    label: segments_label,
                }
                label {
                    r#for: label_for,
                    class: "text-muted-foreground flex cursor-pointer items-center gap-2 text-xs",
                    Checkbox {
                        id: checkbox_id,
                        checked: rule.follows_default,
                        on_checked_change: change_follows,
                    }
                    "Same as default"
                }
            }
            p { class: "text-muted-foreground text-xs",
                WordRoll { text: line, value: line_value }
            }
            Fold { open: is_open, id: confirm_id,
                div {
                    role: "group",
                    "aria-label": confirm_label,
                    class: "bg-destructive/10 flex flex-col gap-2.5 rounded-lg p-3",
                    p { class: "text-destructive-ink flex items-start gap-2 text-xs leading-5",
                        CircleAlertIcon { class: "mt-0.5 size-3.5 shrink-0" }
                        "{tool_label} on its own means no one checks it before it happens. Some of it cannot be undone."
                    }
                    div { class: "flex flex-wrap items-center gap-2",
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Destructive,
                            onclick: confirm_auto,
                            "Let it act on its own"
                        }
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            onclick: cancel_auto,
                            "Keep asking"
                        }
                    }
                }
            }
        }
    }
}

/// What an agent may do on its own: a default level on the dial, and each
/// tool following it or set apart.
#[component]
fn AutonomySettings(
    default_level: AutonomyLevel,
    on_default_level_change: EventHandler<AutonomyLevel>,
    rules: Vec<ToolRule>,
    on_rule_change: EventHandler<ToolRule>,
    agent_name: &'static str,
    dial: DialHandle,
) -> Element {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let title = format!("What {agent_name} may do on its own");
    let dial_label = format!("Default autonomy of {agent_name}");
    let sentence = level_sentence_of(default_level).to_string();
    let level_index = index_of_level(default_level) as f64;
    rsx! {
        section {
            "aria-labelledby": labelled_by,
            class: "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header {
                h3 { id: title_id, class: "text-sm font-medium", "{title}" }
                p { class: "text-muted-foreground text-xs",
                    "The default applies to every tool that follows it."
                }
            }
            div { class: "flex flex-col gap-3",
                AutonomyDial {
                    value: default_level,
                    on_value_change: on_default_level_change,
                    label: dial_label,
                    handle: dial,
                }
                p { class: "bg-foreground/[0.03] rounded-lg px-3 py-2 text-[13px] leading-5",
                    WordRoll { text: sentence, value: level_index }
                }
            }
            ul { "aria-label": "Tools", class: "flex flex-col gap-1",
                for rule in rules {
                    li { key: "{rule.id}",
                        ToolRow {
                            rule,
                            default_level,
                            on_change: on_rule_change,
                        }
                    }
                }
            }
        }
    }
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
pub fn Review03() -> Element {
    let mut default_level = use_signal(|| START_LEVEL);
    let mut rules = use_signal(initial_rules);
    let mut message = use_signal(String::new);
    let dial = use_dial_handle();
    let change_default = move |level: AutonomyLevel| {
        default_level.set(level);
        let stop = stop_label_of(level);
        message.set(format!("Default set to {stop}"));
    };
    let change_rule = move |next: ToolRule| {
        rules.with_mut(|current| replace_rule(current, next));
        let current_default = *default_level.peek();
        message.set(rule_announcement_of(&next, current_default));
    };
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
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    let is_autoplaying = demo.is_autoplaying();
    let current_message = message();
    let announcement = spoken_unless(is_autoplaying, &current_message).to_string();
    rsx! {
        div {
            class: "flex w-full max-w-[30rem] flex-col gap-2",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            ClockGate { is_active: demo.is_in_view(),
                AutonomySettings {
                    agent_name: "Researcher",
                    default_level: default_level(),
                    on_default_level_change: change_default,
                    rules: rules(),
                    on_rule_change: change_rule,
                    dial,
                }
            }
            LiveRegion { message: announcement }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

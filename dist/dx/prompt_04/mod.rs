use std::collections::HashMap;
use std::rc::Rc;

use dioxus::core::Task;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::motion::{
    Glide, SpringOptions, Transition, TravelGroup, ValueVelocity, use_travel, use_travel_group,
};
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_dioxus::time::{Frames, now_ms};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use self::parts::lab_tile::LabTile;
use self::parts::labs::LabId;
use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::{hold, spoken_unless};
use crate::components::motion_presets::spring_of;
use crate::components::brand_tile::BrandTileSize;
use crate::components::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::drawn_check::DrawnCheck;
use crate::components::input::Input;
use crate::components::live_region::LiveRegion;
use crate::components::popover::{
    Align, Popover, PopoverContent, PopoverTitle, PopoverTrigger, Side,
};

/// How long a model thinks before it answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effort {
    Low,
    Medium,
    High,
    Max,
}

impl Effort {
    fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Max => "Max",
        }
    }
}

/// A model and what one answer costs it, at Low and at Max effort; the
/// stops between grow geometrically.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffortModel {
    pub id: &'static str,
    pub name: &'static str,
    pub lab: LabId,
    /// Seconds per answer at Low and at Max effort.
    pub seconds: (f64, f64),
    /// Dollars per answer at Low and at Max effort.
    pub cost: (f64, f64),
}

const EFFORTS: [Effort; 4] = [Effort::Low, Effort::Medium, Effort::High, Effort::Max];

const LAST_INDEX: usize = EFFORTS.len() - 1;

/// Live figures move in twentieths of a stop, so digits roll with the
/// finger without a render per frame.
const LIVE_STEPS_PER_STOP: f64 = 20.0;

/// How far a flick carries, in seconds of its release velocity.
const PROJECTION_S: f64 = 0.16;

/// Past either end the knob follows the finger at this fraction of the
/// distance.
const EDGE_RESISTANCE: f64 = 0.18;

const SETTLE: Transition = Transition::Spring(SpringOptions::physical(420.0, 34.0, 1.0));

/// The knob grows while a finger holds it.
const HELD_SCALE: f64 = 1.15;

/// motion's 0.12 s tween on the knob's `scale`.
const LIFT_TRANSITION: &str = "scale 120ms cubic-bezier(0, 0, 0.58, 1)";

/// Keeps the pointer on the track while it drags, as `setPointerCapture`
/// does in React: the element under the pointer is the track or a child
/// of it, whose events reach the track.
const CAPTURE: &str = r#"
const element = document.elementFromPoint(__X__, __Y__);
try {
  element?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

const KNOB: &str = "bg-card hairline-ring ring-foreground/15 dark:bg-foreground/90 focus-visible:ring-ring focus-visible:ring-offset-background absolute top-1/2 left-0 -mt-2.5 -ml-2.5 size-5 rounded-full shadow-[0_1px_3px_rgb(0_0_0/0.18)] outline-none focus-visible:ring-2 focus-visible:ring-offset-2";

const STOP_DOT: &str = "bg-card hairline-ring ring-foreground/20 absolute top-1/2 size-1.5 -translate-x-1/2 -translate-y-1/2 rounded-full";

const STOP_LABEL: &str = "absolute top-0 cursor-pointer whitespace-nowrap transition-[color,scale] duration-150 active:scale-[0.97]";

const ROW: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 relative grid h-10 cursor-pointer grid-cols-[1fr_3.5rem_4rem] items-center gap-2 rounded-lg px-2.5 text-start text-[13px] outline-none focus-visible:ring-[3px]";

const HIGHLIGHT: &str =
    "bg-foreground/[0.05] dark:bg-foreground/[0.07] absolute inset-0 rounded-lg";

const CONTROL_CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const COMPOSER: &str = "bg-card hairline-ring ring-border flex items-center gap-2 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const MODELS: &[EffortModel] = &[
    EffortModel {
        id: "claude-haiku",
        name: "Claude Haiku",
        lab: LabId::Anthropic,
        seconds: (1.2, 6.4),
        cost: (0.001, 0.006),
    },
    EffortModel {
        id: "claude-sonnet",
        name: "Claude Sonnet",
        lab: LabId::Anthropic,
        seconds: (2.4, 18.0),
        cost: (0.004, 0.038),
    },
    EffortModel {
        id: "claude-opus",
        name: "Claude Opus",
        lab: LabId::Anthropic,
        seconds: (5.5, 52.0),
        cost: (0.019, 0.24),
    },
    EffortModel {
        id: "gemini-pro",
        name: "Gemini Pro",
        lab: LabId::Google,
        seconds: (4.1, 37.0),
        cost: (0.011, 0.12),
    },
];

const START_MODEL: &str = "claude-sonnet";

const OPUS: &str = "claude-opus";

const START_EFFORT: Effort = Effort::High;

fn index_of(effort: Effort) -> usize {
    match effort {
        Effort::Low => 0,
        Effort::Medium => 1,
        Effort::High => 2,
        Effort::Max => 3,
    }
}

fn effort_labels() -> Vec<String> {
    let labels = EFFORTS.iter().map(|effort| effort.label().to_string());
    labels.collect()
}

fn share_of_index(index: usize) -> f64 {
    let last = LAST_INDEX as f64;
    index as f64 / last
}

fn percent_of(share: f64) -> String {
    let percent = share * 100.0;
    format!("{percent}%")
}

/// The knob travels by transform: its share of the width of the track,
/// which is a size container.
fn knob_offset_of(share: f64) -> String {
    format!("calc({share} * 100cqw)")
}

fn dot_style_of(index: usize) -> String {
    let share = share_of_index(index);
    let left = percent_of(share);
    format!("left:{left}")
}

fn bounded_index(index: i64) -> usize {
    let last = LAST_INDEX as i64;
    let bounded = index.clamp(0, last);
    bounded as usize
}

fn nearest_index_of(position: f64) -> usize {
    let rounded = position.round();
    bounded_index(rounded as i64)
}

fn quantize(position: f64) -> f64 {
    let scaled = position * LIVE_STEPS_PER_STOP;
    let steps = scaled.round();
    let quantized = steps / LIVE_STEPS_PER_STOP;
    let last = LAST_INDEX as f64;
    quantized.clamp(0.0, last)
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

fn clamped_share(share: f64) -> f64 {
    share.clamp(0.0, 1.0)
}

fn figure_at(range: (f64, f64), position: f64) -> f64 {
    let (at_low, at_max) = range;
    let ratio = at_max / at_low;
    let progress = position / LAST_INDEX as f64;
    let growth = ratio.powf(progress);
    at_low * growth
}

fn rounded_seconds(seconds: f64) -> f64 {
    let tenths = seconds * 10.0;
    let rounded = tenths.round();
    rounded / 10.0
}

fn rounded_cost(cost: f64) -> f64 {
    let thousandths = cost * 1000.0;
    let rounded = thousandths.round();
    rounded / 1000.0
}

fn seconds_of(model: &EffortModel, position: f64) -> f64 {
    let seconds = figure_at(model.seconds, position);
    rounded_seconds(seconds)
}

fn cost_of(model: &EffortModel, position: f64) -> f64 {
    let cost = figure_at(model.cost, position);
    rounded_cost(cost)
}

fn seconds_format() -> NumberFormatOptions {
    NumberFormatOptions {
        minimum_fraction_digits: Some(1),
        maximum_fraction_digits: Some(1),
        ..NumberFormatOptions::new()
    }
}

fn cost_format() -> NumberFormatOptions {
    NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        minimum_fraction_digits: Some(3),
        maximum_fraction_digits: Some(3),
        ..NumberFormatOptions::new()
    }
}

fn stop_tone_of(is_current: bool) -> &'static str {
    if is_current {
        return "text-foreground";
    }
    "text-muted-foreground hover:text-foreground"
}

fn stop_align_of(index: usize) -> &'static str {
    if index == 0 {
        return "start-0 text-start";
    }
    if index == LAST_INDEX {
        return "end-0 text-end";
    }
    "-translate-x-1/2 text-center"
}

/// The stops between the ends sit at their share of the track; the end
/// ones are pinned by their classes and have no style.
fn stop_left_of(index: usize) -> Option<String> {
    let is_first = index == 0;
    let is_last = index == LAST_INDEX;
    let is_edge = is_first || is_last;
    if is_edge {
        return None;
    }
    let style = dot_style_of(index);
    Some(style)
}

fn stop_class_of(index: usize, nearest: usize) -> String {
    let align = stop_align_of(index);
    let tone = stop_tone_of(index == nearest);
    cn(&[STOP_LABEL, align, tone])
}

/// The stop a key moves the knob to, before it is held to the track.
fn key_target_of(key: &str, index: usize) -> Option<i64> {
    let current = index as i64;
    match key {
        "ArrowLeft" | "ArrowDown" => Some(current - 1),
        "ArrowRight" | "ArrowUp" => Some(current + 1),
        "Home" => Some(0),
        "End" => Some(LAST_INDEX as i64),
        _ => None,
    }
}

fn cursor_of(is_grabbing: bool) -> &'static str {
    if is_grabbing {
        return "cursor-grabbing";
    }
    "cursor-grab"
}

fn track_class_of(is_grabbing: bool) -> String {
    let cursor = cursor_of(is_grabbing);
    format!("relative h-9 touch-none px-3 select-none {cursor}")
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
/// takes a transition that never slows the drag.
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

fn row_step_of(key: &str) -> i64 {
    match key {
        "ArrowUp" | "ArrowLeft" => -1,
        "ArrowDown" | "ArrowRight" => 1,
        _ => 0,
    }
}

fn is_edge_key(key: &str) -> bool {
    let is_home = key == "Home";
    let is_end = key == "End";
    is_home || is_end
}

/// The row a key moves the choice to, wrapping at the ends.
fn move_index_of(key: &str, current: usize, count: usize) -> usize {
    if key == "Home" {
        return 0;
    }
    if key == "End" {
        return count - 1;
    }
    let step = row_step_of(key);
    let start = current as i64;
    let total = count as i64;
    let moved = start + step;
    let wrapped = moved + total;
    let index = wrapped % total;
    index as usize
}

fn tab_index_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "0";
    }
    "-1"
}

fn picked_index_of(models: &[EffortModel], id: &str) -> usize {
    let found = models.iter().position(|model| model.id == id);
    found.unwrap_or(0)
}

fn model_in(models: &[EffortModel], id: &str) -> EffortModel {
    let found = models.iter().find(|model| model.id == id);
    let fallback = models[0];
    found.copied().unwrap_or(fallback)
}

fn value_text_of(model: &EffortModel, effort: Effort) -> String {
    let position = index_of(effort) as f64;
    let seconds = seconds_of(model, position);
    let cost = cost_of(model, position);
    let label = effort.label();
    format!(
        "{label}: about {seconds:.1} seconds and ${cost:.3} per answer with {}",
        model.name
    )
}

fn chip_label_of(model: &EffortModel, effort: Effort) -> String {
    let label = effort.label();
    format!("{}, {label}", model.name)
}

/// Where the figures read: the knob's live place while a hand moves it,
/// else the stop it rests on.
fn position_of(live: Option<f64>, effort: Effort) -> f64 {
    let resting = index_of(effort) as f64;
    live.unwrap_or(resting)
}

/// The knob's share of the track, as a motion value: set by the hand, or
/// moved by the settle on the page's frames until a newer glide or a grab
/// stops it.
#[derive(Clone, Copy)]
struct KnobShare {
    value: Signal<f64>,
    motion: CopyValue<ValueVelocity>,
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
        let mut motion = self.motion;
        motion.with_mut(|motion| motion.set(next, now));
        let mut value = self.value;
        value.set(next);
    }

    /// In shares per second.
    fn velocity(&self) -> f64 {
        let now = now_ms();
        self.motion.peek().velocity(now)
    }

    fn stop(&self) {
        let mut settling = self.settling;
        let running = settling.take();
        let Some(running) = running else {
            return;
        };
        running.cancel();
    }

    /// Sends the knob to `target` on the settle, starting at `velocity`.
    /// `landed` runs once it gets there, and never when a newer glide or a
    /// grab stops it first.
    fn glide_to(&self, target: f64, velocity: f64, landed: Box<dyn FnOnce()>) {
        self.stop();
        let from = self.peek();
        let glide = Glide::new(&SETTLE, from, target, velocity);
        let task = spawn(settle(*self, glide, landed));
        let mut settling = self.settling;
        settling.set(Some(task));
    }
}

fn use_knob_share(initial: f64) -> KnobShare {
    let value = use_signal(|| initial);
    let motion = use_hook(|| CopyValue::new(ValueVelocity::new(initial, now_ms())));
    let settling = use_signal(|| None::<Task>);
    KnobShare {
        value,
        motion,
        settling,
    }
}

/// Moves the share along the glide, a frame at a time, until it is over.
async fn settle(share: KnobShare, glide: Glide, landed: Box<dyn FnOnce()>) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let time = elapsed.max(0.0);
        let sample = glide.sample(time);
        share.set(sample.value);
        if sample.is_done {
            landed();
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

/// Gives the focus to `target` once the page has drawn it.
fn focus(target: Option<Rc<MountedData>>) {
    let Some(target) = target else {
        return;
    };
    spawn(async move {
        let _ = target.set_focus(true).await;
    });
}

/// Moves the knob from outside, for a demonstration: it glides to a stop,
/// held the way a finger holds it, and catches there.
#[derive(Clone, Copy, PartialEq)]
pub struct EffortHandle {
    glide: CopyValue<Option<Callback<Effort>>>,
}

impl EffortHandle {
    fn move_to(&self, effort: Effort) {
        let Some(glide) = self.glide.cloned() else {
            return;
        };
        glide.call(effort);
    }
}

fn use_effort_handle() -> EffortHandle {
    let glide = use_hook(|| CopyValue::new(None));
    EffortHandle { glide }
}

fn attach_handle(handle: Option<EffortHandle>, move_to: Callback<Effort>) {
    let Some(handle) = handle else {
        return;
    };
    let mut glide = handle.glide;
    glide.set(Some(move_to));
}

/// The effort as a knob on a track with four stops: dragged, with the
/// settle carrying a flick on, past the ends on a rubber band, moved by the
/// arrow keys, or picked by the name of a stop. While a hand moves it, the
/// figures follow its live place.
#[component]
fn EffortTrack(
    value: Effort,
    live_position: f64,
    on_value_change: Callback<Effort>,
    on_live_change: Callback<Option<f64>>,
    value_text: String,
    handle: Option<EffortHandle>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let index = index_of(value);
    let share = use_knob_share(share_of_index(index));
    let mut is_grabbing = use_signal(|| false);
    let mut is_lifted = use_signal(|| false);
    let mut has_lifted = use_signal(|| false);
    let mut track = use_signal(|| None::<Rc<MountedData>>);
    let mut knob = use_signal(|| None::<Rc<MountedData>>);
    let mut track_box = use_signal(|| None::<TrackBox>);
    let mut is_dragging = use_hook(|| CopyValue::new(false));
    let mut is_interacting = use_hook(|| CopyValue::new(false));
    let mut interaction = use_hook(|| CopyValue::new(0_u64));
    let reduces_motion = should_reduce_motion();
    let nearest_stop = nearest_index_of(live_position);

    // Effects run after mount, and never on the server.
    use_effect(move || {
        let latest = share.current();
        let is_live = *is_interacting.peek();
        if !is_live {
            return;
        }
        let position = latest * LAST_INDEX as f64;
        on_live_change.call(Some(quantize(position)));
    });
    use_effect(use_reactive(
        (&index, &reduces_motion),
        move |(index, reduces_motion)| {
            let is_busy = *is_interacting.peek();
            if is_busy {
                return;
            }
            let target = share_of_index(index);
            if reduces_motion {
                share.stop();
                share.set(target);
                return;
            }
            share.glide_to(target, 0.0, Box::new(|| {}));
        },
    ));

    let begin_interaction = use_callback(move |()| {
        share.stop();
        is_interacting.set(true);
        interaction.with_mut(|count| *count += 1);
    });
    let finish_interaction = use_callback(move |token: u64| {
        let is_latest = *interaction.peek() == token;
        if !is_latest {
            return;
        }
        is_interacting.set(false);
        is_lifted.set(false);
        on_live_change.call(None);
    });
    let settle_to = use_callback(move |(target_index, velocity): (usize, f64)| {
        let token = *interaction.peek();
        let target = share_of_index(target_index);
        on_value_change.call(EFFORTS[target_index]);
        if reduces_motion {
            share.set(target);
            finish_interaction.call(token);
            return;
        }
        let landed = Box::new(move || finish_interaction.call(token));
        share.glide_to(target, velocity, landed);
    });
    let start_drag = move |event: PointerEvent| {
        let button = event.trigger_button();
        let is_primary = button == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        capture_pointer(&event);
        begin_interaction.call(());
        is_dragging.set(true);
        is_grabbing.set(true);
        has_lifted.set(true);
        let knob_data = knob.peek().clone();
        focus(knob_data);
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
        let position = projected * LAST_INDEX as f64;
        settle_to.call((nearest_index_of(position), velocity));
    };
    let move_from_keys = move |event: KeyboardEvent| {
        let pressed = event.key();
        let key = pressed.to_string();
        let Some(target) = key_target_of(&key, index) else {
            return;
        };
        let bounded = bounded_index(target);
        let is_move = bounded != index;
        if !is_move {
            return;
        }
        event.prevent_default();
        begin_interaction.call(());
        settle_to.call((bounded, 0.0));
    };
    let jump_to = move |stop_index: usize| {
        begin_interaction.call(());
        settle_to.call((stop_index, 0.0));
    };
    let move_to = use_callback(move |effort: Effort| {
        begin_interaction.call(());
        is_lifted.set(true);
        has_lifted.set(true);
        settle_to.call((index_of(effort), 0.0));
    });
    attach_handle(handle, move_to);

    let current_share = share.current();
    let is_held = is_grabbing() || is_lifted();
    let scale = held_scale_of(is_held, reduces_motion);
    let lift = lift_of(has_lifted(), scale);
    let knob_style = knob_style_of(current_share, lift);
    let fill_style = fill_style_of(current_share);
    let track_class = track_class_of(is_grabbing());
    rsx! {
        div { class: "flex flex-col gap-1.5",
            div {
                onpointerdown: start_drag,
                onpointermove: move_drag,
                onpointerup: move |_| end_drag(),
                onpointercancel: move |_| end_drag(),
                class: track_class,
                div {
                    class: "@container relative h-full",
                    onmounted: move |event: MountedEvent| track.set(Some(event.data())),
                    span { class: "bg-foreground/[0.08] absolute inset-x-0 top-1/2 h-1.5 -translate-y-1/2 rounded-full" }
                    span {
                        aria_hidden: "true",
                        style: fill_style,
                        class: "bg-primary/85 absolute inset-x-0 top-1/2 h-1.5 origin-left -translate-y-1/2 rounded-full",
                    }
                    for stop_index in 0..EFFORTS.len() {
                        span {
                            key: "{stop_index}",
                            aria_hidden: "true",
                            style: dot_style_of(stop_index),
                            class: STOP_DOT,
                        }
                    }
                    span {
                        role: "slider",
                        tabindex: "0",
                        aria_label: "Effort",
                        aria_valuemin: "0",
                        aria_valuemax: "{LAST_INDEX}",
                        aria_valuenow: "{index}",
                        aria_valuetext: value_text,
                        onkeydown: move_from_keys,
                        onmounted: move |event: MountedEvent| knob.set(Some(event.data())),
                        style: knob_style,
                        class: KNOB,
                    }
                }
            }
            div { class: "relative mx-3 h-4 text-xs",
                for (stop_index, effort) in EFFORTS.into_iter().enumerate() {
                    button {
                        key: "{stop_index}",
                        r#type: "button",
                        tabindex: "-1",
                        onclick: move |_| jump_to(stop_index),
                        style: stop_left_of(stop_index),
                        class: stop_class_of(stop_index, nearest_stop),
                        {effort.label()}
                    }
                }
            }
        }
    }
}

/// The highlight under the picked row, gliding from the one picked before.
#[component]
fn Highlight(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
            aria_hidden: "true",
            class: HIGHLIGHT,
        }
    }
}

/// The models as radio rows, each with the time and the cost of one answer
/// at the knob's place.
#[component]
fn ModelRows(
    models: &'static [EffortModel],
    model_id: &'static str,
    on_model_change: Callback<&'static str>,
    position: f64,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let spring = spring_of(should_reduce_motion());
    let highlight = use_travel_group();
    let mut has_rendered = use_hook(|| CopyValue::new(false));
    use_effect(move || has_rendered.set(true));
    let starts_at_rest = !has_rendered.cloned();
    let mut row_buttons =
        use_hook(|| CopyValue::new(HashMap::<&'static str, Rc<MountedData>>::new()));
    let register = use_callback(move |(id, button): (&'static str, Rc<MountedData>)| {
        row_buttons.with_mut(|all| {
            all.insert(id, button);
        });
    });
    let move_from_keys = move |event: KeyboardEvent| {
        let pressed = event.key();
        let key = pressed.to_string();
        let is_arrow = row_step_of(&key) != 0;
        let is_edge = is_edge_key(&key);
        let is_move = is_arrow || is_edge;
        if !is_move {
            return;
        }
        event.prevent_default();
        let picked_index = picked_index_of(models, model_id);
        let next_index = move_index_of(&key, picked_index, models.len());
        let next = models[next_index];
        on_model_change.call(next.id);
        let button = row_buttons.peek().get(next.id).cloned();
        focus(button);
    };
    let mut rows = Vec::new();
    for model in models.iter().copied() {
        let is_picked = model.id == model_id;
        let seconds = seconds_of(&model, position);
        let cost = cost_of(&model, position);
        let row = rsx! {
            button {
                key: "{model.id}",
                r#type: "button",
                role: "radio",
                aria_checked: "{is_picked}",
                tabindex: tab_index_of(is_picked),
                "data-model": model.id,
                onclick: move |_| on_model_change.call(model.id),
                onkeydown: move_from_keys,
                onmounted: move |event: MountedEvent| register.call((model.id, event.data())),
                class: ROW,
                if is_picked {
                    Highlight { travel: highlight, transition: spring }
                }
                span { class: "relative flex min-w-0 items-center gap-2",
                    LabTile { lab: model.lab, size: BrandTileSize::Sm }
                    span { class: "truncate font-medium", "{model.name}" }
                    if is_picked {
                        DrawnCheck { class: "size-4", starts_at_rest }
                    }
                }
                span { class: "text-muted-foreground relative text-end text-xs",
                    MotionNumber {
                        value: seconds,
                        format: seconds_format(),
                        suffix: "s",
                    }
                }
                span { class: "relative text-end text-xs",
                    MotionNumber { value: cost, format: cost_format() }
                }
            }
        };
        rows.push(row);
    }
    rsx! {
        div { class: "flex flex-col gap-1",
            div {
                aria_hidden: "true",
                class: "text-muted-foreground grid grid-cols-[1fr_3.5rem_4rem] gap-2 px-2.5 text-[11px]",
                span { "Model" }
                span { class: "text-end", "Time" }
                span { class: "text-end", "Cost" }
            }
            div {
                role: "radiogroup",
                aria_label: "Model",
                class: "flex flex-col",
                {rows.into_iter()}
            }
        }
    }
}

/// A model and how hard it thinks, with the time and the cost of one
/// answer for each model at the chosen effort.
#[component]
pub fn EffortControl(
    models: &'static [EffortModel],
    model_id: &'static str,
    on_model_change: Callback<&'static str>,
    effort: Effort,
    on_effort_change: Callback<Effort>,
    /// Moves the knob from outside, for a demonstration.
    handle: Option<EffortHandle>,
    #[props(default)] class: &'static str,
) -> Element {
    let mut live_position = use_signal(|| None::<f64>);
    let position = position_of(live_position(), effort);
    let nearest = nearest_index_of(position);
    let nearest_label = EFFORTS[nearest].label();
    let nearest_value = nearest as f64;
    let model = model_in(models, model_id);
    let value_text = value_text_of(&model, effort);
    // The figures roll in twentieths of a stop: a frame that stays in the
    // same twentieth changes nothing.
    let change_live = use_callback(move |next: Option<f64>| {
        let is_same = *live_position.peek() == next;
        if is_same {
            return;
        }
        live_position.set(next);
    });
    let control_class = cn(&["flex flex-col gap-4", class]);
    rsx! {
        div { class: control_class,
            div { class: "flex flex-col gap-2",
                div { class: "flex items-baseline justify-between gap-3",
                    p { class: "text-sm font-medium", "Effort" }
                    p { class: "text-muted-foreground text-xs",
                        WordRoll {
                            text: nearest_label,
                            labels: effort_labels(),
                            value: nearest_value,
                        }
                    }
                }
                EffortTrack {
                    value: effort,
                    live_position: position,
                    on_value_change: on_effort_change,
                    on_live_change: change_live,
                    value_text,
                    handle,
                }
            }
            ModelRows {
                models,
                model_id,
                on_model_change,
                position,
            }
            p { class: "text-muted-foreground text-[11px]",
                "Time and cost per answer are illustrative"
            }
        }
    }
}

/// The model and the effort as a chip in a composer, opening the whole
/// control above it.
#[component]
fn EffortChip(
    models: &'static [EffortModel],
    model_id: &'static str,
    on_model_change: Callback<&'static str>,
    effort: Effort,
    on_effort_change: Callback<Effort>,
) -> Element {
    let model = model_in(models, model_id);
    let label = chip_label_of(&model, effort);
    let trigger_label = format!("Model and effort: {label}");
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let trigger_class = cn(&[&trigger_look, "gap-1.5 ps-1.5 pe-2"]);
    rsx! {
        Popover {
            PopoverTrigger { class: trigger_class, aria_label: trigger_label,
                LabTile { lab: model.lab, size: BrandTileSize::Sm }
                WordRoll { text: label }
                ChevronDownIcon { class: "text-muted-foreground size-3.5" }
            }
            PopoverContent {
                side: Side::Top,
                align: Align::End,
                class: "w-[22rem] max-w-[calc(100vw-2rem)] p-4",
                PopoverTitle { class: "sr-only", "Model and effort" }
                EffortControl {
                    models,
                    model_id,
                    on_model_change,
                    effort,
                    on_effort_change,
                }
            }
        }
    }
}

/// A model picker with an effort knob: the time and the cost of an answer
/// roll with the knob, and the same control opens from a chip in a
/// composer.
#[component]
pub fn Prompt04() -> Element {
    let mut model_id = use_signal(|| START_MODEL);
    let mut effort = use_signal(|| START_EFFORT);
    let control = use_effort_handle();
    let change_model = use_callback(move |id: &'static str| model_id.set(id));
    let change_effort = use_callback(move |next: Effort| effort.set(next));
    let steps = vec![
        AutoplayStep::new(1500.0, move || control.move_to(Effort::Medium)),
        AutoplayStep::new(620.0, move || control.move_to(Effort::Low)),
        AutoplayStep::new(1100.0, move || control.move_to(Effort::Medium)),
        AutoplayStep::new(620.0, move || control.move_to(Effort::High)),
        AutoplayStep::new(620.0, move || control.move_to(Effort::Max)),
        AutoplayStep::new(1200.0, move || control.move_to(Effort::High)),
        AutoplayStep::new(1200.0, move || model_id.set(OPUS)),
        AutoplayStep::new(1500.0, move || model_id.set(START_MODEL)),
        AutoplayStep::new(500.0, hold),
    ];
    let options = AutoplayOptions::new().loop_after(2400.0).on_reset(move || {
        model_id.set(START_MODEL);
        effort.set(START_EFFORT);
    });
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    let picked_id = model_id();
    let picked_effort = effort();
    let model = model_in(MODELS, picked_id);
    let current = value_text_of(&model, picked_effort);
    let is_autoplaying = demo.is_autoplaying();
    let announcement = spoken_unless(is_autoplaying, &current).to_string();

    rsx! {
        div {
            class: "flex w-full max-w-[26rem] flex-col gap-3",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event: MountedEvent| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            EffortControl {
                models: MODELS,
                model_id: picked_id,
                on_model_change: change_model,
                effort: picked_effort,
                on_effort_change: change_effort,
                handle: control,
                class: CONTROL_CARD,
            }
            div { class: "flex flex-col gap-1.5",
                p { class: "text-muted-foreground px-1 text-xs", "In a composer" }
                div { class: COMPOSER,
                    Input {
                        aria_label: "Prompt",
                        placeholder: "Plan the Q4 data migration",
                        class: "min-w-0 flex-1 bg-transparent shadow-none ring-0 dark:bg-transparent",
                    }
                    EffortChip {
                        models: MODELS,
                        model_id: picked_id,
                        on_model_change: change_model,
                        effort: picked_effort,
                        on_effort_change: change_effort,
                    }
                }
            }
            LiveRegion { message: announcement }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

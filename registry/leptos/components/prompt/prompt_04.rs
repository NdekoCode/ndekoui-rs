use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusOptions, HtmlElement};
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::motion::{
    Glide, SpringOptions, Transition, TravelGroup, ValueVelocity, use_travel, use_travel_group,
};
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{hold, spoken_unless};
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::brand_tile::BrandTileSize;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::drawn_check::DrawnCheck;
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{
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
/// moved frame by frame by the settle until a newer glide or a grab stops
/// it.
#[derive(Clone, Copy)]
struct KnobShare {
    value: RwSignal<f64>,
    motion: StoredValue<ValueVelocity>,
    run: StoredValue<u64>,
}

impl KnobShare {
    fn new(value: f64) -> Self {
        let motion = ValueVelocity::new(value, now_ms());
        Self {
            value: RwSignal::new(value),
            motion: StoredValue::new(motion),
            run: StoredValue::new(0),
        }
    }

    fn get_untracked(&self) -> f64 {
        self.value.get_untracked()
    }

    fn set(&self, next: f64) {
        let now = now_ms();
        self.motion.update_value(|motion| motion.set(next, now));
        self.value.set(next);
    }

    /// In shares per second.
    fn velocity(&self) -> f64 {
        let now = now_ms();
        self.motion.with_value(|motion| motion.velocity(now))
    }

    fn stop(&self) {
        self.run.update_value(|run| *run += 1);
    }

    /// Sends the knob to `target` on the settle, starting at `velocity`.
    /// `landed` runs once it gets there, and never when a newer glide or a
    /// grab stops it first.
    fn glide_to(&self, target: f64, velocity: f64, landed: Box<dyn FnOnce()>) {
        self.stop();
        let from = self.get_untracked();
        let glide = Glide::new(&SETTLE, from, target, velocity);
        let run = self.run.get_value();
        let started_at = now_ms();
        play_frame(*self, glide, run, started_at, landed);
    }
}

/// Moves the share along the glide on the next frame, and asks for the one
/// after until the glide is over or another run has begun.
fn play_frame(
    share: KnobShare,
    glide: Glide,
    run: u64,
    started_at: f64,
    landed: Box<dyn FnOnce()>,
) {
    request_animation_frame(move || {
        let is_current = share.run.get_value() == run;
        if !is_current {
            return;
        }
        let elapsed = now_ms() - started_at;
        let sample = glide.sample(elapsed);
        share.set(sample.value);
        if sample.is_done {
            landed();
            return;
        }
        play_frame(share, glide, run, started_at, landed);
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

/// Keeps the pointer on the track while it drags, as `setPointerCapture`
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

/// The row of a model takes the focus once the page has drawn the choice.
fn focus_row(group: NodeRef<Div>, id: &'static str) {
    request_animation_frame(move || {
        let Some(group) = group.get_untracked() else {
            return;
        };
        let selector = format!("[data-model=\"{id}\"]");
        let Ok(Some(found)) = group.query_selector(&selector) else {
            return;
        };
        let Ok(row) = found.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = row.focus();
    });
}

/// Moves the knob from outside, for a demonstration: it glides to a stop,
/// held the way a finger holds it, and catches there.
#[derive(Clone, Copy)]
pub struct EffortHandle {
    glide: StoredValue<Option<Callback<Effort>>>,
}

impl EffortHandle {
    fn new() -> Self {
        Self {
            glide: StoredValue::new(None),
        }
    }

    fn move_to(&self, effort: Effort) {
        let Some(glide) = self.glide.get_value() else {
            return;
        };
        glide.run(effort);
    }
}

fn attach_handle(handle: Option<EffortHandle>, move_to: Callback<Effort>) {
    let Some(handle) = handle else {
        return;
    };
    handle.glide.set_value(Some(move_to));
}

/// The effort as a knob on a track with four stops: dragged, with the
/// settle carrying a flick on, past the ends on a rubber band, moved by the
/// arrow keys, or picked by the name of a stop. While a hand moves it, the
/// figures follow its live place.
#[component]
fn EffortTrack(
    #[prop(into)] value: Signal<Effort>,
    #[prop(into)] live_position: Signal<f64>,
    on_value_change: Callback<Effort>,
    on_live_change: Callback<Option<f64>>,
    #[prop(into)] value_text: Signal<String>,
    handle: Option<EffortHandle>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let index = Memo::new(move |_| index_of(value.get()));
    let start = index.get_untracked();
    let share = KnobShare::new(share_of_index(start));
    let is_grabbing = RwSignal::new(false);
    let is_lifted = RwSignal::new(false);
    let has_lifted = RwSignal::new(false);
    let track_ref = NodeRef::<Div>::new();
    let knob_ref = NodeRef::<Span>::new();
    let is_dragging = StoredValue::new(false);
    let is_interacting = StoredValue::new(false);
    let interaction = StoredValue::new(0_u64);
    let nearest_stop = Memo::new(move |_| nearest_index_of(live_position.get()));

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let latest = share.value.get();
        let is_live = is_interacting.get_value();
        if !is_live {
            return;
        }
        let position = latest * LAST_INDEX as f64;
        on_live_change.run(Some(quantize(position)));
    });
    Effect::new(move |_| {
        let current = index.get();
        let reduces_motion = should_reduce_motion.get();
        let is_busy = is_interacting.get_value();
        if is_busy {
            return;
        }
        let target = share_of_index(current);
        if reduces_motion {
            share.stop();
            share.set(target);
            return;
        }
        share.glide_to(target, 0.0, Box::new(|| {}));
    });

    let begin_interaction = move || {
        share.stop();
        is_interacting.set_value(true);
        interaction.update_value(|count| *count += 1);
    };
    let finish_interaction = move |token: u64| {
        let is_latest = interaction.get_value() == token;
        if !is_latest {
            return;
        }
        is_interacting.set_value(false);
        is_lifted.set(false);
        on_live_change.run(None);
    };
    let settle_to = move |target_index: usize, velocity: f64| {
        let token = interaction.get_value();
        let target = share_of_index(target_index);
        on_value_change.run(EFFORTS[target_index]);
        let reduces_motion = should_reduce_motion.get_untracked();
        if reduces_motion {
            share.set(target);
            finish_interaction(token);
            return;
        }
        let landed = Box::new(move || finish_interaction(token));
        share.glide_to(target, velocity, landed);
    };
    let start_drag = move |event: PointerEvent| {
        if event.button() != 0 {
            return;
        }
        capture_pointer(&event);
        begin_interaction();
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
        let position = projected * LAST_INDEX as f64;
        settle_to(nearest_index_of(position), velocity);
    };
    let move_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let current = index.get_untracked();
        let Some(target) = key_target_of(&key, current) else {
            return;
        };
        let bounded = bounded_index(target);
        let is_move = bounded != current;
        if !is_move {
            return;
        }
        event.prevent_default();
        begin_interaction();
        settle_to(bounded, 0.0);
    };
    let jump_to = move |stop_index: usize| {
        begin_interaction();
        settle_to(stop_index, 0.0);
    };
    let move_to = move |effort: Effort| {
        begin_interaction();
        is_lifted.set(true);
        has_lifted.set(true);
        settle_to(index_of(effort), 0.0);
    };
    attach_handle(handle, Callback::new(move_to));

    let knob_style = move || {
        let current = share.value.get();
        let is_grabbed = is_grabbing.get();
        let is_raised = is_lifted.get();
        let is_held = is_grabbed || is_raised;
        let reduces_motion = should_reduce_motion.get();
        let scale = held_scale_of(is_held, reduces_motion);
        let lift = lift_of(has_lifted.get(), scale);
        knob_style_of(current, lift)
    };
    let fill_style = move || fill_style_of(share.value.get());
    let track_class = move || track_class_of(is_grabbing.get());
    let dots = move || {
        (0..EFFORTS.len())
            .map(|stop_index| {
                view! {
                    <span aria-hidden="true" style=dot_style_of(stop_index) class=STOP_DOT></span>
                }
            })
            .collect_view()
    };
    let stops = move || {
        EFFORTS
            .into_iter()
            .enumerate()
            .map(|(stop_index, effort)| {
                let stop_class = move || stop_class_of(stop_index, nearest_stop.get());
                view! {
                    <button
                        type="button"
                        tabindex="-1"
                        on:click=move |_| jump_to(stop_index)
                        style=stop_left_of(stop_index)
                        class=stop_class
                    >
                        {effort.label()}
                    </button>
                }
            })
            .collect_view()
    };

    view! {
        <div class="flex flex-col gap-1.5">
            <div
                on:pointerdown=start_drag
                on:pointermove=move_drag
                on:pointerup=move |_| end_drag()
                on:pointercancel=move |_| end_drag()
                class=track_class
            >
                <div node_ref=track_ref class="@container relative h-full">
                    <span class="bg-foreground/[0.08] absolute inset-x-0 top-1/2 h-1.5 -translate-y-1/2 rounded-full"></span>
                    <span
                        aria-hidden="true"
                        style=fill_style
                        class="bg-primary/85 absolute inset-x-0 top-1/2 h-1.5 origin-left -translate-y-1/2 rounded-full"
                    ></span>
                    {dots}
                    <span
                        node_ref=knob_ref
                        role="slider"
                        tabindex="0"
                        aria-label="Effort"
                        aria-valuemin="0"
                        aria-valuemax=LAST_INDEX.to_string()
                        aria-valuenow=move || index.get().to_string()
                        aria-valuetext=value_text
                        on:keydown=move_from_keys
                        style=knob_style
                        class=KNOB
                    ></span>
                </div>
            </div>
            <div class="relative mx-3 h-4 text-xs">{stops}</div>
        </div>
    }
    .into_any()
}

/// The highlight under the picked row, gliding from the one picked before.
#[component]
fn Highlight(travel: TravelGroup, #[prop(into)] transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() aria-hidden="true" class=HIGHLIGHT></span> }.into_any()
}

/// The models as radio rows, each with the time and the cost of one answer
/// at the knob's place.
#[component]
fn ModelRows(
    models: &'static [EffortModel],
    #[prop(into)] model_id: Signal<&'static str>,
    on_model_change: Callback<&'static str>,
    #[prop(into)] position: Signal<f64>,
) -> impl IntoView {
    let group_ref = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let spring = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let highlight = use_travel_group();
    let has_rendered = StoredValue::new(false);
    Effect::new(move |_| has_rendered.set_value(true));
    let move_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let is_arrow = row_step_of(&key) != 0;
        let is_edge = is_edge_key(&key);
        let is_move = is_arrow || is_edge;
        if !is_move {
            return;
        }
        event.prevent_default();
        let picked_index = picked_index_of(models, model_id.get_untracked());
        let next_index = move_index_of(&key, picked_index, models.len());
        let next = models[next_index];
        on_model_change.run(next.id);
        focus_row(group_ref, next.id);
    };
    let rows = move || {
        models
            .iter()
            .copied()
            .map(|model| {
                let is_picked = Memo::new(move |_| model_id.get() == model.id);
                let seconds = Signal::derive(move || seconds_of(&model, position.get()));
                let cost = Signal::derive(move || cost_of(&model, position.get()));
                view! {
                    <button
                        type="button"
                        role="radio"
                        aria-checked=move || is_picked.get().to_string()
                        tabindex=move || tab_index_of(is_picked.get())
                        data-model=model.id
                        on:click=move |_| on_model_change.run(model.id)
                        on:keydown=move_from_keys
                        class=ROW
                    >
                        <Show when=move || is_picked.get()>
                            <Highlight travel=highlight transition=spring />
                        </Show>
                        <span class="relative flex min-w-0 items-center gap-2">
                            <LabTile lab=model.lab size=BrandTileSize::Sm />
                            <span class="truncate font-medium">{model.name}</span>
                            <Show when=move || is_picked.get()>
                                <DrawnCheck class="size-4" starts_at_rest=!has_rendered.get_value() />
                            </Show>
                        </span>
                        <span class="text-muted-foreground relative text-end text-xs">
                            <MotionNumber value=seconds format=seconds_format() suffix="s" />
                        </span>
                        <span class="relative text-end text-xs">
                            <MotionNumber value=cost format=cost_format() />
                        </span>
                    </button>
                }
            })
            .collect_view()
    };

    view! {
        <div class="flex flex-col gap-1">
            <div
                aria-hidden="true"
                class="text-muted-foreground grid grid-cols-[1fr_3.5rem_4rem] gap-2 px-2.5 text-[11px]"
            >
                <span>"Model"</span>
                <span class="text-end">"Time"</span>
                <span class="text-end">"Cost"</span>
            </div>
            <div node_ref=group_ref role="radiogroup" aria-label="Model" class="flex flex-col">
                {rows}
            </div>
        </div>
    }
    .into_any()
}

/// A model and how hard it thinks, with the time and the cost of one
/// answer for each model at the chosen effort.
#[component]
pub fn EffortControl(
    models: &'static [EffortModel],
    #[prop(into)] model_id: Signal<&'static str>,
    on_model_change: Callback<&'static str>,
    #[prop(into)] effort: Signal<Effort>,
    on_effort_change: Callback<Effort>,
    /// Moves the knob from outside, for a demonstration.
    #[prop(optional)]
    handle: Option<EffortHandle>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let live_position = RwSignal::new(None::<f64>);
    let position = Signal::derive(move || position_of(live_position.get(), effort.get()));
    let nearest = Memo::new(move |_| nearest_index_of(position.get()));
    let nearest_label = Signal::derive(move || EFFORTS[nearest.get()].label().to_string());
    let nearest_value = Signal::derive(move || nearest.get() as f64);
    let value_text = Signal::derive(move || {
        let model = model_in(models, model_id.get());
        value_text_of(&model, effort.get())
    });
    // The figures roll in twentieths of a stop: a frame that stays in the
    // same twentieth changes nothing.
    let change_live = Callback::new(move |next: Option<f64>| {
        let is_same = live_position.get_untracked() == next;
        if is_same {
            return;
        }
        live_position.set(next);
    });
    let control_class = cn(&["flex flex-col gap-4", class]);

    view! {
        <div class=control_class>
            <div class="flex flex-col gap-2">
                <div class="flex items-baseline justify-between gap-3">
                    <p class="text-sm font-medium">"Effort"</p>
                    <p class="text-muted-foreground text-xs">
                        <WordRoll text=nearest_label labels=effort_labels() value=nearest_value />
                    </p>
                </div>
                <EffortTrack
                    value=effort
                    live_position=position
                    on_value_change=on_effort_change
                    on_live_change=change_live
                    value_text=value_text
                    handle=handle
                />
            </div>
            <ModelRows
                models=models
                model_id=model_id
                on_model_change=on_model_change
                position=position
            />
            <p class="text-muted-foreground text-[11px]">
                "Time and cost per answer are illustrative"
            </p>
        </div>
    }
    .into_any()
}

/// The model and the effort as a chip in a composer, opening the whole
/// control above it.
#[component]
fn EffortChip(
    models: &'static [EffortModel],
    #[prop(into)] model_id: Signal<&'static str>,
    on_model_change: Callback<&'static str>,
    #[prop(into)] effort: Signal<Effort>,
    on_effort_change: Callback<Effort>,
) -> impl IntoView {
    let model = Memo::new(move |_| model_in(models, model_id.get()));
    let label = Signal::derive(move || chip_label_of(&model.get(), effort.get()));
    let trigger_label = move || format!("Model and effort: {}", label.get());
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let trigger_class = cn(&[&trigger_look, "gap-1.5 ps-1.5 pe-2"]);
    let lab_tile = move || {
        let lab = model.get().lab;
        view! { <LabTile lab=lab size=BrandTileSize::Sm /> }
    };

    view! {
        <Popover>
            <PopoverTrigger class=trigger_class attr:aria-label=trigger_label>
                {lab_tile}
                <WordRoll text=label />
                <ChevronDownIcon class="text-muted-foreground size-3.5" />
            </PopoverTrigger>
            <PopoverContent
                side=Side::Top
                align=Align::End
                class="w-[22rem] max-w-[calc(100vw-2rem)] p-4"
            >
                <PopoverTitle class="sr-only">"Model and effort"</PopoverTitle>
                <EffortControl
                    models=models
                    model_id=model_id
                    on_model_change=on_model_change
                    effort=effort
                    on_effort_change=on_effort_change
                />
            </PopoverContent>
        </Popover>
    }
    .into_any()
}

/// A model picker with an effort knob: the time and the cost of an answer
/// roll with the knob, and the same control opens from a chip in a
/// composer.
#[component]
pub fn Prompt04() -> impl IntoView {
    let model_id = RwSignal::new(START_MODEL);
    let effort = RwSignal::new(START_EFFORT);
    let control = EffortHandle::new();
    let change_model = Callback::new(move |id: &'static str| model_id.set(id));
    let change_effort = Callback::new(move |next: Effort| effort.set(next));
    let reset_demo = move || {
        model_id.set(START_MODEL);
        effort.set(START_EFFORT);
    };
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
    let options = AutoplayOptions::new()
        .loop_after(2400.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let announcement = Signal::derive(move || {
        let model = model_in(MODELS, model_id.get());
        let current = value_text_of(&model, effort.get());
        let is_autoplaying = demo.is_autoplaying.get();
        spoken_unless(is_autoplaying, &current).to_string()
    });

    view! {
        <div node_ref=demo.node_ref class="flex w-full max-w-[26rem] flex-col gap-3">
            <EffortControl
                models=MODELS
                model_id=model_id
                on_model_change=change_model
                effort=effort
                on_effort_change=change_effort
                handle=control
                class=CONTROL_CARD
            />
            <div class="flex flex-col gap-1.5">
                <p class="text-muted-foreground px-1 text-xs">"In a composer"</p>
                <div class=COMPOSER>
                    <Input
                        attr:aria-label="Prompt"
                        attr:placeholder="Plan the Q4 data migration"
                        class="min-w-0 flex-1 bg-transparent shadow-none ring-0 dark:bg-transparent"
                    />
                    <EffortChip
                        models=MODELS
                        model_id=model_id
                        on_model_change=change_model
                        effort=effort
                        on_effort_change=change_effort
                    />
                </div>
            </div>
            <LiveRegion message=announcement />
        </div>
    }
}

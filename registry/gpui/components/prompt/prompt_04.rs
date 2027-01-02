use std::collections::HashMap;

use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::{
    Glide, SpringOptions, Transition, TravelGroup, ValueVelocity, use_travel, use_travel_group,
};
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::pointer_area::{PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{Frames, now_ms};
use ndekoui_gpui::{control, html, page};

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

use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffortModel {
    pub id: &'static str,
    pub name: &'static str,
    pub lab: LabId,
    pub seconds: (f64, f64),
    pub cost: (f64, f64),
}

const EFFORTS: [Effort; 4] = [Effort::Low, Effort::Medium, Effort::High, Effort::Max];

const LAST_INDEX: usize = EFFORTS.len() - 1;

const LIVE_STEPS_PER_STOP: f64 = 20.0;

const PROJECTION_S: f64 = 0.16;

const EDGE_RESISTANCE: f64 = 0.18;

const SETTLE: Transition = Transition::Spring(SpringOptions::physical(420.0, 34.0, 1.0));

const HELD_SCALE: f64 = 1.15;

const LIFT_MS: u64 = 120;

const LIFT_CURVE: Curve = Curve::Bezier(0.0, 0.0, 0.58, 1.0);

fn knob_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .absolute()
        .top_1_2()
        .left_0()
        .mt_neg_2p5()
        .ml_neg_2p5()
        .size_5()
        .rounded_full()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.18)).blur_radius(px(3.0))])
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
        .dark(|look| look.bg(theme().foreground.opacity(0.9)))
}

fn stop_dot_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.2))
        .absolute()
        .top_1_2()
        .size_1p5()
        .translate(relative(-0.5), relative(-0.5))
        .rounded_full()
}

fn stop_label_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .cursor_pointer()
        .whitespace_nowrap()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .active(|look| look.scale(0.97))
}

fn row_look() -> Look {
    Look::new()
        .relative()
        .grid()
        .h_10()
        .cursor_pointer()
        .grid_columns(&[Track::Fr(1.0), Track::Rem(3.5), Track::Rem(4.0)])
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_2p5()
        .text_left()
        .text_size(px(13.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn highlight_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .absolute()
        .inset_0()
        .rounded(theme().radius_lg)
        .dark(|look| look.bg(theme().foreground.opacity(0.07)))
}

fn control_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn composer_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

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

fn dot_style_of(index: usize) -> Look {
    let share = share_of_index(index);
    Look::new().left(relative(share as f32))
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

fn stop_tone_of(is_current: bool) -> Look {
    if is_current {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
}

fn stop_align_of(index: usize) -> Look {
    if index == 0 {
        return Look::new().left_0().text_left();
    }
    if index == LAST_INDEX {
        return Look::new().right_0().text_right();
    }
    Look::new().translate_x(relative(-0.5)).text_center()
}

fn stop_left_of(index: usize) -> Option<Look> {
    let is_first = index == 0;
    let is_last = index == LAST_INDEX;
    let is_edge = is_first || is_last;
    if is_edge {
        return None;
    }
    let style = dot_style_of(index);
    Some(style)
}

fn stop_look_of(index: usize, nearest: usize) -> Look {
    let align = stop_align_of(index);
    let tone = stop_tone_of(index == nearest);
    cn([stop_label_look(), align, tone])
}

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

fn cursor_of(is_grabbing: bool) -> Look {
    if is_grabbing {
        return Look::new().cursor_grabbing();
    }
    Look::new().cursor_grab()
}

fn track_look_of(is_grabbing: bool) -> Look {
    let cursor = cursor_of(is_grabbing);
    cn([Look::new().relative().h_9().px_3().select_none(), cursor])
}

fn held_scale_of(is_held: bool, should_reduce_motion: bool) -> f64 {
    let can_scale = is_held && !should_reduce_motion;
    if can_scale {
        return HELD_SCALE;
    }
    1.0
}

fn lift_of(has_lifted: bool, scale: f64) -> Option<f64> {
    if !has_lifted {
        return None;
    }
    Some(scale)
}

fn knob_style_of(share: f64, lift: Option<f64>) -> Look {
    let percent = (share * 100.0) as f32;
    // The place is not part of what glides: only the lift is.
    let placed = Look::new().using(move |look, vars| look.left(vars.cqw(percent)));
    let Some(scale) = lift else {
        return placed;
    };
    let lifted = Look::new().scale(scale as f32);
    cn([placed, lifted.transition(Moves::MOVE, LIFT_MS, LIFT_CURVE)])
}

fn fill_style_of(share: f64) -> Look {
    let filled = clamped_share(share);
    Look::new().scale_x(filled as f32)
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

fn tab_index_of(is_picked: bool) -> i32 {
    if is_picked {
        return 0;
    }
    -1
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

fn position_of(live: Option<f64>, effort: Effort) -> f64 {
    let resting = index_of(effort) as f64;
    live.unwrap_or(resting)
}

#[derive(Clone, Copy)]
struct KnobShare {
    value: Signal<f64>,
    motion: CopyValue<ValueVelocity>,
    settling: Signal<Option<Task>>,
}

impl KnobShare {
    fn current(&self) -> f64 {
        let value = self.value;
        value()
    }

    fn peek(&self) -> f64 {
        *self.value.peek()
    }

    fn set(&self, next: f64) {
        let now = now_ms();
        let motion = self.motion;
        motion.with_mut(|motion| motion.set(next, now));
        let value = self.value;
        value.set(next);
    }

    fn velocity(&self) -> f64 {
        let now = now_ms();
        self.motion.peek().velocity(now)
    }

    fn stop(&self) {
        let settling = self.settling;
        let running = std::mem::take(&mut *settling.write());
        let Some(running) = running else {
            return;
        };
        running.cancel();
    }

    fn glide_to(&self, target: f64, velocity: f64, landed: Box<dyn FnOnce()>) {
        self.stop();
        let from = self.peek();
        let glide = Glide::new(&SETTLE, from, target, velocity);
        let task = spawn(settle(*self, glide, landed));
        let settling = self.settling;
        settling.set(Some(task));
    }
}

#[track_caller]
fn use_knob_share(window: &mut Window, cx: &mut App, initial: f64) -> KnobShare {
    let value = use_signal(window, cx, || initial);
    let motion = use_hook(window, cx, || {
        CopyValue::new(ValueVelocity::new(initial, now_ms()))
    });
    let settling = use_signal(window, cx, || None::<Task>);
    KnobShare {
        value,
        motion,
        settling,
    }
}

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

#[derive(Clone, Copy, PartialEq)]
struct TrackBox {
    left: f64,
    width: f64,
}

async fn track_box_of(track: Option<FocusHandle>) -> Option<TrackBox> {
    let track = track?;
    let rect = page::rect_of(&track).ok()?;
    let found = TrackBox {
        left: rect.origin.x,
        width: rect.size.width,
    };
    Some(found)
}

fn share_at(track: TrackBox, client_x: f64) -> f64 {
    let offset = client_x - track.left;
    let raw = offset / track.width;
    rubber_band(raw)
}

fn focus(target: Option<FocusHandle>) {
    let Some(target) = target else {
        return;
    };
    spawn(async move {
        control::focus(&target);
    });
}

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

#[track_caller]
fn use_effort_handle(window: &mut Window, cx: &mut App) -> EffortHandle {
    let glide = use_hook(window, cx, || CopyValue::new(None));
    EffortHandle { glide }
}

fn attach_handle(handle: Option<EffortHandle>, move_to: Callback<Effort>) {
    let Some(handle) = handle else {
        return;
    };
    let glide = handle.glide;
    glide.set(Some(move_to));
}

struct EffortTrack {
    key: Key,
    value: Effort,
    live_position: f64,
    on_value_change: Callback<Effort>,
    on_live_change: Callback<Option<f64>>,
    value_text: String,
    handle: Option<EffortHandle>,
}

component!(EffortTrack);

impl EffortTrack {
    #[track_caller]
    pub fn new(value: Effort) -> Self {
        Self {
            key: Key::here(),
            value,
            live_position: 0.0,
            on_value_change: Callback::new(|_| {}),
            on_live_change: Callback::new(|_| {}),
            value_text: String::new(),
            handle: None,
        }
    }

    pub fn live_position(mut self, live_position: f64) -> Self {
        self.live_position = live_position;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(Effort) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn on_live_change(mut self, on_live_change: impl Fn(Option<f64>) + 'static) -> Self {
        self.on_live_change = Callback::new(on_live_change);
        self
    }

    pub fn value_text(mut self, value_text: impl Into<String>) -> Self {
        self.value_text = value_text.into();
        self
    }

    pub fn handle(mut self, handle: EffortHandle) -> Self {
        self.handle = Some(handle);
        self
    }
}

impl RenderOnce for EffortTrack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            live_position,
            on_value_change,
            on_live_change,
            value_text,
            handle,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let index = index_of(value);
        let share = use_knob_share(window, cx, share_of_index(index));
        let is_grabbing = use_signal(window, cx, || false);
        let is_lifted = use_signal(window, cx, || false);
        let has_lifted = use_signal(window, cx, || false);
        let track = use_signal(window, cx, || None::<FocusHandle>);
        let knob = use_signal(window, cx, || None::<FocusHandle>);
        let track_box = use_signal(window, cx, || None::<TrackBox>);
        let is_dragging = use_hook(window, cx, || CopyValue::new(false));
        let is_interacting = use_hook(window, cx, || CopyValue::new(false));
        let interaction = use_hook(window, cx, || CopyValue::new(0_u64));
        let reduces_motion = should_reduce_motion();
        let nearest_stop = nearest_index_of(live_position);

        use_effect(window, cx, {
            let is_interacting = is_interacting.clone();
            let on_live_change = on_live_change.clone();
            let share = share.clone();
            move || {
                let latest = share.current();
                let is_live = *is_interacting.peek();
                if !is_live {
                    return;
                }
                let position = latest * LAST_INDEX as f64;
                on_live_change.call(Some(quantize(position)));
            }
        });
        use_reactive_effect(window, cx, (index, reduces_motion), {
            let is_interacting = is_interacting.clone();
            let share = share.clone();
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
            }
        });

        let begin_interaction = use_callback(window, cx, {
            let interaction = interaction.clone();
            let is_interacting = is_interacting.clone();
            let share = share.clone();
            move |()| {
                share.stop();
                is_interacting.set(true);
                interaction.with_mut(|count| *count += 1);
            }
        });
        let finish_interaction = use_callback(window, cx, {
            let interaction = interaction.clone();
            let is_lifted = is_lifted.clone();
            move |token: u64| {
                let is_latest = *interaction.peek() == token;
                if !is_latest {
                    return;
                }
                is_interacting.set(false);
                is_lifted.set(false);
                on_live_change.call(None);
            }
        });
        let settle_to = use_callback(window, cx, {
            let reduces_motion = reduces_motion.clone();
            let share = share.clone();
            move |(target_index, velocity): (usize, f64)| {
                let token = *interaction.peek();
                let target = share_of_index(target_index);
                on_value_change.call(EFFORTS[target_index]);
                if reduces_motion {
                    share.set(target);
                    finish_interaction.call(token);
                    return;
                }
                let landed = Box::new({
                    let finish_interaction = finish_interaction.clone();
                    move || finish_interaction.call(token)
                });
                share.glide_to(target, velocity, landed);
            }
        });
        let area = use_pointer_area(window, cx);
        let start_drag = {
            let begin_interaction = begin_interaction.clone();
            let has_lifted = has_lifted.clone();
            let is_dragging = is_dragging.clone();
            let is_grabbing = is_grabbing.clone();
            let knob = knob.clone();
            let share = share.clone();
            let track = track.clone();
            let track_box = track_box.clone();
            move |client_x: f64| {
                begin_interaction.call(());
                is_dragging.set(true);
                is_grabbing.set(true);
                has_lifted.set(true);
                let knob_data = knob.peek().clone();
                focus(knob_data);
                let mounted = track.peek().clone();
                spawn({
                    let is_dragging = is_dragging.clone();
                    let share = share.clone();
                    let track_box = track_box.clone();
                    async move {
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
                    }
                });
            }
        };
        let move_drag = {
            let is_dragging = is_dragging.clone();
            let share = share.clone();
            move |client_x: f64| {
                let is_dragged = *is_dragging.peek();
                if !is_dragged {
                    return;
                }
                let Some(found) = *track_box.peek() else {
                    return;
                };
                let next = share_at(found, client_x);
                share.set(next);
            }
        };
        let end_drag = {
            let is_grabbing = is_grabbing.clone();
            let settle_to = settle_to.clone();
            let share = share.clone();
            move || {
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
            }
        };
        let move_from_keys = {
            let begin_interaction = begin_interaction.clone();
            let index = index.clone();
            let settle_to = settle_to.clone();
            move |event: KeyDownEvent| {
                let pressed = html::key_of(&event);
                let key = pressed.to_string();
                let Some(target) = key_target_of(&key, index) else {
                    return;
                };
                let bounded = bounded_index(target);
                let is_move = bounded != index;
                if !is_move {
                    return;
                }
                prevent_default();
                begin_interaction.call(());
                settle_to.call((bounded, 0.0));
            }
        };
        let jump_to = {
            let begin_interaction = begin_interaction.clone();
            let settle_to = settle_to.clone();
            move |stop_index: usize| {
                begin_interaction.call(());
                settle_to.call((stop_index, 0.0));
            }
        };
        let move_to = use_callback(window, cx, {
            let has_lifted = has_lifted.clone();
            let is_lifted = is_lifted.clone();
            move |effort: Effort| {
                begin_interaction.call(());
                is_lifted.set(true);
                has_lifted.set(true);
                settle_to.call((index_of(effort), 0.0));
            }
        });
        attach_handle(handle, move_to);

        let current_share = share.current();
        let is_held = is_grabbing() || is_lifted();
        let scale = held_scale_of(is_held, reduces_motion);
        let lift = lift_of(has_lifted(), scale);
        let knob_style = knob_style_of(current_share, lift);
        let fill_style = fill_style_of(current_share);
        let track_look = track_look_of(is_grabbing());
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                html::tag()
                    .look(track_look)
                    .child(area.layer(move |step, spot| {
                        let client_x = f64::from(spot.position.x);
                        match step {
                            PointerStep::Press => start_drag(client_x),
                            PointerStep::Drag => move_drag(client_x),
                            PointerStep::Release => end_drag(),
                            PointerStep::Hover | PointerStep::Leave => {}
                        }
                    }))
                    .child(
                        html::tag()
                            .look(Look::new().container().relative().h_full())
                            .on_mounted(move |event: FocusHandle| track.set(Some(event)))
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.08))
                                        .absolute()
                                        .left_0()
                                        .right_0()
                                        .top_1_2()
                                        .h_1p5()
                                        .translate_y(relative(-0.5))
                                        .rounded_full(),
                                ),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        fill_style,
                                        Look::new()
                                            .bg(theme().primary.opacity(0.85))
                                            .absolute()
                                            .left_0()
                                            .right_0()
                                            .top_1_2()
                                            .h_1p5()
                                            .origin(0.0, 0.5)
                                            .translate_y(relative(-0.5))
                                            .rounded_full(),
                                    ]))
                                    .data("aria-hidden", true),
                            )
                            .children((0..EFFORTS.len()).map(|stop_index| {
                                div()
                                    .id(stop_index)
                                    .look(cn([dot_style_of(stop_index), stop_dot_look()]))
                                    .data("aria-hidden", true)
                            }))
                            .child(
                                html::tag()
                                    .look(cn([knob_look(), knob_style]))
                                    .role(Role::Slider)
                                    .tabindex(0)
                                    .aria_label("Effort")
                                    .aria_min_numeric_value(0f64)
                                    .aria_max_numeric_value((LAST_INDEX) as f64)
                                    .aria_numeric_value((index) as f64)
                                    .aria_value(value_text)
                                    .on_key_down(move_from_keys)
                                    .on_mounted(move |event: FocusHandle| knob.set(Some(event))),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .mx_3()
                            .h_4()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .children(EFFORTS.into_iter().enumerate().map(|(stop_index, effort)| {
                        html::button()
                            .key(stop_index)
                            .look(cn([
                                stop_left_of(stop_index).unwrap_or_default(),
                                stop_look_of(stop_index, nearest_stop),
                            ]))
                            .tabindex(-1)
                            .on_click({
                                let jump_to = jump_to.clone();
                                move |_| jump_to(stop_index)
                            })
                            .child(effort.label())
                    })),
            )
    }
}

struct Highlight {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Highlight);

impl Highlight {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Highlight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div()
            .look(highlight_look())
            .data("aria-hidden", true)
            .carried(mark)
    }
}

struct ModelRows {
    key: Key,
    models: &'static [EffortModel],
    model_id: &'static str,
    on_model_change: Callback<&'static str>,
    position: f64,
}

component!(ModelRows);

impl ModelRows {
    #[track_caller]
    pub fn new(models: &'static [EffortModel]) -> Self {
        Self {
            key: Key::here(),
            models,
            model_id: "",
            on_model_change: Callback::new(|_| {}),
            position: 0.0,
        }
    }

    pub fn model_id(mut self, model_id: &'static str) -> Self {
        self.model_id = model_id;
        self
    }

    pub fn on_model_change(mut self, on_model_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_model_change = Callback::new(on_model_change);
        self
    }

    pub fn position(mut self, position: f64) -> Self {
        self.position = position;
        self
    }
}

impl RenderOnce for ModelRows {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            models,
            model_id,
            on_model_change,
            position,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let spring = spring_of(should_reduce_motion());
        let highlight = use_travel_group(window, cx);
        let has_rendered = use_hook(window, cx, || CopyValue::new(false));
        use_effect(window, cx, {
            let has_rendered = has_rendered.clone();
            move || has_rendered.set(true)
        });
        let starts_at_rest = !has_rendered.cloned();
        let row_buttons = use_hook(window, cx, || {
            CopyValue::new(HashMap::<&'static str, FocusHandle>::new())
        });
        let register = use_callback(window, cx, {
            let row_buttons = row_buttons.clone();
            move |(id, button): (&'static str, FocusHandle)| {
                row_buttons.with_mut(|all| {
                    all.insert(id, button);
                });
            }
        });
        let move_from_keys = {
            let model_id = model_id;
            let models = models;
            let on_model_change = on_model_change.clone();
            move |event: KeyDownEvent| {
                let pressed = html::key_of(&event);
                let key = pressed.to_string();
                let is_arrow = row_step_of(&key) != 0;
                let is_edge = is_edge_key(&key);
                let is_move = is_arrow || is_edge;
                if !is_move {
                    return;
                }
                prevent_default();
                let picked_index = picked_index_of(models, model_id);
                let next_index = move_index_of(&key, picked_index, models.len());
                let next = models[next_index];
                on_model_change.call(next.id);
                let button = row_buttons.peek().get(next.id).cloned();
                focus(button);
            }
        };
        let mut rows = Vec::new();
        for model in models.iter().copied() {
            let is_picked = model.id == model_id;
            let seconds = seconds_of(&model, position);
            let cost = cost_of(&model, position);
            let row = html::button()
                .key(model.id)
                .look(row_look())
                .role(Role::RadioButton)
                .aria_checked(is_picked)
                .tabindex(tab_index_of(is_picked))
                .on_click({
                    let model = model.clone();
                    let on_model_change = on_model_change.clone();
                    move |_| on_model_change.call(model.id)
                })
                .on_key_down(move_from_keys.clone())
                .on_mounted({
                    let model = model.clone();
                    let register = register.clone();
                    move |event: FocusHandle| register.call((model.id, event))
                })
                .when(is_picked, |parent| {
                    parent.child(Highlight::new(highlight, spring))
                })
                .child(
                    div()
                        .look(
                            Look::new()
                                .relative()
                                .flex()
                                .min_w_0()
                                .items_center()
                                .gap_2(),
                        )
                        .child(LabTile::new(model.lab).size(BrandTileSize::Sm))
                        .child(
                            div()
                                .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                                .child(model.name),
                        )
                        .when(is_picked, |parent| {
                            parent.child(
                                DrawnCheck::new()
                                    .look(Look::new().size_4())
                                    .starts_at_rest(starts_at_rest),
                            )
                        }),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .relative()
                                .text_right()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(
                            MotionNumber::new()
                                .value(seconds)
                                .format(seconds_format())
                                .suffix("s"),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .relative()
                                .text_right()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(MotionNumber::new().value(cost).format(cost_format())),
                )
                .into_any_element();
            rows.push(row);
        }
        div()
            .look(Look::new().flex().flex_col().gap_1())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .grid()
                            .grid_columns(&[Track::Fr(1.0), Track::Rem(3.5), Track::Rem(4.0)])
                            .gap_2()
                            .px_2p5()
                            .text_size(px(11.0)),
                    )
                    .data("aria-hidden", true)
                    .child(div().child("Model"))
                    .child(div().look(Look::new().text_right()).child("Time"))
                    .child(div().look(Look::new().text_right()).child("Cost")),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::RadioGroup)
                    .aria_label("Model")
                    .children(rows.into_iter()),
            )
    }
}

pub struct EffortControl {
    key: Key,
    models: &'static [EffortModel],
    model_id: &'static str,
    on_model_change: Callback<&'static str>,
    effort: Effort,
    on_effort_change: Callback<Effort>,
    handle: Option<EffortHandle>,
    look: Look,
}

component!(EffortControl);

#[allow(dead_code)]
impl EffortControl {
    #[track_caller]
    pub fn new(models: &'static [EffortModel], effort: Effort) -> Self {
        Self {
            key: Key::here(),
            models,
            model_id: "",
            on_model_change: Callback::new(|_| {}),
            effort,
            on_effort_change: Callback::new(|_| {}),
            handle: None,
            look: Look::new(),
        }
    }

    pub fn model_id(mut self, model_id: &'static str) -> Self {
        self.model_id = model_id;
        self
    }

    pub fn on_model_change(mut self, on_model_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_model_change = Callback::new(on_model_change);
        self
    }

    pub fn on_effort_change(mut self, on_effort_change: impl Fn(Effort) + 'static) -> Self {
        self.on_effort_change = Callback::new(on_effort_change);
        self
    }

    pub fn handle(mut self, handle: EffortHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for EffortControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            models,
            model_id,
            on_model_change,
            effort,
            on_effort_change,
            handle,
            look,
            ..
        } = self;

        let live_position = use_signal(window, cx, || None::<f64>);
        let position = position_of(live_position(), effort);
        let nearest = nearest_index_of(position);
        let nearest_label = EFFORTS[nearest].label();
        let nearest_value = nearest as f64;
        let model = model_in(models, model_id);
        let value_text = value_text_of(&model, effort);
        let change_live = use_callback(window, cx, move |next: Option<f64>| {
            let is_same = *live_position.peek() == next;
            if is_same {
                return;
            }
            live_position.set(next);
        });
        let control_look = cn([Look::new().flex().flex_col().gap_4(), look]);
        div()
            .look(control_look)
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Effort"),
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
                                        WordRoll::new()
                                            .text(nearest_label)
                                            .labels(effort_labels())
                                            .value(nearest_value),
                                    ),
                            ),
                    )
                    .child(
                        EffortTrack::new(effort)
                            .live_position(position)
                            .on_value_change(move |event| on_effort_change.call(event))
                            .on_live_change(move |event| change_live.call(event))
                            .value_text(value_text)
                            .when_some(handle, |parent, handle| parent.handle(handle)),
                    ),
            )
            .child(
                ModelRows::new(models)
                    .model_id(model_id)
                    .on_model_change(move |event| on_model_change.call(event))
                    .position(position),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(11.0)),
                    )
                    .child("Time and cost per answer are illustrative"),
            )
    }
}

struct EffortChip {
    key: Key,
    models: &'static [EffortModel],
    model_id: &'static str,
    on_model_change: Callback<&'static str>,
    effort: Effort,
    on_effort_change: Callback<Effort>,
}

component!(EffortChip);

impl EffortChip {
    #[track_caller]
    pub fn new(models: &'static [EffortModel], effort: Effort) -> Self {
        Self {
            key: Key::here(),
            models,
            model_id: "",
            on_model_change: Callback::new(|_| {}),
            effort,
            on_effort_change: Callback::new(|_| {}),
        }
    }

    pub fn model_id(mut self, model_id: &'static str) -> Self {
        self.model_id = model_id;
        self
    }

    pub fn on_model_change(mut self, on_model_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_model_change = Callback::new(on_model_change);
        self
    }

    pub fn on_effort_change(mut self, on_effort_change: impl Fn(Effort) + 'static) -> Self {
        self.on_effort_change = Callback::new(on_effort_change);
        self
    }
}

impl RenderOnce for EffortChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            models,
            model_id,
            on_model_change,
            effort,
            on_effort_change,
            ..
        } = self;

        let model = model_in(models, model_id);
        let label = chip_label_of(&model, effort);
        let trigger_label = format!("Model and effort: {label}");
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
        let trigger_look = cn([trigger_look, Look::new().gap_1p5().pl_1p5().pr_2()]);
        Popover::new()
            .child(
                PopoverTrigger::new()
                    .look(trigger_look)
                    .aria_label(trigger_label)
                    .child(LabTile::new(model.lab).size(BrandTileSize::Sm))
                    .child(WordRoll::new().text(label))
                    .child(
                        ChevronDownIcon::new()
                            .look(Look::new().text_color(theme().muted_foreground).size_3p5()),
                    ),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w(rems(22.0)).max_w(vw(100.0) + px(-32.0)).p_4())
                    .side(Side::Top)
                    .align(Align::End)
                    .child(
                        PopoverTitle::new()
                            .look(Look::new().sr_only())
                            .child("Model and effort"),
                    )
                    .child(
                        EffortControl::new(models, effort)
                            .model_id(model_id)
                            .on_model_change(move |event| on_model_change.call(event))
                            .on_effort_change(move |event| on_effort_change.call(event)),
                    ),
            )
    }
}

pub struct Prompt04 {
    key: Key,
}

component!(Prompt04);
ndekoui_gpui::default_new!(Prompt04);

#[allow(dead_code)]
impl Prompt04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model_id = use_signal(window, cx, || START_MODEL);
        let effort = use_signal(window, cx, || START_EFFORT);
        let control = use_effort_handle(window, cx);
        let change_model = use_callback(window, cx, {
            let model_id = model_id.clone();
            move |id: &'static str| model_id.set(id)
        });
        let change_effort = use_callback(window, cx, {
            let effort = effort.clone();
            move |next: Effort| effort.set(next)
        });
        let steps = vec![
            AutoplayStep::new(1500.0, {
                let control = control.clone();
                move || control.move_to(Effort::Medium)
            }),
            AutoplayStep::new(620.0, {
                let control = control.clone();
                move || control.move_to(Effort::Low)
            }),
            AutoplayStep::new(1100.0, {
                let control = control.clone();
                move || control.move_to(Effort::Medium)
            }),
            AutoplayStep::new(620.0, {
                let control = control.clone();
                move || control.move_to(Effort::High)
            }),
            AutoplayStep::new(620.0, {
                let control = control.clone();
                move || control.move_to(Effort::Max)
            }),
            AutoplayStep::new(1200.0, {
                let control = control.clone();
                move || control.move_to(Effort::High)
            }),
            AutoplayStep::new(1200.0, {
                let model_id = model_id.clone();
                move || model_id.set(OPUS)
            }),
            AutoplayStep::new(1500.0, {
                let model_id = model_id.clone();
                move || model_id.set(START_MODEL)
            }),
            AutoplayStep::new(500.0, hold),
        ];
        let options = AutoplayOptions::new().loop_after(2400.0).on_reset({
            let effort = effort.clone();
            let model_id = model_id.clone();
            move || {
                model_id.set(START_MODEL);
                effort.set(START_EFFORT);
            }
        });
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let picked_id = model_id();
        let picked_effort = effort();
        let model = model_in(MODELS, picked_id);
        let current = value_text_of(&model, picked_effort);
        let is_autoplaying = demo.is_autoplaying();
        let announcement = spoken_unless(is_autoplaying, &current).to_string();

        div()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(26.0))
                    .flex_col()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                EffortControl::new(MODELS, picked_effort)
                    .look(control_card_look())
                    .model_id(picked_id)
                    .on_model_change({
                        let change_model = change_model.clone();
                        move |event| change_model.call(event)
                    })
                    .on_effort_change({
                        let change_effort = change_effort.clone();
                        move |event| change_effort.call(event)
                    })
                    .handle(control),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("In a composer"),
                    )
                    .child(
                        div()
                            .look(composer_look())
                            .child(
                                Input::new()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .bg(transparent_black())
                                            .shadow_none()
                                            .ring_width(px(0.0))
                                            .dark(|look| look.bg(transparent_black())),
                                    )
                                    .aria_label("Prompt")
                                    .placeholder("Plan the Q4 data migration"),
                            )
                            .child(
                                EffortChip::new(MODELS, picked_effort)
                                    .model_id(picked_id)
                                    .on_model_change(move |event| change_model.call(event))
                                    .on_effort_change(move |event| change_effort.call(event)),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(announcement))
            .child(demo.probe())
            .child(kept.probe())
    }
}

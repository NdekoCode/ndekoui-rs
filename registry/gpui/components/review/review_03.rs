use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::CircleAlertIcon;
use ndekoui_gpui::motion::{Spring, SpringOptions};
use ndekoui_gpui::pointer_area::{PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{Frames, now_ms};
use ndekoui_gpui::{control, html, page};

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

#[derive(Clone, Copy, Debug, PartialEq)]
struct ToolRule {
    id: &'static str,
    label: &'static str,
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

const CATCH: SpringOptions = SpringOptions::physical(420.0, 34.0, 1.0);

const PROJECTION_S: f64 = 0.16;

const EDGE_RESISTANCE: f64 = 0.18;

const HELD_MS: u64 = 420;

const HELD_SCALE: f64 = 1.15;

const LIFT_MS: u64 = 120;

const LIFT_CURVE: Curve = Curve::Bezier(0.0, 0.0, 0.58, 1.0);

const VELOCITY_WINDOW_MS: f64 = 30.0;

const START_LEVEL: AutonomyLevel = AutonomyLevel::Risky;

fn stop_label_of(level: AutonomyLevel) -> &'static str {
    match level {
        AutonomyLevel::Ask => "Ask every time",
        AutonomyLevel::Risky => "Ask when risky",
        AutonomyLevel::Auto => "Act on its own",
    }
}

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

fn dot_style_of(index: usize) -> Look {
    let percent = percent_of_index(index);
    Look::new().left(relative(percent as f32 / 100.0))
}

fn cursor_of(is_grabbing: bool) -> Look {
    if is_grabbing {
        return Look::new().cursor_grabbing();
    }
    Look::new().cursor_grab()
}

fn dial_look_of(is_grabbing: bool) -> Look {
    let cursor = cursor_of(is_grabbing);
    cn([Look::new().relative().h_8().px_2p5().select_none(), cursor])
}

fn is_risky(rule: &ToolRule) -> bool {
    let is_medium = rule.risk == Some(RiskLevel::Medium);
    let is_high = rule.risk == Some(RiskLevel::High);
    is_medium || is_high
}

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

fn stop_align_of(index: usize) -> Look {
    if index == 0 {
        return Look::new().left_0().text_left();
    }
    if index == LAST_INDEX {
        return Look::new().right_0().text_right();
    }
    Look::new()
        .left_1_2()
        .translate_x(relative(-0.5))
        .text_center()
}

fn stop_tone_of(is_current: bool) -> Look {
    if is_current {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
}

fn stop_look_of(index: usize, level: AutonomyLevel, value: AutonomyLevel) -> Look {
    let align = stop_align_of(index);
    let is_current = level == value;
    let tone = stop_tone_of(is_current);
    cn([
        Look::new()
            .absolute()
            .top_0()
            .cursor_pointer()
            .whitespace_nowrap()
            .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
            .active(|look| look.scale(0.97)),
        align,
        tone,
    ])
}

fn risk_badge_of(rule: &ToolRule) -> Option<RiskLevel> {
    let risk = rule.risk?;
    if risk == RiskLevel::Low {
        return None;
    }
    Some(risk)
}

fn key_target_of(key: &WebKey, index: i64) -> Option<i64> {
    match key {
        WebKey::ArrowLeft | WebKey::ArrowDown => Some(index - 1),
        WebKey::ArrowRight | WebKey::ArrowUp => Some(index + 1),
        WebKey::Home => Some(0),
        WebKey::End => Some(LAST_INDEX as i64),
        _ => None,
    }
}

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

    fn record(&mut self, value: f64, time: f64) {
        let is_new_moment = self.updated_at != time;
        if is_new_moment {
            self.previous = Some(self.current);
            self.previous_at = self.updated_at;
        }
        self.current = value;
        self.updated_at = time;
    }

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

#[derive(Clone, Copy)]
struct KnobShare {
    value: Signal<f64>,
    trace: CopyValue<ShareTrace>,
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
        let trace = self.trace;
        trace.with_mut(|trace| trace.record(next, now));
        let value = self.value;
        value.set(next);
    }

    fn velocity(&self) -> f64 {
        let now = now_ms();
        self.trace.peek().velocity(now)
    }

    fn stop(&self) {
        let settling = self.settling;
        let running = std::mem::take(&mut *settling.write());
        let Some(running) = running else {
            return;
        };
        running.cancel();
    }

    fn glide_to(&self, target: f64, velocity: f64, should_reduce_motion: bool) {
        self.stop();
        if should_reduce_motion {
            self.set(target);
            return;
        }
        let from = self.peek();
        let spring = Spring::new(&CATCH, from, target, velocity);
        let task = spawn(settle(*self, spring));
        let settling = self.settling;
        settling.set(Some(task));
    }
}

#[track_caller]
fn use_knob_share(window: &mut Window, cx: &mut App, initial: f64) -> KnobShare {
    let value = use_signal(window, cx, || initial);
    let trace = use_hook(window, cx, || {
        CopyValue::new(ShareTrace::new(initial, now_ms()))
    });
    let settling = use_signal(window, cx, || None::<Task>);
    KnobShare {
        value,
        trace,
        settling,
    }
}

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

fn focus_knob(knob: Signal<Option<FocusHandle>>) {
    let mounted = knob.peek().clone();
    let Some(mounted) = mounted else {
        return;
    };
    spawn(async move {
        control::focus(&mounted);
    });
}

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

#[track_caller]
fn use_dial_handle(window: &mut Window, cx: &mut App) -> DialHandle {
    let lift = use_hook(window, cx, || CopyValue::new(None));
    DialHandle { lift }
}

struct AutonomyDial {
    key: Key,
    value: AutonomyLevel,
    on_value_change: EventHandler<AutonomyLevel>,
    label: String,
    handle: DialHandle,
}

component!(AutonomyDial);

impl AutonomyDial {
    #[track_caller]
    pub fn new(value: AutonomyLevel, handle: DialHandle) -> Self {
        Self {
            key: Key::here(),
            value,
            on_value_change: Callback::new(|_| {}),
            label: String::new(),
            handle,
        }
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(AutonomyLevel) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for AutonomyDial {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            label,
            handle,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let index = index_of_level(value);
        let share = use_knob_share(window, cx, share_of_index(index));
        let is_grabbing = use_signal(window, cx, || false);
        let is_lifted = use_signal(window, cx, || false);
        let has_lifted = use_signal(window, cx, || false);
        let timeouts = use_timeouts(window, cx);
        let track = use_signal(window, cx, || None::<FocusHandle>);
        let knob = use_signal(window, cx, || None::<FocusHandle>);
        let track_box = use_signal(window, cx, || None::<TrackBox>);
        let is_dragging = use_hook(window, cx, || CopyValue::new(false));
        let released_at = use_hook(window, cx, || CopyValue::new(None::<usize>));
        let reduces_motion = should_reduce_motion();
        let stop = stop_label_of(value);
        let sentence = level_sentence_of(value);
        let value_text = format!("{stop}. {sentence}");

        use_reactive_effect(window, cx, (index, reduces_motion), {
            let is_dragging = is_dragging.clone();
            let released_at = released_at.clone();
            let share = share.clone();
            move |(index, reduces_motion)| {
                let is_dragged = *is_dragging.peek();
                if is_dragged {
                    return;
                }
                let was_released_here = *released_at.peek() == Some(index);
                released_at.set(None);
                if was_released_here {
                    return;
                }
                let target = share_of_index(index);
                share.glide_to(target, 0.0, reduces_motion);
            }
        });

        let area = use_pointer_area(window, cx);
        let start_drag = {
            let has_lifted = has_lifted.clone();
            let is_dragging = is_dragging.clone();
            let is_grabbing = is_grabbing.clone();
            let knob = knob.clone();
            let share = share.clone();
            let track = track.clone();
            let track_box = track_box.clone();
            move |client_x: f64| {
                share.stop();
                is_dragging.set(true);
                is_grabbing.set(true);
                has_lifted.set(true);
                focus_knob(knob);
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
            let on_value_change = on_value_change.clone();
            let reduces_motion = reduces_motion.clone();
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
                let nearest = nearest_index_of(projected);
                let level = level_at(nearest);
                let stop_index = index_of_level(level);
                let target = share_of_index(stop_index);
                released_at.set(Some(stop_index));
                share.glide_to(target, velocity, reduces_motion);
                on_value_change.call(level);
            }
        };
        let move_from_keys = {
            let index = index.clone();
            let on_value_change = on_value_change.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let current = index as i64;
                let Some(target) = key_target_of(&key, current) else {
                    return;
                };
                prevent_default();
                on_value_change.call(level_at(target));
            }
        };
        let move_to = use_callback(window, cx, {
            let has_lifted = has_lifted.clone();
            let is_lifted = is_lifted.clone();
            let on_value_change = on_value_change.clone();
            move |level: AutonomyLevel| {
                timeouts.clear_all();
                is_lifted.set(true);
                has_lifted.set(true);
                timeouts.schedule(
                    {
                        let is_lifted = is_lifted.clone();
                        move || is_lifted.set(false)
                    },
                    HELD_MS,
                );
                on_value_change.call(level);
            }
        });
        let lift = handle.lift;
        lift.set(Some(move_to));

        let current_share = share.current();
        let is_held = is_grabbing() || is_lifted();
        let scale = held_scale_of(is_held, reduces_motion);
        let lift_scale = lift_of(has_lifted(), scale);
        let knob_style = knob_style_of(current_share, lift_scale);
        let fill_style = fill_style_of(current_share);
        let dial_look = dial_look_of(is_grabbing());
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                html::tag()
                    .look(dial_look)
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
                                        Look::new()
                                            .bg(theme().primary.opacity(0.8))
                                            .absolute()
                                            .left_0()
                                            .right_0()
                                            .top_1_2()
                                            .h_1p5()
                                            .origin(0.0, 0.5)
                                            .translate_y(relative(-0.5))
                                            .rounded_full(),
                                        fill_style,
                                    ]))
                                    .data("aria-hidden", true),
                            )
                            .children((0..LEVELS.len()).map(|stop_index| {
                                div()
                                    .id(stop_index)
                                    .look(cn([
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.25))
                                            .absolute()
                                            .top_1_2()
                                            .size_1p5()
                                            .translate(relative(-0.5), relative(-0.5))
                                            .rounded_full(),
                                        dot_style_of(stop_index),
                                    ]))
                                    .data("aria-hidden", true)
                            }))
                            .child(
                                html::tag()
                                    .look(cn([
                                        Look::new()
                                            .bg(theme().card)
                                            .ring(
                                                theme().hairline,
                                                theme().foreground.opacity(0.15),
                                            )
                                            .absolute()
                                            .top_1_2()
                                            .left_0()
                                            .mt_neg_2p5()
                                            .ml_neg_2p5()
                                            .size_5()
                                            .rounded_full()
                                            .shadow_css(&[BoxShadow::new(
                                                px(0.0),
                                                px(1.0),
                                                black().opacity(0.18),
                                            )
                                            .blur_radius(px(3.0))])
                                            .focus_visible(|look| {
                                                look.ring(px(2.0), theme().ring)
                                                    .ring_offset(px(2.0), theme().background)
                                            })
                                            .dark(|look| look.bg(theme().foreground.opacity(0.9))),
                                        knob_style,
                                    ]))
                                    .role(Role::Slider)
                                    .tabindex(0)
                                    .aria_label(label)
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
                            .h_5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .children(LEVELS.into_iter().enumerate().map(|(stop_index, level)| {
                        html::button()
                            .key(stop_index)
                            .look(stop_look_of(stop_index, level, value))
                            .tabindex(-1)
                            .on_click({
                                let level = level.clone();
                                let on_value_change = on_value_change.clone();
                                move |_| on_value_change.call(level)
                            })
                            .child(stop_label_of(level))
                    })),
            )
    }
}

struct ToolRow {
    key: Key,
    rule: ToolRule,
    default_level: AutonomyLevel,
    on_change: EventHandler<ToolRule>,
}

component!(ToolRow);

impl ToolRow {
    #[track_caller]
    pub fn new(rule: ToolRule, default_level: AutonomyLevel) -> Self {
        Self {
            key: Key::here(),
            rule,
            default_level,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(ToolRule) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ToolRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            rule,
            default_level,
            on_change,
            ..
        } = self;

        let is_confirming = use_signal(window, cx, || false);
        let confirm_id = use_id(window, cx);
        let checkbox_id = use_id(window, cx);
        let effective = effective_level_of(&rule, default_level);
        let line = rule_line_of(&rule, default_level);
        let line_value = index_of_level(effective) as f64;
        let risky = is_risky(&rule);
        let risk_badge = risk_badge_of(&rule);
        let pick = {
            let is_confirming = is_confirming.clone();
            let on_change = on_change.clone();
            let rule = rule.clone();
            move |name: String| {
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
            }
        };
        let confirm_auto = {
            let is_confirming = is_confirming.clone();
            let on_change = on_change.clone();
            let rule = rule.clone();
            move |_: ClickEvent| {
                is_confirming.set(false);
                on_change.call(ToolRule {
                    follows_default: false,
                    level: AutonomyLevel::Auto,
                    ..rule
                });
            }
        };
        let cancel_auto = {
            let is_confirming = is_confirming.clone();
            move |_: ClickEvent| is_confirming.set(false)
        };
        let change_follows = {
            let effective = effective.clone();
            let is_confirming = is_confirming.clone();
            let rule = rule.clone();
            move |checked: bool| {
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
            }
        };
        let tool_label = rule.label;
        let segments_label = format!("{tool_label}: how much it may do on its own");
        let confirm_label = format!("Confirm that {tool_label} may act on its own");
        let label_for = checkbox_id.clone();
        let is_open = is_confirming();
        div()
            .look(Look::new().flex().flex_col().gap_2().py_3())
            .child(
                div()
                    .look(
                        Look::new().flex().flex_wrap().items_center().gap_x_2().gap_y_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(tool_label),
                    )
                    .when_some(
                        risk_badge,
                        |parent, risk| parent.child(RiskBadge::new(risk)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .child(
                        Segments::new()
                            .value(effective.name())
                            .segments(segments_of())
                            .on_value_change(pick)
                            .label(segments_label),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .cursor_pointer()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .r#for(label_for)
                            .child(
                                Checkbox::new()
                                    .id(checkbox_id)
                                    .checked(rule.follows_default)
                                    .on_checked_change(change_follows),
                            )
                            .child("Same as default"),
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
                    .child(WordRoll::new().text(line).value(line_value)),
            )
            .child(
                Fold::new()
                    .open(is_open)
                    .id(confirm_id)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().destructive.opacity(0.1))
                                    .flex()
                                    .flex_col()
                                    .gap_2p5()
                                    .rounded(theme().radius_lg)
                                    .p_3(),
                            )
                            .role(Role::Group)
                            .aria_label(confirm_label)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().destructive_ink)
                                            .flex()
                                            .items_start()
                                            .gap_2()
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(
                                        CircleAlertIcon::new()
                                            .look(Look::new().mt_0p5().size_3p5().flex_shrink_0()),
                                    )
                                    .child(
                                        format!(
                                            "{tool_label} on its own means no one checks it before it happens. Some of it cannot be undone."
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Destructive)
                                            .on_click(confirm_auto)
                                            .child("Let it act on its own"),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(cancel_auto)
                                            .child("Keep asking"),
                                    ),
                            ),
                    ),
            )
    }
}

struct AutonomySettings {
    key: Key,
    default_level: AutonomyLevel,
    on_default_level_change: EventHandler<AutonomyLevel>,
    rules: Vec<ToolRule>,
    on_rule_change: EventHandler<ToolRule>,
    agent_name: &'static str,
    dial: DialHandle,
}

component!(AutonomySettings);

impl AutonomySettings {
    #[track_caller]
    pub fn new(default_level: AutonomyLevel, rules: Vec<ToolRule>, dial: DialHandle) -> Self {
        Self {
            key: Key::here(),
            default_level,
            on_default_level_change: Callback::new(|_| {}),
            rules,
            on_rule_change: Callback::new(|_| {}),
            agent_name: "",
            dial,
        }
    }

    pub fn on_default_level_change(
        mut self,
        on_default_level_change: impl Fn(AutonomyLevel) + 'static,
    ) -> Self {
        self.on_default_level_change = Callback::new(on_default_level_change);
        self
    }

    pub fn on_rule_change(mut self, on_rule_change: impl Fn(ToolRule) + 'static) -> Self {
        self.on_rule_change = Callback::new(on_rule_change);
        self
    }

    pub fn agent_name(mut self, agent_name: &'static str) -> Self {
        self.agent_name = agent_name;
        self
    }
}

impl RenderOnce for AutonomySettings {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            default_level,
            on_default_level_change,
            rules,
            on_rule_change,
            agent_name,
            dial,
            ..
        } = self;

        let title = format!("What {agent_name} may do on its own");
        let dial_label = format!("Default autonomy of {agent_name}");
        let sentence = level_sentence_of(default_level).to_string();
        let level_index = index_of_level(default_level) as f64;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("The default applies to every tool that follows it."),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        AutonomyDial::new(default_level, dial)
                            .on_value_change(move |event| on_default_level_change.call(event))
                            .label(dial_label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .rounded(theme().radius_lg)
                                    .px_3()
                                    .py_2()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25)),
                            )
                            .child(WordRoll::new().text(sentence).value(level_index)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .role(Role::List)
                    .aria_label("Tools")
                    .children(rules.into_iter().map(|rule| {
                        div()
                            .id(rule.id)
                            .child(ToolRow::new(rule, default_level).on_change({
                                let on_rule_change = on_rule_change.clone();
                                move |event| on_rule_change.call(event)
                            }))
                    })),
            )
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

pub struct Review03 {
    key: Key,
}

component!(Review03);
ndekoui_gpui::default_new!(Review03);

#[allow(dead_code)]
impl Review03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_level = use_signal(window, cx, || START_LEVEL);
        let rules = use_signal(window, cx, initial_rules);
        let message = use_signal(window, cx, String::new);
        let dial = use_dial_handle(window, cx);
        let change_default = {
            let default_level = default_level.clone();
            let message = message.clone();
            move |level: AutonomyLevel| {
                default_level.set(level);
                let stop = stop_label_of(level);
                message.set(format!("Default set to {stop}"));
            }
        };
        let change_rule = {
            let default_level = default_level.clone();
            let message = message.clone();
            let rules = rules.clone();
            move |next: ToolRule| {
                rules.with_mut(|current| replace_rule(current, next));
                let current_default = *default_level.peek();
                message.set(rule_announcement_of(&next, current_default));
            }
        };
        let reset_demo = {
            let default_level = default_level.clone();
            let rules = rules.clone();
            move || {
                default_level.set(START_LEVEL);
                rules.set(initial_rules());
            }
        };
        let steps = vec![
            AutoplayStep::new(1600.0, {
                let dial = dial.clone();
                move || dial.move_to(AutonomyLevel::Auto)
            }),
            AutoplayStep::new(2400.0, {
                let dial = dial.clone();
                move || dial.move_to(AutonomyLevel::Risky)
            }),
            AutoplayStep::new(800.0, {
                let dial = dial.clone();
                move || dial.move_to(AutonomyLevel::Ask)
            }),
            AutoplayStep::new(2400.0, {
                let dial = dial.clone();
                move || dial.move_to(AutonomyLevel::Risky)
            }),
            AutoplayStep::new(1200.0, hold),
        ];
        let options = AutoplayOptions::new()
            .loop_after(2600.0)
            .on_reset(reset_demo);
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let is_autoplaying = demo.is_autoplaying();
        let current_message = message();
        let announcement = spoken_unless(is_autoplaying, &current_message).to_string();
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col()
                    .gap_2(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                ClockGate::new().is_active(demo.is_in_view()).child(
                    AutonomySettings::new(default_level(), rules(), dial)
                        .agent_name("Researcher")
                        .on_default_level_change(change_default)
                        .on_rule_change(change_rule),
                ),
            )
            .child(LiveRegion::new().message(announcement))
            .child(demo.probe())
            .child(kept.probe())
    }
}

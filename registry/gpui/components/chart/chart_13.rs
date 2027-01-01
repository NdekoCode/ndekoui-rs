use std::collections::HashMap;

use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, pressed_quiet_of, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps};
use super::parts::format::{
    COUNT_FORMAT, SIGNED_FORMAT, format_count, format_signed, js_number, js_round, to_fixed,
};
use super::parts::morph_path::MorphPath;
use super::parts::path::VIEW_WIDTH;
use super::parts::plot::PathLayer;
use super::parts::scale::{clamp, column_center_of, positions_to};
use super::parts::use_chart_demo::use_chart_demo;

#[derive(Clone, Copy, Debug, PartialEq)]
struct FunnelStep {
    id: &'static str,
    name: &'static str,
    rate: f64,
}

type FunnelTrial = HashMap<&'static str, f64>;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Level {
    step: FunnelStep,
    real_rate: f64,
    rate: f64,
    real_count: f64,
    count: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Limits {
    min: f64,
    max: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct DragStart {
    y: f64,
    rate: f64,
}

const PLOT_HEIGHT: f64 = 150.0;

const CENTRE: f64 = PLOT_HEIGHT / 2.0;

const JOIN: f64 = 0.26;

const ROOM_BELOW: f64 = 15.0;

const ROOM_ABOVE: f64 = 25.0;

const DETENT: f64 = 1.0;

const PAGE_STEP: f64 = 5.0;

const PX_PER_POINT: f64 = 2.0;

fn handle_look() -> Look {
    Look::new()
        .group("handle")
        .absolute()
        .top_0()
        .flex()
        .size_7()
        // Half its height: the place on the curve is a translation of its own.
        .mt(rems(-0.875))
        .translate_x(relative(-0.5))
        .cursor_ns_resize()
        .items_center()
        .justify_center()
        .rounded_full()
}

fn handle_glide_look() -> Look {
    Look::new().transition(Moves::MOVE, 300, Curve::OutStrong)
}

fn handle_dot_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(px(2.0), theme().foreground.opacity(0.4))
        .size_3()
        .rounded_full()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.2)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW | Moves::MOVE, 150, Curve::Default)
        .group_hover("handle", |look| {
            look.ring_color(theme().foreground.opacity(0.7))
        })
        .group_focus_visible("handle", |look| look.ring(px(3.0), theme().ring))
        .group_active("handle", |look| look.scale(1.1))
}

fn headline_figure_look() -> Look {
    Look::new()
        .text_2xl()
        .line_height(rems(2.0))
        .font_weight(FontWeight::SEMIBOLD)
}

fn step_row_look() -> Look {
    Look::new()
        .grid()
        .min_w_0()
        .grid_columns(&[Track::Fr(1.0), Track::Auto, Track::Rem(6.0)])
        .items_baseline()
        .gap_x_2()
        .at_container(px(384.0), |look| {
            look.flex().flex_col().items_center().text_center()
        })
}

const COLUMNS: [&str; 4] = ["Step", "Count", "Rate tried", "Real rate"];

fn rate_of(step: &FunnelStep, trial: &FunnelTrial) -> f64 {
    let tried = trial.get(step.id).copied();
    tried.unwrap_or(step.rate)
}

fn passed_of(entering: f64, rate: f64) -> f64 {
    let share = rate / 100.0;
    entering * share
}

fn levels_of(entrants: f64, steps: &[FunnelStep], trial: &FunnelTrial) -> Vec<Level> {
    let mut levels = Vec::new();
    let mut real_count = entrants;
    let mut count = entrants;
    for (index, step) in steps.iter().enumerate() {
        let rate = rate_of(step, trial);
        if index > 0 {
            real_count = passed_of(real_count, step.rate);
            count = passed_of(count, rate);
        }
        levels.push(Level {
            step: *step,
            real_rate: step.rate,
            rate,
            real_count,
            count,
        });
    }
    levels
}

fn limits_of(step: &FunnelStep) -> Limits {
    let lowest = step.rate - ROOM_BELOW;
    let highest = step.rate + ROOM_ABOVE;
    let min = lowest.max(1.0);
    let max = highest.min(100.0);
    Limits { min, max }
}

fn settled_rate_of(step: &FunnelStep, wanted: f64) -> f64 {
    let limits = limits_of(step);
    let whole = js_round(wanted);
    let gap = whole - step.rate;
    let distance = gap.abs();
    if distance <= DETENT {
        return step.rate;
    }
    clamp(whole, limits.min, limits.max)
}

fn trial_with(trial: &FunnelTrial, step: &FunnelStep, rate: f64) -> FunnelTrial {
    let mut next = trial.clone();
    if rate == step.rate {
        next.remove(step.id);
        return next;
    }
    next.insert(step.id, rate);
    next
}

fn top_of(share: f64) -> f64 {
    let half = share * CENTRE;
    CENTRE - half
}

fn bottom_of(share: f64) -> f64 {
    let half = share * CENTRE;
    CENTRE + half
}

fn xy(x: f64, y: f64) -> String {
    let left = to_fixed(x, 1);
    let top = to_fixed(y, 1);
    format!("{left} {top}")
}

fn join_to(boundary: f64, from_y: f64, to_x: f64, to_y: f64) -> String {
    let leaving = xy(boundary, from_y);
    let arriving = xy(boundary, to_y);
    let end = xy(to_x, to_y);
    format!("C{leaving} {arriving} {end}")
}

fn line_to(x: f64, y: f64) -> String {
    let end = xy(x, y);
    format!("L{end}")
}

fn join_of(is_at_edge: bool, join: f64) -> f64 {
    if is_at_edge {
        return 0.0;
    }
    join
}

fn funnel_path_of(shares: &[f64]) -> String {
    let Some(first) = shares.first() else {
        return String::new();
    };
    let count = shares.len() as f64;
    let column = VIEW_WIDTH / count;
    let join = column * JOIN;
    let first_top = top_of(*first);
    let start = xy(0.0, first_top);
    let mut commands = vec![format!("M{start}")];
    for (index, share) in shares.iter().enumerate() {
        let top = top_of(*share);
        let next = shares.get(index + 1);
        let column_end = (index + 1) as f64 * column;
        let flat_end = column_end - join_of(next.is_none(), join);
        commands.push(line_to(flat_end, top));
        let Some(next) = next else {
            continue;
        };
        let next_top = top_of(*next);
        let join_end = column_end + join;
        commands.push(join_to(column_end, top, join_end, next_top));
    }
    let last = shares.last().unwrap_or(first);
    let last_bottom = bottom_of(*last);
    commands.push(line_to(VIEW_WIDTH, last_bottom));
    for (index, share) in shares.iter().enumerate().rev() {
        let bottom = bottom_of(*share);
        let before = index.checked_sub(1);
        let previous = before.and_then(|before| shares.get(before));
        let column_start = index as f64 * column;
        let flat_start = column_start + join_of(previous.is_none(), join);
        commands.push(line_to(flat_start, bottom));
        let Some(previous) = previous else {
            continue;
        };
        let previous_bottom = bottom_of(*previous);
        let join_end = column_start - join;
        commands.push(join_to(column_start, bottom, join_end, previous_bottom));
    }
    commands.push(String::from("Z"));
    commands.join(" ")
}

fn key_target_of(key: &str, rate: f64, step: &FunnelStep) -> Option<f64> {
    let limits = limits_of(step);
    let is_up = key == "ArrowUp" || key == "ArrowRight";
    let is_down = key == "ArrowDown" || key == "ArrowLeft";
    if is_up {
        return Some(rate + 1.0);
    }
    if is_down {
        return Some(rate - 1.0);
    }
    match key {
        "PageUp" => Some(rate + PAGE_STEP),
        "PageDown" => Some(rate - PAGE_STEP),
        "Home" => Some(limits.min),
        "End" => Some(limits.max),
        _ => None,
    }
}

fn handle_glide_of(is_following: bool) -> Look {
    if is_following {
        return Look::new();
    }
    handle_glide_look()
}

fn rate_at(client_y: f64, start: DragStart, step: &FunnelStep) -> f64 {
    let raised = start.y - client_y;
    let points = raised / PX_PER_POINT;
    let wanted = start.rate + points;
    settled_rate_of(step, wanted)
}

fn whole_count_of(level: &Level) -> String {
    let whole = js_round(level.count);
    format_count(whole)
}

fn percent_text_of(rate: f64) -> String {
    let rate = js_number(rate);
    format!("{rate}%")
}

fn rate_text_of(level: &Level) -> String {
    let rate = percent_text_of(level.rate);
    if level.rate == level.real_rate {
        return rate;
    }
    let real = percent_text_of(level.real_rate);
    format!("{rate}, was {real}")
}

fn shown_rate_text_of(index: usize, level: &Level) -> Option<String> {
    if index == 0 {
        return None;
    }
    let text = rate_text_of(level);
    Some(text)
}

fn real_outcome_of(levels: &[Level]) -> f64 {
    let last = levels.last();
    let count = last.map_or(0.0, |level| level.real_count);
    js_round(count)
}

fn trial_outcome_of(levels: &[Level]) -> f64 {
    let last = levels.last();
    let count = last.map_or(0.0, |level| level.count);
    js_round(count)
}

fn row_of(level: &Level) -> DataRow {
    DataRow {
        id: level.step.id.to_string(),
        label: level.step.name.to_string(),
        cells: vec![
            whole_count_of(level),
            percent_text_of(level.rate),
            percent_text_of(level.real_rate),
        ],
    }
}

struct EdgeHandle {
    key: Key,
    level: Level,
    share: f64,
    column_ratio: f64,
    is_following: bool,
    on_rate_change: EventHandler<(FunnelStep, f64)>,
    on_dragging_change: EventHandler<bool>,
}

component!(EdgeHandle);

impl EdgeHandle {
    #[track_caller]
    pub fn new(level: Level) -> Self {
        Self {
            key: Key::here(),
            level,
            share: 0.0,
            column_ratio: 0.0,
            is_following: false,
            on_rate_change: Callback::new(|_| {}),
            on_dragging_change: Callback::new(|_| {}),
        }
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }

    pub fn column_ratio(mut self, column_ratio: f64) -> Self {
        self.column_ratio = column_ratio;
        self
    }

    pub fn is_following(mut self, is_following: bool) -> Self {
        self.is_following = is_following;
        self
    }

    pub fn on_rate_change(mut self, on_rate_change: impl Fn((FunnelStep, f64)) + 'static) -> Self {
        self.on_rate_change = Callback::new(on_rate_change);
        self
    }

    pub fn on_dragging_change(mut self, on_dragging_change: impl Fn(bool) + 'static) -> Self {
        self.on_dragging_change = Callback::new(on_dragging_change);
        self
    }
}

impl RenderOnce for EdgeHandle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            level,
            share,
            column_ratio,
            is_following,
            on_rate_change,
            on_dragging_change,
            ..
        } = self;

        let drag_start = use_signal(window, cx, || None::<DragStart>);
        let step = level.step;
        let limits = limits_of(&step);
        let left = relative(column_ratio as f32);
        let top = top_of(share) as f32;
        let looks = cn([handle_look(), handle_glide_of(is_following)]);
        let rate = js_number(level.rate);
        let real = js_number(level.real_rate);
        let min = js_number(limits.min);
        let max = js_number(limits.max);
        let start_drag = {
            let drag_start = drag_start.clone();
            let level = level.clone();
            let on_dragging_change = on_dragging_change.clone();
            move |event: PointerEvent| {
                let button = event.trigger_button();
                let is_primary = button == Some(MouseButton::Left);
                if !is_primary {
                    return;
                }
                let y = event.client_coordinates().y;
                drag_start.set(Some(DragStart {
                    y,
                    rate: level.rate,
                }));
                on_dragging_change.call(true);
            }
        };
        let drag = {
            let drag_start = drag_start.clone();
            let level = level.clone();
            let on_rate_change = on_rate_change.clone();
            let step = step.clone();
            move |event: PointerEvent| {
                let started = *drag_start.peek();
                let Some(start) = started else {
                    return;
                };
                let client_y = event.client_coordinates().y;
                let next = rate_at(client_y, start, &step);
                if next != level.rate {
                    on_rate_change.call((step, next));
                }
            }
        };
        let end_drag = move |_: PointerEvent| {
            let started = *drag_start.peek();
            if started.is_none() {
                return;
            }
            drag_start.set(None);
            on_dragging_change.call(false);
        };
        let press_key = {
            let step = step.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let target = key_target_of(&key, level.rate, &step);
                let Some(target) = target else {
                    return;
                };
                prevent_default();
                let next = clamp(target, limits.min, limits.max);
                on_rate_change.call((step, next));
            }
        };
        html::tag()
            .look(cn([
                looks,
                cn([Look::new().left(left), Look::new().translate_y(px(top))]),
            ]))
            .role(Role::Slider)
            .tabindex(0)
            .aria_label(format!("{} rate", step.name))
            .aria_orientation(gpui::Orientation::Vertical)
            .aria_min_numeric_value(html::number(&min))
            .aria_max_numeric_value(html::number(&max))
            .aria_numeric_value(html::number(&rate))
            .aria_value(format!("{rate}%, the real rate is {real}%"))
            .captures_pointer(true)
            .on_pointer_down(start_drag)
            .on_pointer_move(drag)
            .on_pointer_up(end_drag.clone())
            .on_pointer_cancel(end_drag)
            .on_key_down(press_key)
            .child(div().look(handle_dot_look()))
    }
}

struct Headline {
    key: Key,
    gain: f64,
    real_outcome: f64,
    trial_outcome: f64,
    outcome: &'static str,
}

component!(Headline);

impl Headline {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            gain: 0.0,
            real_outcome: 0.0,
            trial_outcome: 0.0,
            outcome: "",
        }
    }

    pub fn gain(mut self, gain: f64) -> Self {
        self.gain = gain;
        self
    }

    pub fn real_outcome(mut self, real_outcome: f64) -> Self {
        self.real_outcome = real_outcome;
        self
    }

    pub fn trial_outcome(mut self, trial_outcome: f64) -> Self {
        self.trial_outcome = trial_outcome;
        self
    }

    pub fn outcome(mut self, outcome: &'static str) -> Self {
        self.outcome = outcome;
        self
    }
}

impl RenderOnce for Headline {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            gain,
            real_outcome,
            trial_outcome,
            outcome,
            ..
        } = self;

        let is_trying = gain != 0.0;
        let real = format_count(real_outcome);
        let tried = format_count(trial_outcome);
        let comparison = format!("{tried} instead of {real}");
        div()
            .look(Look::new().flex().flex_col().gap_0p5())
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_baseline().gap_x_1p5())
                    .when(is_trying, |parent| {
                        parent.child(
                            MotionNumber::new()
                                .look(headline_figure_look())
                                .value(gain)
                                .format(SIGNED_FORMAT),
                        )
                    })
                    .when(!is_trying, |parent| {
                        parent.child(
                            MotionNumber::new()
                                .look(headline_figure_look())
                                .value(real_outcome)
                                .format(COUNT_FORMAT),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(outcome),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .when(is_trying, |parent| {
                        parent.child(WordRoll::new().text(comparison))
                    })
                    .when(!is_trying, |parent| {
                        parent.child("At the real rates. Pull an edge to try a better one")
                    }),
            )
    }
}

struct FlowFunnel {
    key: Key,
    title: &'static str,
    note: &'static str,
    entrants: f64,
    steps: &'static [FunnelStep],
    trial: FunnelTrial,
    on_trial_change: EventHandler<FunnelTrial>,
    outcome: &'static str,
    is_reset_pressed: bool,
    look: Look,
}

component!(FlowFunnel);

impl FlowFunnel {
    #[track_caller]
    pub fn new(steps: &'static [FunnelStep]) -> Self {
        Self {
            key: Key::here(),
            title: "",
            note: "",
            entrants: 0.0,
            steps,
            trial: Default::default(),
            on_trial_change: Callback::new(|_| {}),
            outcome: "",
            is_reset_pressed: false,
            look: Look::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn note(mut self, note: &'static str) -> Self {
        self.note = note;
        self
    }

    pub fn entrants(mut self, entrants: f64) -> Self {
        self.entrants = entrants;
        self
    }

    pub fn trial(mut self, trial: FunnelTrial) -> Self {
        self.trial = trial;
        self
    }

    pub fn on_trial_change(mut self, on_trial_change: impl Fn(FunnelTrial) + 'static) -> Self {
        self.on_trial_change = Callback::new(on_trial_change);
        self
    }

    pub fn outcome(mut self, outcome: &'static str) -> Self {
        self.outcome = outcome;
        self
    }

    pub fn is_reset_pressed(mut self, is_reset_pressed: bool) -> Self {
        self.is_reset_pressed = is_reset_pressed;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for FlowFunnel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            note,
            entrants,
            steps,
            trial,
            on_trial_change,
            outcome,
            is_reset_pressed,
            look,
            ..
        } = self;

        let is_dragging = use_signal(window, cx, || false);
        let spoken = use_signal(window, cx, String::new);
        let levels = levels_of(entrants, steps, &trial);
        let safe_entrants = entrants.max(1.0);
        let real_shares: Vec<f64> = levels
            .iter()
            .map(|level| level.real_count / safe_entrants)
            .collect();
        let shares: Vec<f64> = levels
            .iter()
            .map(|level| level.count / safe_entrants)
            .collect();
        let real_outcome = real_outcome_of(&levels);
        let trial_outcome = trial_outcome_of(&levels);
        let gain = trial_outcome - real_outcome;
        let is_trying = !trial.is_empty();
        let is_following = is_dragging();
        let level_count = levels.len();
        let column_count = steps.len().max(1);
        let outcome_text = format_count(trial_outcome);
        let entrant_text = format_count(entrants);
        let gain_text = format_signed(gain);
        let summary = format!(
            "{outcome_text} {outcome} from {entrant_text} who enter, {gain_text} against the real rates."
        );
        let say = {
            let outcome = outcome;
            let real_outcome = real_outcome.clone();
            let spoken = spoken.clone();
            move |next_trial: &FunnelTrial| {
                let next_levels = levels_of(entrants, steps, next_trial);
                let next_outcome = trial_outcome_of(&next_levels);
                let difference = next_outcome - real_outcome;
                let next_gain = format_signed(difference);
                spoken.set(format!("{next_gain} {outcome}"));
            }
        };
        let rate_trial = trial.clone();
        let change_rate = use_callback(window, cx, {
            let is_dragging = is_dragging.clone();
            let on_trial_change = on_trial_change.clone();
            let say = say.clone();
            move |(step, rate): (FunnelStep, f64)| {
                let next_trial = trial_with(&rate_trial, &step, rate);
                let is_held = *is_dragging.peek();
                on_trial_change.call(next_trial.clone());
                if !is_held {
                    say(&next_trial);
                }
            }
        });
        let dragging_trial = trial.clone();
        let change_dragging = use_callback(window, cx, {
            let say = say.clone();
            move |next: bool| {
                is_dragging.set(next);
                if !next {
                    say(&dragging_trial);
                }
            }
        });
        let reset = move |_: ClickEvent| {
            on_trial_change.call(FunnelTrial::new());
            say(&FunnelTrial::new());
        };
        let step_rows: Vec<(Level, Option<String>)> = levels
            .iter()
            .enumerate()
            .map(|(index, level)| (*level, shown_rate_text_of(index, level)))
            .collect();
        let handles: Vec<(usize, Level)> = levels.iter().copied().enumerate().skip(1).collect();
        let table_columns: Vec<String> = COLUMNS.iter().map(|column| column.to_string()).collect();
        let rows: Vec<DataRow> = levels.iter().map(row_of).collect();
        let real_d = funnel_path_of(&real_shares);
        let trial_d = funnel_path_of(&shares);
        let plot_height = px(PLOT_HEIGHT as f32);
        ChartCard::new()
            .look(look)
            .title(title)
            .note(note)
            .summary(summary)
            .actions(
                Button::new()
                    .look(pressed_quiet_of(is_reset_pressed))
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(!is_trying)
                    .on_click(reset)
                    .child("Reset")
                    .into_any_element(),
            )
            .child(
                Headline::new()
                    .gain(gain)
                    .real_outcome(real_outcome)
                    .trial_outcome(trial_outcome)
                    .outcome(outcome),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(cn([Look::new().relative(), Look::new().h(plot_height)]))
                            .child(
                                PathLayer::new()
                                    .height(PLOT_HEIGHT)
                                    .child(
                                        MorphPath::new()
                                            .look(
                                                Look::new().fill(theme().foreground.opacity(0.07)),
                                            )
                                            .d(real_d),
                                    )
                                    .child(
                                        MorphPath::new()
                                            .look(Look::new().fill(theme().primary.opacity(0.25)))
                                            .d(trial_d)
                                            .is_instant(is_following),
                                    ),
                            )
                            .children(handles.into_iter().map(|(index, level)| {
                                EdgeHandle::new(level)
                                    .key(level.step.id)
                                    .share(shares[index])
                                    .column_ratio(column_center_of(index, level_count))
                                    .is_following(is_following)
                                    .on_rate_change({
                                        let change_rate = change_rate.clone();
                                        move |event| change_rate.call(event)
                                    })
                                    .on_dragging_change({
                                        let change_dragging = change_dragging.clone();
                                        move |event| change_dragging.call(event)
                                    })
                            })),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .at_container(px(384.0), |look| look.grid()),
                                Look::new().grid_cols(column_count as u16),
                            ]))
                            .role(Role::List)
                            .children(step_rows.into_iter().map(|(level, rate_text)| {
                                div()
                                    .id(level.step.id)
                                    .look(step_row_look())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .at_container(px(384.0), |look| look.w_full()),
                                            )
                                            .child(level.step.name),
                                    )
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .value(js_round(level.count))
                                            .format(COUNT_FORMAT),
                                    )
                                    .when_some(rate_text, |parent, rate_text| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_right()
                                                        .text_size(px(11.0))
                                                        .tabular()
                                                        .at_container(px(384.0), |look| {
                                                            look.text_center()
                                                        }),
                                                )
                                                .child(rate_text),
                                        )
                                    })
                            })),
                    ),
            )
            .child(LiveRegion::new().message(spoken()))
            .child(DataTable::new(table_columns, rows).caption(title))
    }
}

const STEPS: &[FunnelStep] = &[
    FunnelStep {
        id: "visitors",
        name: "Visitors",
        rate: 100.0,
    },
    FunnelStep {
        id: "signups",
        name: "Signups",
        rate: 55.0,
    },
    FunnelStep {
        id: "activated",
        name: "Activated",
        rate: 65.0,
    },
    FunnelStep {
        id: "trials",
        name: "Trials",
        rate: 60.0,
    },
    FunnelStep {
        id: "customers",
        name: "Customers",
        rate: 50.0,
    },
];

const VISITORS: f64 = 4000.0;

const PULL_STEP_MS: u64 = 110;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

#[derive(Clone, Copy, Debug, PartialEq)]
enum PressKey {
    Reset,
}

fn resting_trial() -> FunnelTrial {
    HashMap::from([("activated", 72.0)])
}

pub struct Chart13 {
    key: Key,
}

component!(Chart13);
ndekoui_gpui::default_new!(Chart13);

#[allow(dead_code)]
impl Chart13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let trial = use_signal(window, cx, resting_trial);
        let (pressed, press) = use_press::<PressKey>(window, cx);
        let try_rate = {
            let trial = trial.clone();
            move |step_id: &'static str| {
                let trial = trial.clone();
                move |rate: usize| {
                    let mut current = trial.write();
                    current.insert(step_id, rate as f64);
                }
            }
        };
        let activated_pull = WalkOptions {
            start_after: 1700,
            step_ms: PULL_STEP_MS,
        };
        let customers_pull = WalkOptions {
            start_after: 2000,
            step_ms: PULL_STEP_MS,
        };
        let mut steps = vec![
            AutoplayStep::new(2000.0, move || press.call(PressKey::Reset)),
            AutoplayStep::new(PRESS_LEAD, {
                let trial = trial.clone();
                move || trial.set(FunnelTrial::new())
            }),
        ];
        steps.extend(walk_steps(
            &positions_to(65, 74),
            try_rate("activated"),
            activated_pull,
        ));
        steps.extend(walk_steps(
            &positions_to(50, 57),
            try_rate("customers"),
            customers_pull,
        ));
        steps.push(AutoplayStep::new(2400.0, hold));
        let options = AutoplayOptions::new().loop_after(1200.0).on_reset({
            let trial = trial.clone();
            move || trial.set(resting_trial())
        });
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let is_reset_pressed = pressed() == Some(PressKey::Reset);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(23.0))
                    .w_full()
                    .max_w(rems(34.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                FlowFunnel::new(STEPS)
                    .look(Look::new().w_full())
                    .title("From visitor to customer")
                    .note("Illustrative")
                    .entrants(VISITORS)
                    .trial(trial())
                    .on_trial_change(move |next| trial.set(next))
                    .outcome("customers a month")
                    .is_reset_pressed(is_reset_pressed),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::motion::CubicBezier;
use ndekoui_gpui::number_format::{Currency, Notation, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::axis::{AxisLabel, CategoryAxis, GridLines, LabelAlign, ValueAxis};
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::format::format_usd;
use super::parts::path::y_of;
use super::parts::plot::plot_surface_look;
use super::parts::scale::{Scale, clamp, column_center_of, extent_of, nice_scale_of};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;

#[derive(Clone)]
struct BridgeStep {
    id: &'static str,
    name: &'static str,
    change: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Column {
    id: &'static str,
    name: &'static str,
    before: f64,
    after: f64,
    change: f64,
    is_level: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Glide {
    from: f64,
    to: f64,
    duration_ms: f64,
    curve: Option<CubicBezier>,
}

const PLOT_HEIGHT: f64 = 176.0;

const MAX_LINES: f64 = 5.0;

const FILL_SPAN: f64 = 0.85;

const SECONDS_PER_COLUMN: f64 = 0.5;

const STEP_SECONDS: f64 = 0.35;

const USD_ROLL_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    notation: Notation::Compact,
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const LEVEL_LABEL_LIFT: f64 = 22.0;

const BAR_LABEL_LIFT: f64 = 18.0;

const BAR_LABEL_DROP: f64 = 4.0;

const TITLE: &str = "Monthly recurring revenue";

const NOTE: &str = "Illustrative";

const PLOT_LABEL: &str =
    "Monthly recurring revenue. Pour the total across the steps with the arrow keys.";

const START_LABEL: &str = "Last month";

const END_LABEL: &str = "This month";

const MRR_LAST_MONTH: f64 = 48_200.0;

const MRR_STEPS: [BridgeStep; 4] = [
    BridgeStep {
        id: "new",
        name: "New",
        change: 6400.0,
    },
    BridgeStep {
        id: "expansion",
        name: "Expansion",
        change: 3100.0,
    },
    BridgeStep {
        id: "contraction",
        name: "Contraction",
        change: -1800.0,
    },
    BridgeStep {
        id: "churn",
        name: "Churn",
        change: -2600.0,
    },
];

const COLUMN_COUNT: usize = MRR_STEPS.len() + 2;

const POUR_MS: f64 = 6.0 * SECONDS_PER_COLUMN * 1000.0;

const READ_AFTER_MS: f64 = POUR_MS + 2600.0;

fn link_look() -> Look {
    Look::new()
        .hairline_t()
        .border_color(theme().foreground.opacity(0.25))
        .absolute()
        .left_0()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn level_mark_look() -> Look {
    Look::new()
        .bg(theme().foreground)
        .absolute()
        .left_0()
        .h_1()
        .w_8()
        .translate(relative(-0.5), relative(-0.5))
        .rounded_full()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn level_figure_look() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .translate_x(relative(-0.5))
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .tabular()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn bar_frame_look() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .w_6()
        .translate_x(relative(-0.5))
        .overflow_hidden()
}

fn bar_figure_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .left_0()
        .translate_x(relative(-0.5))
        .text_size(px(11.0))
        .whitespace_nowrap()
        .tabular()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn cursor_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.25))
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w_px()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

const HINT: &str = "Drag across the steps, or use the arrow keys, to pour the total";

fn columns_of() -> Vec<Column> {
    let first = Column {
        id: "start",
        name: START_LABEL,
        before: MRR_LAST_MONTH,
        after: MRR_LAST_MONTH,
        change: 0.0,
        is_level: true,
    };
    let mut columns = vec![first];
    let mut total = MRR_LAST_MONTH;
    for step in &MRR_STEPS {
        let before = total;
        total += step.change;
        columns.push(Column {
            id: step.id,
            name: step.name,
            before,
            after: total,
            change: step.change,
            is_level: false,
        });
    }
    columns.push(Column {
        id: "end",
        name: END_LABEL,
        before: total,
        after: total,
        change: 0.0,
        is_level: true,
    });
    columns
}

fn scale_of(columns: &[Column]) -> Scale {
    let totals: Vec<f64> = columns
        .iter()
        .flat_map(|column| [column.before, column.after])
        .collect();
    let extent = extent_of(&totals);
    nice_scale_of(extent, MAX_LINES)
}

fn crossed_count_of(pour: f64, column_count: usize) -> usize {
    let reach = pour * column_count as f64 + 0.0001;
    let crossed = reach.floor();
    let bounded = clamp(crossed, 0.0, column_count as f64);
    bounded as usize
}

fn total_after(columns: &[Column], crossed_count: usize) -> f64 {
    let last_crossed = crossed_count.saturating_sub(1);
    let column = columns.get(last_crossed);
    column.map_or(0.0, |column| column.after)
}

fn standing_of(columns: &[Column], crossed_count: usize) -> String {
    let Some(last_crossed) = crossed_count.checked_sub(1) else {
        return START_LABEL.to_string();
    };
    let Some(column) = columns.get(last_crossed) else {
        return START_LABEL.to_string();
    };
    if last_crossed == 0 {
        return START_LABEL.to_string();
    }
    let last_index = columns.len() - 1;
    if last_crossed == last_index {
        return column.name.to_string();
    }
    let name = column.name.to_lowercase();
    format!("after {name}")
}

fn standings_of(columns: &[Column]) -> Vec<String> {
    (0..=columns.len())
        .map(|crossed| standing_of(columns, crossed))
        .collect()
}

fn fill_offset_of(pour: f64, index: usize, column_count: usize, is_gain: bool) -> f64 {
    let count = column_count as f64;
    let start = index as f64 / count;
    let span = FILL_SPAN / count;
    let end = start + span;
    let crossed = (pour - start) / (end - start);
    let progress = clamp(crossed, 0.0, 1.0);
    let empty = empty_offset_of(is_gain);
    let distance = 0.0 - empty;
    empty + distance * progress
}

fn empty_offset_of(is_gain: bool) -> f64 {
    if is_gain {
        return 100.0;
    }
    -100.0
}

fn fill_style_of(offset: f64) -> Look {
    if offset == 0.0 {
        return Look::new();
    }
    let share = (offset / 100.0) as f32;
    Look::new().translate_y(relative(share))
}

fn fill_looks_of(is_gain: bool) -> Look {
    if is_gain {
        return Look::new()
            .absolute()
            .inset_0()
            .bg(theme().primary)
            .rounded_t(px(4.0));
    }
    Look::new()
        .absolute()
        .inset_0()
        .bg(theme().destructive)
        .rounded_b(px(4.0))
}

fn cursor_style_of(pour: f64) -> Look {
    let percent = (pour * 100.0) as f32;
    Look::new().using(move |look, vars| look.translate_x(vars.cqw(percent)))
}

fn shown_unless(is_hidden: bool) -> Look {
    if is_hidden {
        return Look::new().opacity(0.0);
    }
    Look::new()
}

fn hidden_if(is_hidden: bool) -> Look {
    if is_hidden {
        return Look::new().hidden();
    }
    Look::new()
}

fn change_text_of(change: f64) -> String {
    let amount = change.abs();
    let size = format_usd(amount);
    if change < 0.0 {
        return format!("-{size}");
    }
    format!("+{size}")
}

fn label_top_of(top: f64, height: f64, is_gain: bool) -> f64 {
    if is_gain {
        return top - BAR_LABEL_LIFT;
    }
    let bottom = top + height;
    bottom + BAR_LABEL_DROP
}

fn left_style_of(index: usize) -> Look {
    let centre = column_center_of(index, COLUMN_COUNT);
    let left = relative(centre as f32);
    Look::new().left(left)
}

fn top_style_of(top: f64) -> Look {
    let offset = px(top as f32);
    Look::new().top(offset)
}

fn link_style_of(after_y: f64) -> Look {
    let top = px(after_y as f32);
    let column_width = 100.0 / COLUMN_COUNT as f32;
    Look::new()
        .top(top)
        .using(move |look, vars| look.w(vars.cqw(column_width)))
}

fn bar_box_style_of(top: f64, height: f64) -> Look {
    let offset = px(top as f32);
    let size = px(height as f32);
    Look::new().top(offset).h(size)
}

fn is_crossed_at(index: usize, crossed_count: usize) -> bool {
    let is_start = index == 0;
    let is_passed = index < crossed_count;
    is_start || is_passed
}

fn cell_change_of(column: &Column) -> String {
    if column.is_level {
        return String::new();
    }
    change_text_of(column.change)
}

fn key_target_of(key: &str, crossed_count: usize, column_count: usize) -> Option<usize> {
    let is_forward = key == "ArrowRight" || key == "ArrowUp";
    let is_backward = key == "ArrowLeft" || key == "ArrowDown";
    if is_forward {
        let next = crossed_count + 1;
        return Some(next.min(column_count));
    }
    if is_backward {
        return Some(crossed_count.saturating_sub(1));
    }
    if key == "Home" {
        return Some(0);
    }
    if key == "End" {
        return Some(column_count);
    }
    None
}

fn is_even_index(index: usize) -> bool {
    index.is_multiple_of(2)
}

fn axis_labels_of(columns: &[Column]) -> Vec<AxisLabel> {
    columns
        .iter()
        .enumerate()
        .map(|(index, column)| AxisLabel {
            id: column.id.to_string(),
            text: column.name.to_string(),
            ratio: column_center_of(index, COLUMN_COUNT),
            is_strong: column.is_level,
        })
        .collect()
}

fn alternate_labels_of(labels: &[AxisLabel], wants_even: bool) -> Vec<AxisLabel> {
    labels
        .iter()
        .enumerate()
        .filter(|(index, _)| is_even_index(*index) == wants_even)
        .map(|(_, label)| label.clone())
        .collect()
}

fn rows_of(columns: &[Column]) -> Vec<DataRow> {
    columns
        .iter()
        .map(|column| DataRow {
            id: column.id.to_string(),
            label: column.name.to_string(),
            cells: vec![cell_change_of(column), format_usd(column.after)],
        })
        .collect()
}

fn table_columns() -> Vec<String> {
    vec![
        String::from("Step"),
        String::from("Change"),
        String::from("Total after it"),
    ]
}

fn summary_of(columns: &[Column]) -> String {
    let end_total = columns.last().map_or(MRR_LAST_MONTH, |column| column.after);
    let start_text = format_usd(MRR_LAST_MONTH);
    let end_text = format_usd(end_total);
    let step_count = MRR_STEPS.len();
    format!("{START_LABEL} {start_text}, {END_LABEL} {end_text}, through {step_count} steps.")
}

fn value_text_of(columns: &[Column], crossed_count: usize) -> String {
    let total = total_after(columns, crossed_count);
    let total_text = format_usd(total);
    let standing = standing_of(columns, crossed_count);
    format!("{total_text}, {standing}")
}

fn eased_of(curve: Option<CubicBezier>, progress: f64) -> f64 {
    let Some(curve) = curve else {
        return progress;
    };
    curve.ease(progress)
}

fn glide_value_of(glide: &Glide, progress: f64) -> f64 {
    let eased = eased_of(glide.curve, progress);
    let distance = glide.to - glide.from;
    glide.from + distance * eased
}

const FALLBACK_WIDTH: f64 = 460.0;

fn share_from(event: &PointerEvent, width: f64) -> f64 {
    let offset = event.element_coordinates();
    offset.x / width
}

#[derive(Clone, Copy, PartialEq)]
struct Pour {
    share: Signal<f64>,
    pouring: Signal<Option<Task>>,
    should_reduce_motion: ReadSignal<bool>,
}

impl Pour {
    fn set(&self, value: f64) {
        let share = self.share;
        share.set(value);
    }

    fn stop(&self) {
        let pouring = self.pouring;
        let running = *pouring.peek();
        pouring.set(None);
        let Some(task) = running else {
            return;
        };
        task.cancel();
    }

    fn glide(&self, glide: Glide) {
        let pour = *self;
        let task = spawn(async move {
            pour.play(glide).await;
        });
        let pouring = self.pouring;
        pouring.set(Some(task));
    }

    async fn play(self, glide: Glide) {
        let mut frames = Frames::start();
        while let Some(elapsed) = frames.next().await {
            let progress = elapsed / glide.duration_ms;
            if progress >= 1.0 {
                break;
            }
            let bounded = progress.max(0.0);
            let value = glide_value_of(&glide, bounded);
            self.set(value);
        }
        self.set(glide.to);
    }

    fn pour_to(&self, target: f64, seconds: f64) {
        self.stop();
        if *self.should_reduce_motion.peek() {
            self.set(target);
            return;
        }
        let from = *self.share.peek();
        self.glide(Glide {
            from,
            to: target,
            duration_ms: seconds * 1000.0,
            curve: Some(EASE_OUT_STRONG),
        });
    }

    fn pour_again(&self) {
        self.stop();
        if *self.should_reduce_motion.peek() {
            self.set(1.0);
            return;
        }
        self.set(0.0);
        let seconds = COLUMN_COUNT as f64 * SECONDS_PER_COLUMN;
        self.glide(Glide {
            from: 0.0,
            to: 1.0,
            duration_ms: seconds * 1000.0,
            curve: None,
        });
    }
}

#[track_caller]
fn use_pour(window: &mut Window, cx: &mut App) -> Pour {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    let share = use_signal(window, cx, || 1.0);
    let pouring = use_signal(window, cx, || None::<Task>);
    Pour {
        share,
        pouring,
        should_reduce_motion,
    }
}

struct BarFill {
    key: Key,
    pour: Pour,
    index: usize,
    is_gain: bool,
}

component!(BarFill);

impl BarFill {
    #[track_caller]
    pub fn new(pour: Pour) -> Self {
        Self {
            key: Key::here(),
            pour,
            index: 0,
            is_gain: false,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn is_gain(mut self, is_gain: bool) -> Self {
        self.is_gain = is_gain;
        self
    }
}

impl RenderOnce for BarFill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            pour,
            index,
            is_gain,
            ..
        } = self;

        let share = (pour.share)();
        let offset = fill_offset_of(share, index, COLUMN_COUNT, is_gain);
        div().look(cn([fill_looks_of(is_gain), fill_style_of(offset)]))
    }
}

struct PourCursor {
    key: Key,
    pour: Pour,
    is_poured: bool,
}

component!(PourCursor);

impl PourCursor {
    #[track_caller]
    pub fn new(pour: Pour) -> Self {
        Self {
            key: Key::here(),
            pour,
            is_poured: false,
        }
    }

    pub fn is_poured(mut self, is_poured: bool) -> Self {
        self.is_poured = is_poured;
        self
    }
}

impl RenderOnce for PourCursor {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            pour, is_poured, ..
        } = self;

        let share = (pour.share)();
        div().look(cn([
            cn([cursor_look(), shown_unless(is_poured)]),
            cursor_style_of(share),
        ]))
    }
}

struct BridgeColumn {
    key: Key,
    column: Column,
    index: usize,
    scale: Scale,
    pour: Pour,
    is_crossed: bool,
}

component!(BridgeColumn);

impl BridgeColumn {
    #[track_caller]
    pub fn new(column: Column, scale: Scale, pour: Pour) -> Self {
        Self {
            key: Key::here(),
            column,
            index: 0,
            scale,
            pour,
            is_crossed: false,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn is_crossed(mut self, is_crossed: bool) -> Self {
        self.is_crossed = is_crossed;
        self
    }
}

impl RenderOnce for BridgeColumn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            column,
            index,
            scale,
            pour,
            is_crossed,
            ..
        } = self;

        let domain = scale.domain();
        let before_y = y_of(column.before, domain, PLOT_HEIGHT);
        let after_y = y_of(column.after, domain, PLOT_HEIGHT);
        let top = before_y.min(after_y);
        let height = (after_y - before_y).abs();
        let is_gain = column.change >= 0.0;
        let is_last = index == COLUMN_COUNT - 1;
        let left = left_style_of(index);
        let hidden = shown_unless(!is_crossed);
        let link_looks = cn([link_look(), hidden.clone(), hidden_if(is_last)]);
        if column.is_level {
            let figure_top = after_y - LEVEL_LABEL_LIFT;
            return div()
                .look(cn([Look::new().absolute().top_0().bottom_0().w_0(), left]))
                .child(div().look(cn([link_looks, link_style_of(after_y)])))
                .child(div().look(cn([
                    cn([level_mark_look(), hidden.clone()]),
                    top_style_of(after_y),
                ])))
                .child(
                    div()
                        .look(cn([
                            cn([level_figure_look(), hidden]),
                            top_style_of(figure_top),
                        ]))
                        .child(format_usd(column.after)),
                )
                .into_any_element();
        }
        let label_top = label_top_of(top, height, is_gain);
        div()
            .look(cn([Look::new().absolute().top_0().bottom_0().w_0(), left]))
            .child(div().look(cn([link_looks, link_style_of(after_y)])))
            .child(
                div()
                    .look(cn([bar_frame_look(), bar_box_style_of(top, height)]))
                    .child(BarFill::new(pour).index(index).is_gain(is_gain)),
            )
            .child(
                div()
                    .look(cn([
                        cn([bar_figure_look(), hidden]),
                        top_style_of(label_top),
                    ]))
                    .child(change_text_of(column.change)),
            )
            .into_any_element()
    }
}

struct StepAxis {
    key: Key,
    labels: Vec<AxisLabel>,
}

component!(StepAxis);

impl StepAxis {
    #[track_caller]
    pub fn new(labels: Vec<AxisLabel>) -> Self {
        Self {
            key: Key::here(),
            labels,
        }
    }
}

impl RenderOnce for StepAxis {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { labels, .. } = self;

        let upper = alternate_labels_of(&labels, true);
        let lower = alternate_labels_of(&labels, false);
        div()
            .look(Look::new().mt_2())
            .child(
                CategoryAxis::new(labels)
                    .look(
                        Look::new()
                            .hidden()
                            .at_container(px(512.0), |look| look.block()),
                    )
                    .align(LabelAlign::Center),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .at_container(px(512.0), |look| look.hidden()),
                    )
                    .child(CategoryAxis::new(upper).align(LabelAlign::Center))
                    .child(CategoryAxis::new(lower).align(LabelAlign::Center)),
            )
    }
}

struct Bridge {
    key: Key,
    pour: Pour,
}

component!(Bridge);

impl Bridge {
    #[track_caller]
    pub fn new(pour: Pour) -> Self {
        Self {
            key: Key::here(),
            pour,
        }
    }
}

impl RenderOnce for Bridge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { pour, .. } = self;

        let columns = columns_of();
        let scale = scale_of(&columns);
        let plot_width = use_plot_width(window, cx, FALLBACK_WIDTH);
        let is_dragging = use_signal(window, cx, || false);
        let crossed = use_memo(window, cx, {
            let pour = pour.clone();
            move || {
                let share = (pour.share)();
                crossed_count_of(share, COLUMN_COUNT)
            }
        });
        let crossed_count = crossed();
        let total = total_after(&columns, crossed_count);
        let standing = standing_of(&columns, crossed_count);
        let standings = standings_of(&columns);
        let is_poured = crossed_count == COLUMN_COUNT;
        let value_text = value_text_of(&columns, crossed_count);
        let summary = summary_of(&columns);
        let axis_labels = axis_labels_of(&columns);
        let rows = rows_of(&columns);
        let format_tick = use_callback(window, cx, format_usd);
        let frame_looks = cn([
            Look::new()
                .grid()
                .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                .gap_x_2(),
            Look::new()
                .gap_x_0()
                .at_container(px(320.0), |look| look.gap_x_2()),
        ]);
        let axis_looks = cn([
            Look::new().col_start(1).row_start(1),
            Look::new()
                .hidden()
                .at_container(px(320.0), |look| look.block()),
        ]);
        let plot_looks = cn([
            plot_surface_look(),
            Look::new().col_start(2).row_start(1),
            Look::new().cursor_ew_resize().select_none(),
        ]);
        let plot_height = px(PLOT_HEIGHT as f32);
        let pour_at = {
            let plot_width = plot_width.clone();
            let pour = pour.clone();
            move |event: &PointerEvent| {
                let share = share_from(event, plot_width.width());
                let bounded = clamp(share, 0.0, 1.0);
                pour.set(bounded);
            }
        };
        let start_drag = {
            let is_dragging = is_dragging.clone();
            let pour = pour.clone();
            let pour_at = pour_at.clone();
            move |event: PointerEvent| {
                let button = event.trigger_button();
                let is_primary = button == Some(MouseButton::Left);
                if !is_primary {
                    return;
                }
                pour.stop();
                is_dragging.set(true);
                pour_at(&event);
            }
        };
        let drag = {
            let is_dragging = is_dragging.clone();
            move |event: PointerEvent| {
                if *is_dragging.peek() {
                    pour_at(&event);
                }
            }
        };
        let press_key = {
            let pour = pour.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let crossed_now = *crossed.peek();
                let Some(target) = key_target_of(&key, crossed_now, COLUMN_COUNT) else {
                    return;
                };
                prevent_default();
                let share = target as f64 / COLUMN_COUNT as f64;
                pour.pour_to(share, STEP_SECONDS);
            }
        };
        ChartCard::new()
            .look(Look::new().w_full())
            .title(TITLE)
            .note(NOTE)
            .summary(summary)
            .actions(
                ReplayButton::new()
                    .is_shown(true)
                    .on_replay({
                        let pour = pour.clone();
                        move |_| pour.pour_again()
                    })
                    .label("Pour again")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(total)
                            .format(USD_ROLL_FORMAT),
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
                                    .text(standing)
                                    .labels(standings)
                                    .value(crossed_count as f64),
                            ),
                    ),
            )
            .child(
                div()
                    .look(frame_looks)
                    .child(
                        ValueAxis::new(scale.clone(), move |event| format_tick.call(event))
                            .look(axis_looks)
                            .height(PLOT_HEIGHT),
                    )
                    .child(
                        html::tag()
                            .look(cn([plot_looks, Look::new().h(plot_height)]))
                            .role(Role::Slider)
                            .tabindex(0)
                            .aria_label(PLOT_LABEL)
                            .aria_min_numeric_value(0f64)
                            .aria_max_numeric_value((COLUMN_COUNT) as f64)
                            .aria_numeric_value((crossed_count) as f64)
                            .aria_value(value_text)
                            .captures_pointer(true)
                            .on_pointer_down(start_drag)
                            .on_pointer_move(drag)
                            .on_pointer_up({
                                let is_dragging = is_dragging.clone();
                                move |_| is_dragging.set(false)
                            })
                            .on_pointer_cancel(move |_| is_dragging.set(false))
                            .on_key_down(press_key)
                            .child(GridLines::new(scale.clone()).height(PLOT_HEIGHT))
                            .child(
                                div()
                                    .look(Look::new().pointer_events_none().absolute().inset_0())
                                    .data("aria-hidden", true)
                                    .children(columns.iter().copied().enumerate().map(
                                        |(index, column)| {
                                            BridgeColumn::new(column, scale.clone(), pour)
                                                .key(column.id)
                                                .index(index)
                                                .is_crossed(is_crossed_at(index, crossed_count))
                                        },
                                    ))
                                    .child(PourCursor::new(pour).is_poured(is_poured)),
                            )
                            .child(plot_width.measured.probe()),
                    )
                    .child(
                        div()
                            .look(Look::new().col_start(2).row_start(2).min_w_0())
                            .child(StepAxis::new(axis_labels)),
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
                    .child(HINT),
            )
            .child(DataTable::new(table_columns(), rows).caption(TITLE))
    }
}

pub struct Chart14 {
    key: Key,
}

component!(Chart14);
ndekoui_gpui::default_new!(Chart14);

#[allow(dead_code)]
impl Chart14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pour = use_pour(window, cx);
        let steps = vec![
            AutoplayStep::new(1800.0, {
                let pour = pour.clone();
                move || pour.pour_again()
            }),
            AutoplayStep::new(READ_AFTER_MS, hold),
        ];
        let options = AutoplayOptions::new().loop_after(1200.0);
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(23.0))
                    .w_full()
                    .max_w(rems(34.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(Bridge::new(pour))
            .child(demo.probe())
            .child(kept.probe())
    }
}

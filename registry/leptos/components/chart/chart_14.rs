use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::motion::CubicBezier;
use ndekoui_leptos::number_format::{Currency, Notation, NumberFormatOptions, NumberStyle};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::axis::{AxisLabel, CategoryAxis, GridLines, LabelAlign, TickFormat, ValueAxis};
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::format::{format_usd, js_number, px_of};
use super::parts::path::y_of;
use super::parts::plot::PLOT_SURFACE;
use super::parts::scale::{Scale, clamp, column_center_of, extent_of, nice_scale_of, percent_of};
use super::parts::use_chart_demo::use_chart_demo;
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::replay_button::ReplayButton;

struct BridgeStep {
    id: &'static str,
    name: &'static str,
    /// What the step adds to the total, or takes from it when below zero.
    change: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Column {
    id: &'static str,
    name: &'static str,
    /// The total before and after the column. The first and the last column do not move it.
    before: f64,
    after: f64,
    change: f64,
    is_level: bool,
}

/// A pour from one share of the plot to another, over a duration, eased or even.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Glide {
    from: f64,
    to: f64,
    duration_ms: f64,
    /// `None` for an even pour.
    curve: Option<CubicBezier>,
}

const PLOT_HEIGHT: f64 = 176.0;

const MAX_LINES: f64 = 5.0;

/// A bar fills while the pour crosses this share of its column, then stays full.
const FILL_SPAN: f64 = 0.85;

/// How long the pour takes to cross one column when it is replayed, in seconds.
const SECONDS_PER_COLUMN: f64 = 0.5;

const STEP_SECONDS: f64 = 0.35;

const USD_ROLL_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    notation: Notation::Compact,
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

/// The room above a level for its figure, and above a bar for its change.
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

/// The start, one column per step, and the end.
const COLUMN_COUNT: usize = MRR_STEPS.len() + 2;

/// The pour crosses six columns: the round waits for it, then leaves the full chart to be read.
const POUR_MS: f64 = 6.0 * SECONDS_PER_COLUMN * 1000.0;

const READ_AFTER_MS: f64 = POUR_MS + 2600.0;

const LINK: &str =
    "hairline-t border-foreground/25 absolute left-0 transition-opacity duration-200";

const LEVEL_MARK: &str = "bg-foreground absolute left-0 h-1 w-8 -translate-1/2 rounded-full transition-opacity duration-200";

const LEVEL_FIGURE: &str = "absolute left-0 -translate-x-1/2 text-[11px] font-medium whitespace-nowrap tabular-nums transition-opacity duration-200";

const BAR_FRAME: &str = "absolute left-0 w-6 -translate-x-1/2 overflow-hidden";

const BAR_FIGURE: &str = "text-muted-foreground absolute left-0 -translate-x-1/2 text-[11px] whitespace-nowrap tabular-nums transition-opacity duration-200";

const CURSOR: &str =
    "bg-foreground/25 absolute inset-y-0 left-0 w-px transition-opacity duration-200";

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

/// How many columns the pour has crossed completely.
fn crossed_count_of(pour: f64, column_count: usize) -> usize {
    let reach = pour * column_count as f64 + 0.0001;
    let crossed = reach.floor();
    let bounded = clamp(crossed, 0.0, column_count as f64);
    bounded as usize
}

/// The total once the pour has crossed that many columns.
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

/// Every phrase the standing can read. Given to the roll, its line keeps the widest one, so the
/// words change on each step without its width being animated frame by frame.
fn standings_of(columns: &[Column]) -> Vec<String> {
    (0..=columns.len())
        .map(|crossed| standing_of(columns, crossed))
        .collect()
}

/// How far a fill sits from its bar, in percent of the bar: it waits under a gain and above a
/// loss before the pour reaches it, and is in place once the pour has crossed its share.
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

/// Where the fill waits before the pour reaches its bar: under a gain, above a loss.
fn empty_offset_of(is_gain: bool) -> f64 {
    if is_gain {
        return 100.0;
    }
    -100.0
}

/// The fill's offset as motion writes it: no transform once it is in place.
fn fill_style_of(offset: f64) -> String {
    if offset == 0.0 {
        return String::from("transform:none");
    }
    let percent = js_number(offset);
    format!("transform:translateY({percent}%)")
}

fn fill_classes_of(is_gain: bool) -> &'static str {
    if is_gain {
        return "absolute inset-0 bg-primary rounded-t-[4px]";
    }
    "absolute inset-0 bg-destructive rounded-b-[4px]"
}

fn cursor_style_of(pour: f64) -> String {
    let percent = js_number(pour * 100.0);
    format!("transform:translateX({percent}cqw)")
}

fn shown_unless(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "opacity-0";
    }
    ""
}

fn hidden_if(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "hidden";
    }
    ""
}

fn change_text_of(change: f64) -> String {
    let amount = change.abs();
    let size = format_usd(amount);
    if change < 0.0 {
        return format!("-{size}");
    }
    format!("+{size}")
}

/// A gain is labelled above its bar and a loss under it: on the side the bar points to.
fn label_top_of(top: f64, height: f64, is_gain: bool) -> f64 {
    if is_gain {
        return top - BAR_LABEL_LIFT;
    }
    let bottom = top + height;
    bottom + BAR_LABEL_DROP
}

fn left_style_of(index: usize) -> String {
    let centre = column_center_of(index, COLUMN_COUNT);
    let left = percent_of(centre);
    format!("left:{left}")
}

fn top_style_of(top: f64) -> String {
    let offset = px_of(top);
    format!("top:{offset}")
}

/// The line from a column to the next, at the height of the total after it.
fn link_style_of(after_y: f64) -> String {
    let top = px_of(after_y);
    let column_width = 100.0 / COLUMN_COUNT as f64;
    let width = js_number(column_width);
    format!("top:{top};width:{width}cqw")
}

fn bar_box_style_of(top: f64, height: f64) -> String {
    let offset = px_of(top);
    let size = px_of(height);
    format!("top:{offset};height:{size}")
}

/// The first column is where the pour starts from: its level is there before anything is poured.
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

/// How many columns to have crossed after a key: one more, one fewer, none or all of them.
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

/// Every other label, from the first or from the second.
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

/// Where a pour stands at this point of its glide.
fn glide_value_of(glide: &Glide, progress: f64) -> f64 {
    let eased = eased_of(glide.curve, progress);
    let distance = glide.to - glide.from;
    glide.from + distance * eased
}

fn plot_of(event: &PointerEvent) -> Option<Element> {
    let target = event.current_target()?;
    target.dyn_into::<Element>().ok()
}

/// The share of the plot under the pointer, from its left edge.
fn share_from(event: &PointerEvent) -> Option<f64> {
    let plot = plot_of(event)?;
    let rect = plot.get_bounding_client_rect();
    let offset = event.client_x() as f64 - rect.left();
    let share = offset / rect.width();
    Some(share)
}

/// How far the total has been poured across the plot, shared with the demonstration, which pours
/// it again from outside as React's handle does.
#[derive(Clone, Copy)]
struct Pour {
    /// From 0, nothing poured, to 1, every column crossed.
    share: RwSignal<f64>,
    /// Counts the pours, so a stopped one leaves its frames alone.
    run: StoredValue<u64>,
    should_reduce_motion: Signal<bool>,
}

impl Pour {
    fn stop(&self) {
        self.run.update_value(|run| *run += 1);
    }

    fn glide(&self, glide: Glide) {
        let run = self.run.get_value();
        let started_at = now_ms();
        play_pour(*self, run, started_at, glide);
    }

    fn pour_to(&self, target: f64, seconds: f64) {
        self.stop();
        if self.should_reduce_motion.get_untracked() {
            self.share.set(target);
            return;
        }
        let from = self.share.get_untracked();
        self.glide(Glide {
            from,
            to: target,
            duration_ms: seconds * 1000.0,
            curve: Some(EASE_OUT_STRONG),
        });
    }

    /// Empties the chart and pours the total across it again.
    fn pour_again(&self) {
        self.stop();
        if self.should_reduce_motion.get_untracked() {
            self.share.set(1.0);
            return;
        }
        self.share.set(0.0);
        let seconds = COLUMN_COUNT as f64 * SECONDS_PER_COLUMN;
        self.glide(Glide {
            from: 0.0,
            to: 1.0,
            duration_ms: seconds * 1000.0,
            curve: None,
        });
    }
}

/// One frame of a pour, then the next, until it arrives or a newer pour takes over.
fn play_pour(pour: Pour, run: u64, started_at: f64, glide: Glide) {
    request_animation_frame(move || {
        let current = pour.run.try_get_value();
        let is_current = current == Some(run);
        if !is_current {
            return;
        }
        let elapsed = now_ms() - started_at;
        let progress = elapsed / glide.duration_ms;
        if progress >= 1.0 {
            pour.share.set(glide.to);
            return;
        }
        let bounded = progress.max(0.0);
        let value = glide_value_of(&glide, bounded);
        pour.share.set(value);
        play_pour(pour, run, started_at, glide);
    });
}

/// At rest the pour is whole and every bar full, which is the picture before any script runs.
fn use_pour() -> Pour {
    let should_reduce_motion = use_prefers_reduced_motion();
    Pour {
        share: RwSignal::new(1.0),
        run: StoredValue::new(0),
        should_reduce_motion,
    }
}

/// A level is a mark at the height of the total. A step is a bar that floats from the total
/// before it to the total after it, filled as the pour crosses it.
#[component]
fn BridgeColumn(
    column: Column,
    index: usize,
    scale: Scale,
    pour: Pour,
    #[prop(into)] is_crossed: Signal<bool>,
) -> impl IntoView {
    let domain = scale.domain();
    let before_y = y_of(column.before, domain, PLOT_HEIGHT);
    let after_y = y_of(column.after, domain, PLOT_HEIGHT);
    let top = before_y.min(after_y);
    let height = (after_y - before_y).abs();
    let is_gain = column.change >= 0.0;
    let is_last = index == COLUMN_COUNT - 1;
    let left = left_style_of(index);
    let hidden = move || shown_unless(!is_crossed.get());
    let link_classes = move || cn(&[LINK, hidden(), hidden_if(is_last)]);
    let link = view! { <span class=link_classes style=link_style_of(after_y)></span> };
    if column.is_level {
        let mark_classes = move || cn(&[LEVEL_MARK, hidden()]);
        let figure_classes = move || cn(&[LEVEL_FIGURE, hidden()]);
        let figure_top = after_y - LEVEL_LABEL_LIFT;
        return view! {
            <div class="absolute inset-y-0 w-0" style=left>
                {link}
                <span class=mark_classes style=top_style_of(after_y)></span>
                <span class=figure_classes style=top_style_of(figure_top)>
                    {format_usd(column.after)}
                </span>
            </div>
        }
        .into_any();
    }
    let fill_style = move || {
        let offset = fill_offset_of(pour.share.get(), index, COLUMN_COUNT, is_gain);
        fill_style_of(offset)
    };
    let figure_classes = move || cn(&[BAR_FIGURE, hidden()]);
    let label_top = label_top_of(top, height, is_gain);
    view! {
        <div class="absolute inset-y-0 w-0" style=left>
            {link}
            <span class=BAR_FRAME style=bar_box_style_of(top, height)>
                <span class=fill_classes_of(is_gain) style=fill_style></span>
            </span>
            <span class=figure_classes style=top_style_of(label_top)>
                {change_text_of(column.change)}
            </span>
        </div>
    }
    .into_any()
}

/// The names under the bars. On a piece too narrow for them side by side, every other name drops
/// to a second row, so each one has the room of two columns; the hidden table keeps them all in
/// order.
#[component]
fn StepAxis(labels: Vec<AxisLabel>) -> impl IntoView {
    let upper = alternate_labels_of(&labels, true);
    let lower = alternate_labels_of(&labels, false);
    view! {
        <div class="mt-2">
            <CategoryAxis labels=labels align=LabelAlign::Center class="hidden @lg:block" />
            <div class="flex flex-col gap-0.5 @lg:hidden">
                <CategoryAxis labels=upper align=LabelAlign::Center />
                <CategoryAxis labels=lower align=LabelAlign::Center />
            </div>
        </div>
    }
}

/// Last month's recurring revenue poured across the steps that moved it, to this month's. A person
/// drags across the plot or uses the arrow keys to pour it; Pour again replays it.
#[component]
fn Bridge(pour: Pour) -> impl IntoView {
    let columns = StoredValue::new(columns_of());
    let scale = columns.with_value(|columns| scale_of(columns));
    let dragging = StoredValue::new(false);
    let crossed_count = Memo::new(move |_| crossed_count_of(pour.share.get(), COLUMN_COUNT));
    let total = Signal::derive(move || {
        let crossed = crossed_count.get();
        columns.with_value(|columns| total_after(columns, crossed))
    });
    let standing = Signal::derive(move || {
        let crossed = crossed_count.get();
        columns.with_value(|columns| standing_of(columns, crossed))
    });
    let standings = columns.with_value(|columns| standings_of(columns));
    let rolled_count = Signal::derive(move || crossed_count.get() as f64);
    let is_poured = move || crossed_count.get() == COLUMN_COUNT;
    let value_now = move || crossed_count.get().to_string();
    let value_text = move || {
        let crossed = crossed_count.get();
        columns.with_value(|columns| value_text_of(columns, crossed))
    };
    let summary = columns.with_value(|columns| summary_of(columns));
    let axis_labels = columns.with_value(|columns| axis_labels_of(columns));
    let rows = columns.with_value(|columns| rows_of(columns));
    let format_tick: TickFormat = format_usd;
    let frame_classes = cn(&[
        "grid grid-cols-[auto_minmax(0,1fr)] gap-x-2",
        "gap-x-0 @xs:gap-x-2",
    ]);
    let axis_classes = cn(&["col-start-1 row-start-1", "hidden @xs:block"]);
    let plot_classes = cn(&[
        PLOT_SURFACE,
        "col-start-2 row-start-1",
        "cursor-ew-resize touch-pan-y select-none",
    ]);
    let plot_height = px_of(PLOT_HEIGHT);
    let plot_style = format!("height:{plot_height}");
    let value_max = COLUMN_COUNT.to_string();
    let cursor_classes = move || cn(&[CURSOR, shown_unless(is_poured())]);
    let cursor_style = move || cursor_style_of(pour.share.get());
    let pour_at = move |event: &PointerEvent| {
        let Some(share) = share_from(event) else {
            return;
        };
        let bounded = clamp(share, 0.0, 1.0);
        pour.share.set(bounded);
    };
    let start_drag = move |event: PointerEvent| {
        if event.button() != 0 {
            return;
        }
        pour.stop();
        if let Some(plot) = plot_of(&event) {
            let _ = plot.set_pointer_capture(event.pointer_id());
        }
        dragging.set_value(true);
        pour_at(&event);
    };
    let drag = move |event: PointerEvent| {
        if dragging.get_value() {
            pour_at(&event);
        }
    };
    let end_drag = move |_: PointerEvent| dragging.set_value(false);
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        let crossed = crossed_count.get_untracked();
        let Some(target) = key_target_of(&key, crossed, COLUMN_COUNT) else {
            return;
        };
        event.prevent_default();
        let share = target as f64 / COLUMN_COUNT as f64;
        pour.pour_to(share, STEP_SECONDS);
    };
    let column_scale = scale.clone();
    let marks = move || {
        columns.with_value(|columns| {
            columns
                .iter()
                .enumerate()
                .map(|(index, column)| {
                    let is_crossed =
                        Signal::derive(move || is_crossed_at(index, crossed_count.get()));
                    view! {
                        <BridgeColumn
                            column=*column
                            index=index
                            scale=column_scale.clone()
                            pour=pour
                            is_crossed=is_crossed
                        />
                    }
                })
                .collect_view()
        })
    };
    let actions = move || {
        view! {
            <ReplayButton
                is_shown=true
                on_replay=move |_: ()| pour.pour_again()
                label="Pour again"
            />
        }
    };
    view! {
        <ChartCard title=TITLE note=NOTE summary=summary actions=actions class="w-full">
            <div class="flex flex-col gap-0.5">
                <MotionNumber
                    value=total
                    format=USD_ROLL_FORMAT
                    class="text-2xl leading-8 font-semibold"
                />
                <p class="text-muted-foreground text-xs">
                    <WordRoll text=standing labels=standings value=rolled_count />
                </p>
            </div>
            <div class=frame_classes>
                <ValueAxis
                    scale=scale.clone()
                    height=PLOT_HEIGHT
                    format=format_tick
                    class=axis_classes
                />
                <div
                    role="slider"
                    tabindex="0"
                    aria-label=PLOT_LABEL
                    class=plot_classes
                    style=plot_style
                    aria-orientation="horizontal"
                    aria-valuemin="0"
                    aria-valuemax=value_max
                    aria-valuenow=value_now
                    aria-valuetext=value_text
                    on:pointerdown=start_drag
                    on:pointermove=drag
                    on:pointerup=end_drag
                    on:pointercancel=end_drag
                    on:keydown=press_key
                >
                    <GridLines scale=scale.clone() height=PLOT_HEIGHT />
                    <div aria-hidden="true" class="pointer-events-none absolute inset-0">
                        {marks}
                        <span class=cursor_classes style=cursor_style></span>
                    </div>
                </div>
                <div class="col-start-2 row-start-2 min-w-0">
                    <StepAxis labels=axis_labels />
                </div>
            </div>
            <p class="text-muted-foreground text-xs">{HINT}</p>
            <DataTable caption=TITLE columns=table_columns() rows=rows />
        </ChartCard>
    }
    .into_any()
}

/// Monthly recurring revenue from last month to this one. A demonstration pours the total across
/// the steps, then leaves the full chart to be read, until a person takes over.
#[component]
pub fn Chart14() -> impl IntoView {
    let pour = use_pour();
    let steps = vec![
        AutoplayStep::new(1800.0, move || pour.pour_again()),
        AutoplayStep::new(READ_AFTER_MS, hold),
    ];
    let options = AutoplayOptions::new().loop_after(1200.0);
    let demo = use_chart_demo(steps, options);
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[23rem] w-full max-w-[34rem]">
            <Bridge pour=pour />
        </div>
    }
}

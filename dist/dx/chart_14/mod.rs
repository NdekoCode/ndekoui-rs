use dioxus::core::Task;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::motion::CubicBezier;
use ndekoui_dioxus::number_format::{Currency, Notation, NumberFormatOptions, NumberStyle};
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use self::parts::axis::{AxisLabel, CategoryAxis, GridLines, LabelAlign, ValueAxis};
use self::parts::chart_card::ChartCard;
use self::parts::data_table::{DataRow, DataTable};
use self::parts::format::{format_usd, js_number, px_of};
use self::parts::path::y_of;
use self::parts::plot::PLOT_SURFACE;
use self::parts::scale::{Scale, clamp, column_center_of, extent_of, nice_scale_of, percent_of};
use self::parts::use_chart_demo::use_chart_demo;
use self::parts::use_plot_width::use_plot_width;
use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::hold;
use crate::components::motion_presets::EASE_OUT_STRONG;
use crate::components::replay_button::ReplayButton;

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

/// The width the plot is laid out with before it is measured.
const FALLBACK_WIDTH: f64 = 460.0;

/// Keeps the pointer on the plot while the pour is dragged, even past its edges, as
/// `setPointerCapture` does in React.
const CAPTURE: &str = r#"
const point = document.elementFromPoint(__X__, __Y__);
const plot = point?.closest('[role="slider"]');
try {
  plot?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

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

/// The share of the plot under the pointer, from its left edge: every layer inside lets the
/// pointer through, so the plot is the target.
fn share_from(event: &PointerEvent, width: f64) -> f64 {
    let offset = event.element_coordinates();
    offset.x / width
}

/// How far the total has been poured across the plot, shared with the demonstration, which pours
/// it again from outside as React's handle does.
#[derive(Clone, Copy, PartialEq)]
struct Pour {
    /// From 0, nothing poured, to 1, every column crossed.
    share: Signal<f64>,
    pouring: Signal<Option<Task>>,
    should_reduce_motion: ReadSignal<bool>,
}

impl Pour {
    fn set(&self, value: f64) {
        let mut share = self.share;
        share.set(value);
    }

    fn stop(&self) {
        let mut pouring = self.pouring;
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
        let mut pouring = self.pouring;
        pouring.set(Some(task));
    }

    /// The pour on the page's frames, until it arrives.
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

    /// Empties the chart and pours the total across it again.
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

/// At rest the pour is whole and every bar full, which is the picture before any script runs.
fn use_pour() -> Pour {
    let should_reduce_motion = use_prefers_reduced_motion();
    let share = use_signal(|| 1.0);
    let pouring = use_signal(|| None::<Task>);
    Pour {
        share,
        pouring,
        should_reduce_motion,
    }
}

/// The fill follows the pour in its own component, so a frame of the pour redraws this element
/// alone and not the whole plot.
#[component]
fn BarFill(pour: Pour, index: usize, is_gain: bool) -> Element {
    let share = (pour.share)();
    let offset = fill_offset_of(share, index, COLUMN_COUNT, is_gain);
    rsx! {
        span { class: fill_classes_of(is_gain), style: fill_style_of(offset) }
    }
}

/// The line that shows how far the pour has gone, hidden once it has crossed every column.
#[component]
fn PourCursor(pour: Pour, is_poured: bool) -> Element {
    let share = (pour.share)();
    rsx! {
        span {
            class: cn(&[CURSOR, shown_unless(is_poured)]),
            style: cursor_style_of(share),
        }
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
    is_crossed: bool,
) -> Element {
    let domain = scale.domain();
    let before_y = y_of(column.before, domain, PLOT_HEIGHT);
    let after_y = y_of(column.after, domain, PLOT_HEIGHT);
    let top = before_y.min(after_y);
    let height = (after_y - before_y).abs();
    let is_gain = column.change >= 0.0;
    let is_last = index == COLUMN_COUNT - 1;
    let left = left_style_of(index);
    let hidden = shown_unless(!is_crossed);
    let link_classes = cn(&[LINK, hidden, hidden_if(is_last)]);
    if column.is_level {
        let figure_top = after_y - LEVEL_LABEL_LIFT;
        return rsx! {
            div { class: "absolute inset-y-0 w-0", style: left,
                span { class: link_classes, style: link_style_of(after_y) }
                span {
                    class: cn(&[LEVEL_MARK, hidden]),
                    style: top_style_of(after_y),
                }
                span {
                    class: cn(&[LEVEL_FIGURE, hidden]),
                    style: top_style_of(figure_top),
                    {format_usd(column.after)}
                }
            }
        };
    }
    let label_top = label_top_of(top, height, is_gain);
    rsx! {
        div { class: "absolute inset-y-0 w-0", style: left,
            span { class: link_classes, style: link_style_of(after_y) }
            span { class: BAR_FRAME, style: bar_box_style_of(top, height),
                BarFill { pour, index, is_gain }
            }
            span {
                class: cn(&[BAR_FIGURE, hidden]),
                style: top_style_of(label_top),
                {change_text_of(column.change)}
            }
        }
    }
}

/// The names under the bars. On a piece too narrow for them side by side, every other name drops
/// to a second row, so each one has the room of two columns; the hidden table keeps them all in
/// order.
#[component]
fn StepAxis(labels: Vec<AxisLabel>) -> Element {
    let upper = alternate_labels_of(&labels, true);
    let lower = alternate_labels_of(&labels, false);
    rsx! {
        div { class: "mt-2",
            CategoryAxis {
                labels,
                align: LabelAlign::Center,
                class: "hidden @lg:block",
            }
            div { class: "flex flex-col gap-0.5 @lg:hidden",
                CategoryAxis { labels: upper, align: LabelAlign::Center }
                CategoryAxis { labels: lower, align: LabelAlign::Center }
            }
        }
    }
}

/// Last month's recurring revenue poured across the steps that moved it, to this month's. A person
/// drags across the plot or uses the arrow keys to pour it; Pour again replays it.
#[component]
fn Bridge(pour: Pour) -> Element {
    let columns = columns_of();
    let scale = scale_of(&columns);
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let mut is_dragging = use_signal(|| false);
    // Read through a memo, so the frames of a pour redraw the chart only when a column is crossed.
    let crossed = use_memo(move || {
        let share = (pour.share)();
        crossed_count_of(share, COLUMN_COUNT)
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
    let format_tick = use_callback(format_usd);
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
    let pour_at = move |event: &PointerEvent| {
        let share = share_from(event, plot_width.width());
        let bounded = clamp(share, 0.0, 1.0);
        pour.set(bounded);
    };
    let start_drag = move |event: PointerEvent| {
        let button = event.trigger_button();
        let is_primary = button == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        pour.stop();
        capture_pointer(&event);
        is_dragging.set(true);
        pour_at(&event);
    };
    let drag = move |event: PointerEvent| {
        if *is_dragging.peek() {
            pour_at(&event);
        }
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let crossed_now = *crossed.peek();
        let Some(target) = key_target_of(&key, crossed_now, COLUMN_COUNT) else {
            return;
        };
        event.prevent_default();
        let share = target as f64 / COLUMN_COUNT as f64;
        pour.pour_to(share, STEP_SECONDS);
    };
    rsx! {
        ChartCard {
            title: TITLE,
            note: NOTE,
            summary,
            actions: rsx! {
                ReplayButton {
                    is_shown: true,
                    on_replay: move |_| pour.pour_again(),
                    label: "Pour again",
                }
            },
            class: "w-full",
            div { class: "flex flex-col gap-0.5",
                MotionNumber {
                    value: total,
                    format: USD_ROLL_FORMAT,
                    class: "text-2xl leading-8 font-semibold",
                }
                p { class: "text-muted-foreground text-xs",
                    WordRoll {
                        text: standing,
                        labels: standings,
                        value: crossed_count as f64,
                    }
                }
            }
            div { class: frame_classes,
                ValueAxis {
                    scale: scale.clone(),
                    height: PLOT_HEIGHT,
                    format: format_tick,
                    class: axis_classes,
                }
                div {
                    role: "slider",
                    tabindex: "0",
                    "aria-label": PLOT_LABEL,
                    class: plot_classes,
                    style: "height:{plot_height}",
                    "aria-orientation": "horizontal",
                    "aria-valuemin": "0",
                    "aria-valuemax": "{COLUMN_COUNT}",
                    "aria-valuenow": "{crossed_count}",
                    "aria-valuetext": value_text,
                    onresize: move |event| plot_width.measure(event),
                    onpointerdown: start_drag,
                    onpointermove: drag,
                    onpointerup: move |_| is_dragging.set(false),
                    onpointercancel: move |_| is_dragging.set(false),
                    onkeydown: press_key,
                    GridLines { scale: scale.clone(), height: PLOT_HEIGHT }
                    div {
                        "aria-hidden": "true",
                        class: "pointer-events-none absolute inset-0",
                        for (index, column) in columns.iter().copied().enumerate() {
                            BridgeColumn {
                                key: "{column.id}",
                                column,
                                index,
                                scale: scale.clone(),
                                pour,
                                is_crossed: is_crossed_at(index, crossed_count),
                            }
                        }
                        PourCursor { pour, is_poured }
                    }
                }
                div { class: "col-start-2 row-start-2 min-w-0",
                    StepAxis { labels: axis_labels }
                }
            }
            p { class: "text-muted-foreground text-xs", {HINT} }
            DataTable { caption: TITLE, columns: table_columns(), rows }
        }
    }
}

/// Monthly recurring revenue from last month to this one. A demonstration pours the total across
/// the steps, then leaves the full chart to be read, until a person takes over.
#[component]
pub fn Chart14() -> Element {
    let pour = use_pour();
    let steps = vec![
        AutoplayStep::new(1800.0, move || pour.pour_again()),
        AutoplayStep::new(READ_AFTER_MS, hold),
    ];
    let options = AutoplayOptions::new().loop_after(1200.0);
    let (demo, kept) = use_chart_demo(steps, options);
    rsx! {
        div {
            class: "flex min-h-[23rem] w-full max-w-[34rem]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            Bridge { pour }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

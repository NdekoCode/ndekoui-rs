use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;

use super::parts::axis::{AxisLabel, CategoryAxis, LABEL_ROOM_PX};
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps};
use super::parts::format::{format_count, js_number, js_round};
use super::parts::plot::plot_surface_look;
use super::parts::scale::{positions_to, sum_of};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_step_drag::{Placement, use_step_drag};

#[derive(Clone, Copy, Debug, PartialEq)]
struct HistogramBin {
    from: f64,
    to: f64,
    count: f64,
}

const DOT_PX: f64 = 10.0;

const DOT_GAP_PX: f64 = 2.0;

const DOT_PITCH_PX: f64 = DOT_PX + DOT_GAP_PX;

const PIN_ROOM_PX: f64 = 28.0;

const STAGGER_MS: usize = 30;

const LABEL_STEPS: [usize; 2] = [4, 8];

const WIDEST_LABEL_STEP: usize = 16;

const FALLBACK_WIDTH: f64 = 420.0;

fn dot_look() -> Look {
    Look::new()
        .size_2p5()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::OutStrong)
}

fn pin_label_look() -> Look {
    Look::new()
        .bg(theme().foreground)
        .text_color(theme().background)
        .absolute()
        .top_0()
        .left_0()
        .flex()
        .h_5()
        .w_fit()
        .items_center()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
}

const TITLE: &str = "Response time";

const UNIT: &str = "ms";

const NOUN: &str = "requests";

const PER_DOT: f64 = 20.0;

const BIN_WIDTH_MS: f64 = 100.0;

const REQUEST_COUNTS: [f64; 16] = [
    20.0, 60.0, 140.0, 200.0, 220.0, 180.0, 140.0, 120.0, 100.0, 80.0, 60.0, 60.0, 40.0, 40.0,
    20.0, 20.0,
];

const RESTING_EDGE: usize = 8;

const STRICT_EDGE: usize = 5;

const LOOSE_EDGE: usize = 12;

fn bins_of() -> Vec<HistogramBin> {
    REQUEST_COUNTS
        .iter()
        .enumerate()
        .map(|(index, count)| {
            let from = index as f64 * BIN_WIDTH_MS;
            let to = from + BIN_WIDTH_MS;
            HistogramBin {
                from,
                to,
                count: *count,
            }
        })
        .collect()
}

fn label_step_for(bin_count: usize, plot_width: f64) -> usize {
    for step in LABEL_STEPS {
        let gap_count = bin_count / step;
        let label_count = gap_count + 1;
        let room = plot_width / label_count as f64;
        if room >= LABEL_ROOM_PX {
            return step;
        }
    }
    WIDEST_LABEL_STEP
}

fn dot_count_of(bin: &HistogramBin, per_dot: f64) -> usize {
    let dots = bin.count / per_dot;
    js_round(dots) as usize
}

fn tallest_of(bins: &[HistogramBin], per_dot: f64) -> usize {
    let mut tallest = 1;
    for bin in bins {
        let dots = dot_count_of(bin, per_dot);
        tallest = tallest.max(dots);
    }
    tallest
}

fn edge_value_of(bins: &[HistogramBin], edge: usize) -> f64 {
    if let Some(bin) = bins.get(edge) {
        return bin.from;
    }
    let last = bins.last();
    last.map_or(0.0, |last| last.to)
}

fn count_past(bins: &[HistogramBin], edge: usize) -> f64 {
    let past = bins.get(edge..).unwrap_or_default();
    let counts: Vec<f64> = past.iter().map(|bin| bin.count).collect();
    sum_of(&counts)
}

fn distance_from_pin(column: usize, edge: usize) -> usize {
    if column >= edge {
        return column - edge;
    }
    let last_before = edge - 1;
    last_before - column
}

fn dot_tone_of(is_past_target: bool) -> Look {
    if is_past_target {
        return Look::new().bg(theme().destructive);
    }
    Look::new().bg(theme().primary)
}

fn label_text_of(value: String, unit: &str, is_last: bool) -> String {
    if is_last {
        return format!("{value}{unit}");
    }
    value
}

fn axis_labels_of(bins: &[HistogramBin], unit: &str, plot_width: f64) -> Vec<AxisLabel> {
    let edge_count = bins.len() + 1;
    let step = label_step_for(bins.len(), plot_width);
    (0..edge_count)
        .filter(|edge| edge.is_multiple_of(step))
        .map(|edge| {
            let edge_value = edge_value_of(bins, edge);
            let value = format_count(edge_value);
            let is_last = edge == bins.len();
            AxisLabel {
                id: edge.to_string(),
                text: label_text_of(value, unit, is_last),
                ratio: edge as f64 / bins.len() as f64,
                is_strong: false,
            }
        })
        .collect()
}

fn range_text_of(bin: &HistogramBin, unit: &str) -> String {
    let from = format_count(bin.from);
    let to = format_count(bin.to);
    format!("{from} to {to}{unit}")
}

fn standing_of(is_past_target: bool) -> &'static str {
    if is_past_target {
        return "Slower than the target";
    }
    "Within the target"
}

struct DotColumn {
    key: Key,
    dot_count: usize,
    is_past_target: bool,
    distance: usize,
}

component!(DotColumn);

impl DotColumn {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            dot_count: 0,
            is_past_target: false,
            distance: 0,
        }
    }

    pub fn dot_count(mut self, dot_count: usize) -> Self {
        self.dot_count = dot_count;
        self
    }

    pub fn is_past_target(mut self, is_past_target: bool) -> Self {
        self.is_past_target = is_past_target;
        self
    }

    pub fn distance(mut self, distance: usize) -> Self {
        self.distance = distance;
        self
    }
}

impl RenderOnce for DotColumn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            dot_count,
            is_past_target,
            distance,
            ..
        } = self;

        let looks = cn([dot_look(), dot_tone_of(is_past_target)]);
        let delay_ms = distance * STAGGER_MS;
        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_1()
                    .flex_col_reverse()
                    .items_center()
                    .gap_0p5(),
            )
            .children((0..dot_count).map(|dot| {
                div().id(dot).look(cn([
                    looks.clone(),
                    Look::new().transition_delay(delay_ms as u64),
                ]))
            }))
    }
}

struct DotHistogram {
    key: Key,
    target_edge: usize,
    on_target_edge_change: Callback<usize>,
}

component!(DotHistogram);

impl DotHistogram {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            target_edge: 0,
            on_target_edge_change: Callback::new(|_| {}),
        }
    }

    pub fn target_edge(mut self, target_edge: usize) -> Self {
        self.target_edge = target_edge;
        self
    }

    pub fn on_target_edge_change(
        mut self,
        on_target_edge_change: impl Fn(usize) + 'static,
    ) -> Self {
        self.on_target_edge_change = Callback::new(on_target_edge_change);
        self
    }
}

impl RenderOnce for DotHistogram {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            target_edge,
            on_target_edge_change,
            ..
        } = self;

        let bins = use_hook(window, cx, bins_of);
        let bin_total = bins.len();
        let plot_width = use_plot_width(window, cx, FALLBACK_WIDTH);
        let bin_count = bin_total.max(1);
        let edge = target_edge.min(bin_total);
        let drag = use_step_drag(
            window,
            cx,
            bin_total + 1,
            edge,
            on_target_edge_change,
            Placement::Edges,
        );
        let tallest = tallest_of(&bins, PER_DOT);
        let columns_height = tallest as f64 * DOT_PITCH_PX;
        let plot_height = columns_height + PIN_ROOM_PX;
        let counts: Vec<f64> = bins.iter().map(|bin| bin.count).collect();
        let counted = sum_of(&counts);
        let total = counted.max(1.0);
        let slow_count = count_past(&bins, edge);
        let slow_share = slow_count / total;
        let slow_percent = js_round(slow_share * 100.0);
        let edge_value = edge_value_of(&bins, edge);
        let target_value = format_count(edge_value);
        let target_text = format!("{target_value}{UNIT}");
        let percent_text = js_number(slow_percent);
        let sentence = format!("{percent_text}% of {NOUN} are slower than {target_text}");
        let per_dot = js_number(PER_DOT);
        let summary = format!("{sentence}. One dot is {per_dot} {NOUN}.");
        let pin_ratio = edge as f64 / bin_count as f64;
        let pin_ratio = pin_ratio as f32;
        let pin_percent = pin_ratio * 100.0;
        let rows: Vec<DataRow> = bins
            .iter()
            .enumerate()
            .map(|(column, bin)| DataRow {
                id: js_number(bin.from),
                label: range_text_of(bin, UNIT),
                cells: vec![
                    format_count(bin.count),
                    standing_of(column >= edge).to_string(),
                ],
            })
            .collect();
        let axis_labels = axis_labels_of(&bins, UNIT, plot_width.width());
        let slider_looks = cn([
            plot_surface_look(),
            Look::new()
                .flex()
                .cursor_ew_resize()
                .items_end()
                .select_none(),
        ]);
        let slider_height = px(plot_height as f32);
        let columns = vec![
            "Range".to_string(),
            NOUN.to_string(),
            "Against the target".to_string(),
        ];
        ChartCard::new()
            .look(Look::new().w_full())
            .title(TITLE)
            .note("Illustrative")
            .summary(summary)
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_baseline().gap_x_1p5())
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(slow_percent)
                            .suffix("%"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(format!("of {NOUN} are slower than "))
                            .child(
                                WordRoll::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .text(target_text.clone())
                                    .value(edge as f64),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        html::tag()
                            .look(
                                cn([
                                    slider_looks,
                                    Look::new().h(slider_height),
                                ]),
                            )
                            .role(Role::Slider)
                            .tabindex(0)
                            .aria_label(format!("Target, in {UNIT}"))
                            .aria_min_numeric_value(0f64)
                            .aria_max_numeric_value((bin_total) as f64)
                            .aria_numeric_value((edge) as f64)
                            .aria_value(sentence)
                            .on_mounted({
                                let drag = drag.clone();
                                move |event| drag.mount(event)
                            })
                            .captures_pointer(true)
                            .on_pointer_down({
                                let drag = drag.clone();
                                move |event| drag.start_drag(event)
                            })
                            .on_pointer_move({
                                let drag = drag.clone();
                                move |event| drag.drag(event)
                            })
                            .on_pointer_up({
                                let drag = drag.clone();
                                move |_| drag.end_drag()
                            })
                            .on_pointer_cancel({
                                let drag = drag.clone();
                                move |_| drag.cancel_drag()
                            })
                            .on_key_down(move |event| drag.press_key(event))
                            .children(
                                bins
                                    .iter()
                                    .enumerate()
                                    .map(|(column, bin)| {
                                        DotColumn::new()
                                            .key(bin.from.to_string())
                                            .dot_count(dot_count_of(bin, PER_DOT))
                                            .is_past_target(column >= edge)
                                            .distance(distance_from_pin(column, edge))
                                    }),
                            )
                            .child(
                                div()
                                    .look(
                                        cn([
                                            Look::new()
                                                .pointer_events_none()
                                                .absolute()
                                                .top_0()
                                                .bottom_0()
                                                .left_0()
                                                .w_0()
                                                .transition(Moves::MOVE, 150, Curve::OutStrong),
                                            Look::new().using(move |look, vars| {
                                                look.translate_x(vars.cqw(pin_percent))
                                            }),
                                        ]),
                                    )
                                    .data("aria-hidden", true)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground)
                                                    .absolute()
                                                    .top_0()
                                                    .bottom_0()
                                                    .left_0()
                                                    .w_0p5()
                                                    .translate_x(relative(-0.5))
                                                    .rounded_full(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground)
                                                    .ring(px(2.0), theme().card)
                                                    .absolute()
                                                    .bottom_neg_1p5()
                                                    .left_0()
                                                    .size_3()
                                                    .translate_x(relative(-0.5))
                                                    .rounded_full(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                cn([
                                                    pin_label_look(),
                                                    Look::new().translate_x(relative(-pin_ratio)),
                                                ]),
                                            )
                                            .child(target_text),
                                    ),
                            )
                            .child(plot_width.measured.probe()),
                    )
                    .child(
                        div()
                            .look(Look::new().hairline_t().border_color(theme().border))
                            .data("aria-hidden", true),
                    )
                    .child(CategoryAxis::new(axis_labels).look(Look::new().mt_2())),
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
                        format!(
                            "One dot is {per_dot} {NOUN}. Drag the pin, or use the arrow keys, to move the target"
                        ),
                    ),
            )
            .child(DataTable::new(columns, rows).caption(TITLE))
    }
}

pub struct Chart10 {
    key: Key,
}

component!(Chart10);
ndekoui_gpui::default_new!(Chart10);

#[allow(dead_code)]
impl Chart10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let target_edge = use_signal(window, cx, || RESTING_EDGE);
        let set_edge = {
            let target_edge = target_edge.clone();
            move |edge: usize| target_edge.set(edge)
        };
        let to_strict = positions_to(RESTING_EDGE, STRICT_EDGE);
        let to_loose = positions_to(STRICT_EDGE, LOOSE_EDGE);
        let to_resting = positions_to(LOOSE_EDGE, RESTING_EDGE);
        let slow = WalkOptions {
            start_after: 1500,
            step_ms: 260,
        };
        let fast = WalkOptions {
            start_after: 1800,
            step_ms: 110,
        };
        let back = WalkOptions {
            start_after: 1800,
            step_ms: 260,
        };
        let mut steps = walk_steps(&to_strict, set_edge, slow);
        steps.extend(walk_steps(&to_loose, set_edge, fast));
        steps.extend(walk_steps(&to_resting, set_edge, back));
        steps.push(AutoplayStep::new(1400.0, hold));
        let options = AutoplayOptions::new().loop_after(1600.0).on_reset({
            let target_edge = target_edge.clone();
            move || target_edge.set(RESTING_EDGE)
        });
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let change_edge = use_callback(window, cx, set_edge);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(21.5))
                    .w_full()
                    .max_w(rems(30.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                DotHistogram::new()
                    .target_edge(target_edge())
                    .on_target_edge_change(move |event| change_edge.call(event)),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}

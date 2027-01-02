use gpui::Role;
use ndekoui_gpui::css::css_length;
use ndekoui_gpui::motion::CubicBezier;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;
use ndekoui_gpui::{html, paint};

use super::chart_kit::{
    ChartBubble, bubble_align_of, column_center_of, nice_scale, percent_of, px_of, use_active_index,
};

const PLOT_HEIGHT: f64 = 200.0;

const VIEW_WIDTH: f64 = 1000.0;

const VIEW_BOX: &str = "0 0 1000 200";

fn plot_style_look() -> Look {
    Look::new().h(px(200.0))
}

const MAX_LINES: f64 = 4.0;

const PHONE_LABEL_STEP: usize = 3;

const BUBBLE_GAP_PX: f64 = 10.0;

const MOVE_MS: f64 = 300.0;

const MOVE_EASE: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

fn axis_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .translate_x(relative(-0.5))
        .text_size(px(11.0))
        .whitespace_nowrap()
        .tabular()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrendPoint {
    pub axis_label: &'static str,
    pub label: &'static str,
    pub value: f64,
}

fn y_of(value: f64, top: f64) -> f64 {
    let ratio = value / top;
    let height = ratio * PLOT_HEIGHT;
    PLOT_HEIGHT - height
}

fn ys_of(points: &[TrendPoint], top: f64) -> Vec<f64> {
    let mut ys = Vec::new();
    for point in points {
        ys.push(y_of(point.value, top));
    }
    ys
}

fn x_of(index: usize, count: usize) -> f64 {
    let share = column_center_of(index, count);
    share * VIEW_WIDTH
}

fn max_value_of(points: &[TrendPoint]) -> f64 {
    let mut max = f64::NEG_INFINITY;
    for point in points {
        max = max.max(point.value);
    }
    max
}

fn command_of(index: usize, x: f64, y: f64) -> String {
    if index == 0 {
        return format!("M{x:.1} {y:.1}");
    }
    format!("L{x:.1} {y:.1}")
}

fn line_path_of(ys: &[f64]) -> String {
    let count = ys.len();
    let mut commands = Vec::new();
    for (index, y) in ys.iter().enumerate() {
        let x = x_of(index, count);
        commands.push(command_of(index, x, *y));
    }
    commands.join(" ")
}

fn area_path_of(ys: &[f64]) -> String {
    let line = line_path_of(ys);
    let count = ys.len();
    let last_index = count.saturating_sub(1);
    let first_x = x_of(0, count);
    let last_x = x_of(last_index, count);
    format!("{line} L{last_x:.1} {PLOT_HEIGHT} L{first_x:.1} {PLOT_HEIGHT} Z")
}

fn left_of(index: usize, count: usize) -> String {
    let share = column_center_of(index, count);
    percent_of(share)
}

fn is_phone_label(index: usize, count: usize) -> bool {
    let is_last = index + 1 == count;
    let is_on_step = index.is_multiple_of(PHONE_LABEL_STEP);
    is_last || is_on_step
}

fn phone_look_of(index: usize, count: usize) -> Look {
    if is_phone_label(index, count) {
        return Look::new();
    }
    Look::new().hidden().sm(|look| look.block())
}

fn last_look_of(index: usize, count: usize) -> Look {
    let is_last = index + 1 == count;
    if is_last {
        return Look::new()
            .text_color(theme().foreground)
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new()
}

fn axis_label_look_of(index: usize, count: usize) -> Look {
    let phone_look = phone_look_of(index, count);
    let last_look = last_look_of(index, count);
    cn([axis_label_look(), phone_look, last_look])
}

fn left_style_of(index: usize, count: usize) -> Look {
    let left = left_of(index, count);
    Look::new().left(css_length(&left))
}

fn tick_style_of(tick: f64, top: f64) -> Look {
    let y = y_of(tick, top);
    let top_px = px_of(y);
    Look::new().top(css_length(&top_px))
}

fn tick_y_of(tick: f64, top: f64) -> String {
    let y = y_of(tick, top);
    y.to_string()
}

fn value_at(values: &[f64], index: usize) -> f64 {
    let found = values.get(index);
    let Some(value) = found else {
        return 0.0;
    };
    *value
}

fn text_when(is_shown: bool, text: String) -> String {
    if is_shown {
        return text;
    }
    String::new()
}

fn mixed_ys_of(from: &[f64], to: &[f64], amount: f64) -> Vec<f64> {
    let mut mixed = Vec::new();
    for (start, end) in from.iter().zip(to) {
        let span = end - start;
        mixed.push(start + span * amount);
    }
    mixed
}

async fn play_move(shown: Signal<Vec<f64>>, from: Vec<f64>, to: Vec<f64>) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let progress = elapsed / MOVE_MS;
        if progress >= 1.0 {
            break;
        }
        let bounded = progress.max(0.0);
        let eased = MOVE_EASE.ease(bounded);
        let mixed = mixed_ys_of(&from, &to, eased);
        shown.set(mixed);
    }
    shown.set(to);
}

#[track_caller]
fn use_moved_ys(window: &mut Window, cx: &mut App, target: Vec<f64>) -> Vec<f64> {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    let reduces_motion = should_reduce_motion();
    let first = target.clone();
    let shown = use_signal(window, cx, || first);
    let running = use_signal(window, cx, || None::<Task>);
    use_reactive_effect(window, cx, (target.clone(), reduces_motion), {
        let shown = shown.clone();
        move |(target, reduces_motion)| {
            let current = shown.peek().clone();
            if current == target {
                return;
            }
            let earlier = std::mem::take(&mut *running.write());
            if let Some(earlier) = earlier {
                earlier.cancel();
            }
            if reduces_motion {
                shown.set(target);
                return;
            }
            let task = spawn(play_move(shown, current, target));
            running.set(Some(task));
        }
    });
    shown()
}

pub struct TrendChart {
    key: Key,
    title: String,
    value_heading: &'static str,
    points: Vec<TrendPoint>,
    format_value: Callback<f64, String>,
}

component!(TrendChart);

#[allow(dead_code)]
impl TrendChart {
    #[track_caller]
    pub fn new(points: Vec<TrendPoint>, format_value: impl Fn(f64) -> String + 'static) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            value_heading: "",
            points,
            format_value: Callback::new(format_value),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn value_heading(mut self, value_heading: &'static str) -> Self {
        self.value_heading = value_heading;
        self
    }
}

impl RenderOnce for TrendChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            value_heading,
            points,
            format_value,
            ..
        } = self;

        let count = points.len();
        let last_index = count.saturating_sub(1);
        let max_value = max_value_of(&points);
        let scale = nice_scale(max_value, MAX_LINES);
        let target_ys = ys_of(&points, scale.top);
        let shown_ys = use_moved_ys(window, cx, target_ys.clone());
        let reading = use_active_index(window, cx, count, last_index);
        let line_path = line_path_of(&shown_ys);
        let area_path = area_path_of(&shown_ys);
        let last_left = left_of(last_index, count);
        let last_y = value_at(&shown_ys, last_index);
        let shown_index = reading.shown_index();
        let shown_point = points[shown_index];
        let shown_y = value_at(&target_ys, shown_index);
        let shown_left = left_of(shown_index, count);
        let shown_value = format_value.call(shown_point.value);
        let reading_text = format!("{}: {shown_value}", shown_point.label);
        let is_reading_by_keys = reading.is_reading_by_keys();
        let spoken = text_when(is_reading_by_keys, reading_text);
        let ring_top = px_of(shown_y);
        let bubble_top = shown_y - BUBBLE_GAP_PX;
        let bubble_align = bubble_align_of(shown_index, count);
        div()
            .look(Look::new().flex().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Rem(2.75), Track::Fr(1.0)]),
                    )
                    .child(
                        div()
                            .look(cn([Look::new().relative(), plot_style_look()]))
                            .data("aria-hidden", true)
                            .children(scale.ticks.iter().map(|tick| {
                                div()
                                    .id(tick.to_string())
                                    .look(cn([
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .absolute()
                                            .right_2p5()
                                            .translate_y(relative(-0.5))
                                            .text_size(px(11.0))
                                            .tabular(),
                                        tick_style_of(*tick, scale.top),
                                    ]))
                                    .child(format_value.call(*tick))
                            })),
                    )
                    .child(
                        html::tag()
                            .look(cn([
                                Look::new()
                                    .relative()
                                    .rounded(theme().radius_md)
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    }),
                                plot_style_look(),
                            ]))
                            .role(Role::Group)
                            .tabindex(0)
                            .aria_label(format!("{title}. Use the arrow keys to read each value."))
                            .on_mounted({
                                let reading = reading.clone();
                                move |event| reading.mount(event)
                            })
                            .on_pointer_move({
                                let reading = reading.clone();
                                move |event| reading.point_at(event)
                            })
                            .on_pointer_down({
                                let reading = reading.clone();
                                move |event| reading.point_at(event)
                            })
                            .on_pointer_leave({
                                let reading = reading.clone();
                                move |event| reading.leave(event)
                            })
                            .on_focus({
                                let reading = reading.clone();
                                move |_| reading.focus()
                            })
                            .on_blur({
                                let reading = reading.clone();
                                move |_| reading.blur()
                            })
                            .on_key_down({
                                let reading = reading.clone();
                                move |event| reading.step(event)
                            })
                            .child(
                                paint::vector_in(VIEW_BOX)
                                    .look(
                                        Look::new()
                                            .absolute()
                                            .inset_0()
                                            .size_full()
                                            .overflow_visible(),
                                    )
                                    .data("aria-hidden", true)
                                    .stretched()
                                    .shapes(scale.ticks.iter().map(|tick| {
                                        paint::line(
                                            (0.0, paint::number(&tick_y_of(*tick, scale.top))),
                                            (
                                                VIEW_WIDTH as f32,
                                                paint::number(&tick_y_of(*tick, scale.top)),
                                            ),
                                        )
                                        .look(cn([
                                            Look::new().stroke_width(px(1.0)),
                                            Look::new().stroke(theme().border),
                                        ]))
                                        .attribute("vector-effect", "non-scaling-stroke")
                                    }))
                                    .shape(
                                        paint::path(&area_path)
                                            .look(Look::new().fill(theme().primary.opacity(0.08))),
                                    )
                                    .shape(
                                        paint::path(&line_path)
                                            .look(cn([
                                                Look::new().stroke_width(px(2.0)),
                                                Look::new().stroke(theme().primary),
                                            ]))
                                            .attribute("fill", "none")
                                            .attribute("stroke-linecap", "round")
                                            .attribute("stroke-linejoin", "round")
                                            .attribute("vector-effect", "non-scaling-stroke"),
                                    ),
                            )
                            .when(reading.is_active(), |parent| {
                                parent.child(
                                    div()
                                        .look(cn([
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.15))
                                                .pointer_events_none()
                                                .absolute()
                                                .top_0()
                                                .bottom_0()
                                                .w_px(),
                                            Look::new().left(css_length(&shown_left)),
                                        ]))
                                        .data("aria-hidden", true),
                                )
                            })
                            .child(
                                div()
                                    .look(cn([
                                        Look::new()
                                            .bg(theme().primary)
                                            .ring(px(2.0), theme().card)
                                            .pointer_events_none()
                                            .absolute()
                                            .top_0()
                                            .size_2p5()
                                            .translate(relative(-0.5), relative(-0.5))
                                            .rounded_full(),
                                        Look::new()
                                            .left(css_length(&last_left))
                                            .translate_y_calc(-0.5, px(last_y as f32)),
                                    ]))
                                    .data("aria-hidden", true),
                            )
                            .when(reading.is_active(), |parent| {
                                parent.child(
                                    div()
                                        .look(cn([
                                            Look::new()
                                                .bg(theme().card)
                                                .ring(px(2.0), theme().primary)
                                                .pointer_events_none()
                                                .absolute()
                                                .size_2p5()
                                                .translate(relative(-0.5), relative(-0.5))
                                                .rounded_full(),
                                            Look::new()
                                                .left(css_length(&shown_left))
                                                .top(css_length(&ring_top)),
                                        ]))
                                        .data("aria-hidden", true),
                                )
                            })
                            .child(
                                ChartBubble::new(bubble_align)
                                    .left(shown_left.clone())
                                    .top(bubble_top)
                                    .is_visible(reading.is_active())
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child(shown_point.label),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(shown_value),
                                    ),
                            ),
                    )
                    .child(div().look(Look::new()).data("aria-hidden", true))
                    .child(
                        div()
                            .look(Look::new().relative().mt_2().h_4())
                            .data("aria-hidden", true)
                            .children(points.iter().enumerate().map(|(index, point)| {
                                div()
                                    .id(point.label)
                                    .look(cn([
                                        axis_label_look_of(index, count),
                                        left_style_of(index, count),
                                    ]))
                                    .child(point.axis_label)
                            })),
                    ),
            )
            .child(div().look(Look::new().sr_only()).child(spoken))
            .child(
                div().look(Look::new().sr_only()).child(
                    html::table()
                        .child(html::caption().child(title))
                        .child(
                            html::table_part().child(
                                html::table_row()
                                    .child(html::table_cell().child("Period"))
                                    .child(html::table_cell().child(value_heading)),
                            ),
                        )
                        .child(html::table_part().children(points.iter().map(|point| {
                            html::table_row()
                                .key(point.label)
                                .child(html::table_cell().child(point.label))
                                .child(html::table_cell().child(format_value.call(point.value)))
                        }))),
                ),
            )
    }
}

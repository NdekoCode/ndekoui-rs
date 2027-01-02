use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;
use ndekoui_gpui::{html, paint};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

const GLIDE_MS: f64 = 500.0;

const PLOT_WIDTH: f64 = 320.0;

const PLOT_HEIGHT: f64 = 72.0;

const PLOT_TOP: f64 = 6.0;

const PLOT_BOTTOM: f64 = 2.0;

const VIEW_BOX: &str = "0 0 320 72";

const BASELINE_Y: f64 = PLOT_HEIGHT - 0.5;

fn bar_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .h_full()
        .flex_1()
        .origin(0.5, 1.0)
        .rounded(px(3.0))
}

fn fill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .rounded_full()
}

fn eased_of(should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return Look::new().no_transition();
    }
    Look::new().transition(Moves::MOVE, 500, Curve::OutStrong)
}

fn plot_height_of() -> f64 {
    let margins = PLOT_TOP + PLOT_BOTTOM;
    PLOT_HEIGHT - margins
}

fn ys_of(values: &[f64], max: f64) -> Vec<f64> {
    let plot_height = plot_height_of();
    let mut ys = Vec::new();
    for value in values {
        let level = value / max;
        let drop = 1.0 - level;
        let offset = drop * plot_height;
        ys.push(PLOT_TOP + offset);
    }
    ys
}

fn command_of(index: usize) -> &'static str {
    if index == 0 {
        return "M";
    }
    "L"
}

fn line_path_of(ys: &[f64]) -> String {
    let last_position = ys.len().saturating_sub(1);
    let last_count = last_position.max(1);
    let last_index = last_count as f64;
    let mut segments = Vec::new();
    for (index, y) in ys.iter().enumerate() {
        let position = index as f64;
        let share = position / last_index;
        let x = share * PLOT_WIDTH;
        let command = command_of(index);
        segments.push(format!("{command} {x:.2} {y:.2}"));
    }
    segments.join(" ")
}

fn area_path_of(line: &str) -> String {
    format!("{line} L {PLOT_WIDTH} {PLOT_HEIGHT} L 0 {PLOT_HEIGHT} Z")
}

fn row_name_of(point_name: &str, index: usize) -> String {
    let position = index + 1;
    format!("{point_name} {position}")
}

fn bar_style_of(percent: f64) -> Look {
    let share = percent / 100.0;
    Look::new().scale_y(share as f32)
}

fn fill_style_of(percent: f64) -> Look {
    let share = percent / 100.0;
    Look::new().scale_x(share as f32)
}

fn initial_of(day: &str) -> String {
    let first = day.chars().next();
    let Some(letter) = first else {
        return String::new();
    };
    letter.to_string()
}

fn mixed_ys_of(from: &[f64], to: &[f64], amount: f64) -> Vec<f64> {
    let mut mixed = Vec::new();
    for (start, end) in from.iter().zip(to) {
        let span = end - start;
        mixed.push(start + span * amount);
    }
    mixed
}

async fn glide(shown: Signal<Vec<f64>>, from: Vec<f64>, to: Vec<f64>) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let progress = elapsed / GLIDE_MS;
        if progress >= 1.0 {
            break;
        }
        let bounded = progress.max(0.0);
        let eased = EASE_OUT_STRONG.ease(bounded);
        let mixed = mixed_ys_of(&from, &to, eased);
        shown.set(mixed);
    }
    shown.set(to);
}

#[track_caller]
fn use_glided_ys(window: &mut Window, cx: &mut App, values: &'static [f64], max: f64) -> Vec<f64> {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    let reduces_motion = should_reduce_motion();
    let shown = use_signal(window, cx, || ys_of(values, max));
    let running = use_signal(window, cx, || None::<Task>);
    use_reactive_effect(window, cx, (values, reduces_motion), {
        let shown = shown.clone();
        move |(values, reduces_motion)| {
            let target = ys_of(values, max);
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
            let task = spawn(glide(shown, current, target));
            running.set(Some(task));
        }
    });
    shown()
}

pub struct TrendLine {
    key: Key,
    values: &'static [f64],
    max: f64,
    caption: String,
    point_name: &'static str,
    format_value: Callback<f64, String>,
}

component!(TrendLine);

#[allow(dead_code)]
impl TrendLine {
    #[track_caller]
    pub fn new(values: &'static [f64], format_value: impl Fn(f64) -> String + 'static) -> Self {
        Self {
            key: Key::here(),
            values,
            max: 0.0,
            caption: String::new(),
            point_name: "",
            format_value: Callback::new(format_value),
        }
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = caption.into();
        self
    }

    pub fn point_name(mut self, point_name: &'static str) -> Self {
        self.point_name = point_name;
        self
    }
}

impl RenderOnce for TrendLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            values,
            max,
            caption,
            point_name,
            format_value,
            ..
        } = self;

        let ys = use_glided_ys(window, cx, values, max);
        let line = line_path_of(&ys);
        let area = area_path_of(&line);
        div()
            .look(Look::new().relative())
            .child(
                paint::vector_in(VIEW_BOX)
                    .look(Look::new().h_16().w_full().overflow_visible())
                    .stretched()
                    .data("aria-hidden", true)
                    .shape(
                        paint::line(
                            (0.0, BASELINE_Y as f32),
                            (PLOT_WIDTH as f32, BASELINE_Y as f32),
                        )
                        .look(cn([
                            Look::new().stroke_width(px(1.0)),
                            Look::new().stroke(theme().border),
                        ]))
                        .attribute("vector-effect", "non-scaling-stroke"),
                    )
                    .shape(paint::path(&area).look(Look::new().fill(theme().primary.opacity(0.1))))
                    .shape(
                        paint::path(&line)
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
            .child(div().look(Look::new().sr_only()).child(
                html::table().child(html::caption().child(caption)).child(
                    html::table_part().children(values.iter().enumerate().map(|(index, value)| {
                        html::table_row()
                            .key(index)
                            .child(html::table_cell().child(row_name_of(point_name, index)))
                            .child(html::table_cell().child(format_value.call(*value)))
                    })),
                ),
            ))
    }
}

pub struct WeekdayBars {
    key: Key,
    values: &'static [f64],
    days: &'static [&'static str],
    caption: String,
}

component!(WeekdayBars);

#[allow(dead_code)]
impl WeekdayBars {
    #[track_caller]
    pub fn new(values: &'static [f64], days: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            values,
            days,
            caption: String::new(),
        }
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = caption.into();
        self
    }
}

impl RenderOnce for WeekdayBars {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            values,
            days,
            caption,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let eased = eased_of(should_reduce_motion());
        let look = cn([bar_look(), eased]);
        div()
            .look(Look::new().relative().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(Look::new().flex().h_16().items_end().gap_1p5())
                    .data("aria-hidden", true)
                    .children(values.iter().zip(days).map(|(value, day)| {
                        div()
                            .id(*day)
                            .look(cn([bar_style_of(*value), look.clone()]))
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_1p5())
                    .data("aria-hidden", true)
                    .children(days.iter().map(|day| {
                        div()
                            .id(*day)
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_1()
                                    .text_center()
                                    .text_size(px(10.0)),
                            )
                            .child(initial_of(day))
                    })),
            )
            .child(div().look(Look::new().sr_only()).child(
                html::table().child(html::caption().child(caption)).child(
                    html::table_part().children(values.iter().zip(days).map(|(value, day)| {
                        html::table_row()
                            .key(*day)
                            .child(html::table_cell().child(*day))
                            .child(html::table_cell().child(format!("{value}%")))
                    })),
                ),
            ))
    }
}

pub struct Distribution {
    key: Key,
    values: &'static [f64],
    buckets: &'static [&'static str],
    caption: &'static str,
}

component!(Distribution);

#[allow(dead_code)]
impl Distribution {
    #[track_caller]
    pub fn new(values: &'static [f64], buckets: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            values,
            buckets,
            caption: "",
        }
    }

    pub fn caption(mut self, caption: &'static str) -> Self {
        self.caption = caption;
        self
    }
}

impl RenderOnce for Distribution {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            values,
            buckets,
            caption,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let eased = eased_of(should_reduce_motion());
        let look = cn([fill_look(), eased]);
        div()
            .look(Look::new().relative())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .role(Role::List)
                    .data("aria-hidden", true)
                    .children(values.iter().zip(buckets).map(|(value, bucket)| {
                        div()
                            .id(*bucket)
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_columns(&[
                                        Track::Rem(6.5),
                                        Track::Fr(1.0),
                                        Track::Rem(2.25),
                                    ])
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).truncate(),
                                    )
                                    .child(*bucket),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.06))
                                            .relative()
                                            .h_1p5()
                                            .overflow_hidden()
                                            .rounded_full(),
                                    )
                                    .child(div().look(cn([fill_style_of(*value), look.clone()]))),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_right().tabular())
                                    .child(format!("{value}%")),
                            )
                    })),
            )
            .child(div().look(Look::new().sr_only()).child(
                html::table().child(html::caption().child(caption)).child(
                    html::table_part().children(values.iter().zip(buckets).map(
                        |(value, bucket)| {
                            html::table_row()
                                .key(*bucket)
                                .child(html::table_cell().child(*bucket))
                                .child(html::table_cell().child(format!("{value}%")))
                        },
                    )),
                ),
            ))
    }
}

use gpui::Role;
use ndekoui_gpui::motion::CubicBezier;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;
use ndekoui_gpui::{html, paint};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;

use super::data::Service;

const VIEW_WIDTH: f64 = 1000.0;

const PLOT_HEIGHT: f64 = 168.0;

const VIEW_BOX: &str = "0 0 1000 168";

fn plot_style_look() -> Look {
    Look::new().h(px(168.0))
}

const MOVE_MS: f64 = 450.0;

const MOVE_EASE: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

const P50_SERIES: SeriesSlot = SeriesSlot::One;

const P95_SERIES: SeriesSlot = SeriesSlot::Two;

static TICKS: [(f64, fn() -> Look, &str); 3] = [
    (1.0, || Look::new().top_0(), "0"),
    (0.5, || Look::new().top(px(84.0)), "84"),
    (0.0, || Look::new().top(px(168.0)), "168"),
];

fn value_look() -> Look {
    Look::new()
        .text_lg()
        .line_height(rems(1.75))
        .font_weight(FontWeight::SEMIBOLD)
        .transition(Moves::COLORS, 300, Curve::Default)
        .at_container(px(448.0), |look| look.text_xl())
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn target_line_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .transition(Moves::MOVE, 450, Curve::InOutStrong)
}

fn y_of(value_ms: f64, top_ms: f64) -> f64 {
    let share = value_ms / top_ms;
    let floored = share.max(0.0);
    let bounded = floored.min(1.0);
    PLOT_HEIGHT - bounded * PLOT_HEIGHT
}

fn ys_of(service: &Service) -> Vec<f64> {
    let top_ms = f64::from(service.top_ms);
    let mut ys = Vec::new();
    for value_ms in service.p50.iter().chain(&service.p95) {
        let value = f64::from(*value_ms);
        let y = y_of(value, top_ms);
        ys.push(y);
    }
    ys
}

fn halves_of(ys: &[f64]) -> (&[f64], &[f64]) {
    let middle = ys.len() / 2;
    ys.split_at(middle)
}

fn command_of(hour: usize, count: usize, y: f64) -> String {
    let last_hour = count.saturating_sub(1);
    let position = hour as f64;
    let span = last_hour as f64;
    let share = position / span;
    let x = share * VIEW_WIDTH;
    if hour == 0 {
        return format!("M{x:.1} {y:.1}");
    }
    format!("L{x:.1} {y:.1}")
}

fn path_of(ys: &[f64]) -> String {
    let count = ys.len();
    let mut commands = Vec::new();
    for (hour, y) in ys.iter().enumerate() {
        commands.push(command_of(hour, count, *y));
    }
    commands.join(" ")
}

fn format_ms(value_ms: f64) -> String {
    if value_ms < 1000.0 {
        return format!("{value_ms} ms");
    }
    let seconds = value_ms / 1000.0;
    format!("{seconds:.1} s")
}

fn hour_label_of(hour: usize, count: usize) -> String {
    let hours_ago = count - 1 - hour;
    if hours_ago == 0 {
        return "Now".to_string();
    }
    format!("{hours_ago} h ago")
}

fn p95_tone_of(is_over_target: bool) -> Look {
    if is_over_target {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new().text_color(theme().foreground)
}

fn now_of(values: &[u32]) -> u32 {
    let last = values.last();
    last.copied().unwrap_or(0)
}

fn stroke_of(series: SeriesSlot) -> Look {
    let color = series_color_of(series);
    Look::new().stroke(color)
}

fn tick_labels_of(top_ms: f64) -> Vec<(Look, String)> {
    let mut labels = Vec::new();
    for (share, top_style, _) in &TICKS {
        let tick_ms = top_ms * share;
        let label = format_ms(tick_ms);
        labels.push((top_style(), label));
    }
    labels
}

fn table_rows_of(service: &Service) -> Vec<(String, String, String)> {
    let count = service.p50.len();
    let hours = service.p50.iter().zip(&service.p95);
    let mut rows = Vec::new();
    for (hour, (p50_ms, p95_ms)) in hours.enumerate() {
        let label = hour_label_of(hour, count);
        let p50_value = f64::from(*p50_ms);
        let p95_value = f64::from(*p95_ms);
        let p50_text = format_ms(p50_value);
        let p95_text = format_ms(p95_value);
        rows.push((label, p50_text, p95_text));
    }
    rows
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

struct Figure {
    key: Key,
    label: &'static str,
    series: Option<SeriesSlot>,
    value_ms: f64,
    look: Look,
}

component!(Figure);

impl Figure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            series: None,
            value_ms: 0.0,
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn series(mut self, series: SeriesSlot) -> Self {
        self.series = Some(series);
        self
    }

    pub fn value_ms(mut self, value_ms: f64) -> Self {
        self.value_ms = value_ms;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Figure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            series,
            value_ms,
            look,
            ..
        } = self;

        let dot_style = series.map(|slot| {
            let color = series_color_of(slot);
            Look::new().bg(color)
        });
        let own_value_look = cn([value_look(), look]);

        div()
            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .children(dot_style.into_iter().map(|style| {
                        div()
                            .look(cn([
                                style,
                                Look::new().size_2().flex_shrink_0().rounded_full(),
                            ]))
                            .data("aria-hidden", true)
                    }))
                    .child(label),
            )
            .child(
                div()
                    .look(own_value_look)
                    .child(MotionNumber::new().value(value_ms).suffix(" ms")),
            )
    }
}

pub struct LatencyChart {
    key: Key,
    service: &'static Service,
}

component!(LatencyChart);

#[allow(dead_code)]
impl LatencyChart {
    #[track_caller]
    pub fn new(service: &'static Service) -> Self {
        Self {
            key: Key::here(),
            service,
        }
    }
}

impl RenderOnce for LatencyChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { service, .. } = self;

        let target_ys = ys_of(service);
        let shown_ys = use_moved_ys(window, cx, target_ys);
        let (p50_ys, p95_ys) = halves_of(&shown_ys);
        let p50_path = path_of(p50_ys);
        let p95_path = path_of(p95_ys);
        let service_key = service.id.value();
        let p50_now = now_of(&service.p50);
        let p95_now = now_of(&service.p95);
        let is_over_target = p95_now > service.target_ms;
        let p95_look = p95_tone_of(is_over_target);
        let target_ms = f64::from(service.target_ms);
        let top_ms = f64::from(service.top_ms);
        let target_y = y_of(target_ms, top_ms);
        let tick_labels = tick_labels_of(top_ms);
        let rows = table_rows_of(service);

        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Response time")
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(Swap::new().swap_key(service_key).content({
                                        let service = service.clone();
                                        move || service.name
                                    })),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(Swap::new().swap_key(service_key).content({
                                        let service = service.clone();
                                        move || format!("{}, last 24 hours", service.measure)
                                    })),
                            ),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(3).gap_3())
                    .child(
                        Figure::new()
                            .label("p50 now")
                            .series(P50_SERIES)
                            .value_ms(f64::from(p50_now)),
                    )
                    .child(
                        Figure::new()
                            .look(p95_look)
                            .label("p95 now")
                            .series(P95_SERIES)
                            .value_ms(f64::from(p95_now)),
                    )
                    .child(Figure::new().label("Target").value_ms(target_ms)),
            )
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
                            .children(tick_labels.into_iter().map(|(top_style, label)| {
                                div()
                                    .look(cn([
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .absolute()
                                            .right_2p5()
                                            .translate_y(relative(-0.5))
                                            .text_size(px(11.0))
                                            .tabular(),
                                        top_style,
                                    ]))
                                    .child(
                                        Swap::new()
                                            .swap_key(label.clone())
                                            .content(move || label.clone()),
                                    )
                            })),
                    )
                    .child(
                        div()
                            .look(cn([Look::new().relative(), plot_style_look()]))
                            .data("aria-hidden", true)
                            .child(
                                paint::vector_in(VIEW_BOX)
                                    .look(
                                        Look::new()
                                            .absolute()
                                            .inset_0()
                                            .size_full()
                                            .overflow_visible(),
                                    )
                                    .stretched()
                                    .shapes(TICKS.iter().map(|(_, _, y)| {
                                        paint::line(
                                            (0.0, paint::number(*y)),
                                            (1000.0, paint::number(*y)),
                                        )
                                        .look(cn([
                                            Look::new().stroke_width(px(1.0)),
                                            Look::new().stroke(theme().border),
                                        ]))
                                        .attribute("vector-effect", "non-scaling-stroke")
                                    }))
                                    .shape(
                                        paint::path(&p95_path)
                                            .look(cn([
                                                Look::new().stroke_width(px(2.0)),
                                                stroke_of(P95_SERIES),
                                            ]))
                                            .attribute("fill", "none")
                                            .attribute("stroke-linecap", "round")
                                            .attribute("stroke-linejoin", "round")
                                            .attribute("vector-effect", "non-scaling-stroke"),
                                    )
                                    .shape(
                                        paint::path(&p50_path)
                                            .look(cn([
                                                Look::new().stroke_width(px(2.0)),
                                                stroke_of(P50_SERIES),
                                            ]))
                                            .attribute("fill", "none")
                                            .attribute("stroke-linecap", "round")
                                            .attribute("stroke-linejoin", "round")
                                            .attribute("vector-effect", "non-scaling-stroke"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().translate_y(px(target_y as f32)),
                                        target_line_look(),
                                    ]))
                                    .child(
                                        div().look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.35))
                                                .absolute()
                                                .left_0()
                                                .right_0()
                                                .top_0()
                                                .h(theme().hairline),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .absolute()
                                                    .right_0()
                                                    .top_neg_4()
                                                    .text_size(px(11.0))
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Target"),
                                    ),
                            ),
                    )
                    .child(div().look(Look::new()).data("aria-hidden", true))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_2()
                                    .flex()
                                    .justify_between()
                                    .text_size(px(11.0)),
                            )
                            .data("aria-hidden", true)
                            .child(div().child("24 h ago"))
                            .child(div().child("12 h ago"))
                            .child(div().child("Now")),
                    ),
            )
            .child(
                div().look(Look::new().sr_only()).child(
                    html::table()
                        .child(
                            html::caption()
                                .child(format!("{}: response time over 24 hours", service.name)),
                        )
                        .child(
                            html::table_part().child(
                                html::table_row()
                                    .child(html::table_cell().child("Hour"))
                                    .child(html::table_cell().child("p50"))
                                    .child(html::table_cell().child("p95")),
                            ),
                        )
                        .child(html::table_part().children(rows.into_iter().map(
                            |(label, p50_text, p95_text)| {
                                html::table_row()
                                    .key(label.clone())
                                    .child(html::table_cell().child(label))
                                    .child(html::table_cell().child(p50_text))
                                    .child(html::table_cell().child(p95_text))
                            },
                        ))),
                ),
            )
    }
}

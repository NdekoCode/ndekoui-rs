use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use super::data::{DATES, RUNS, rate_of};
use super::panel::hint_look;

const WIDTH: f64 = 100.0;

const HEIGHT: f64 = 40.0;

const TARGET: f64 = 80.0;

fn column_look() -> Look {
    Look::new()
        .group("group")
        .relative()
        .h_full()
        .flex_1()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(2.0), theme().ring.opacity(0.4)))
}

fn x_of(run: usize) -> f64 {
    let step = WIDTH / RUNS as f64;
    step * (run as f64 + 0.5)
}

fn y_of(rate: f64) -> f64 {
    HEIGHT - rate / 100.0 * HEIGHT
}

fn path_of(topic: &str) -> String {
    let mut steps = Vec::new();
    for run in 0..RUNS {
        let command = match run {
            0 => "M",
            _ => "L",
        };
        let x = x_of(run);
        let y = y_of(rate_of(run, topic));
        steps.push(format!("{command}{x:.2} {y:.2}"));
    }
    steps.join(" ")
}

fn column_look_of(is_open: bool) -> Look {
    if is_open {
        return cn([column_look(), Look::new().bg(theme().primary.opacity(0.1))]);
    }
    cn([
        column_look(),
        Look::new().hover(|look| look.bg(theme().foreground.opacity(0.05))),
    ])
}

fn dot_look_of(is_open: bool) -> Look {
    if is_open {
        return Look::new()
            .bg(theme().primary)
            .ring(px(2.0), theme().card)
            .absolute()
            .left_1_2()
            .size_3()
            .translate(relative(-0.5), relative(0.5))
            .rounded_full()
            .transition(Moves::SIZE, 200, Curve::Default)
            .motion_reduce(|look| look.no_transition());
    }
    Look::new()
        .bg(theme().primary)
        .ring(px(2.0), theme().card)
        .absolute()
        .left_1_2()
        .size_2()
        .translate(relative(-0.5), relative(0.5))
        .rounded_full()
        .transition(Moves::SIZE, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
}

fn dot_style_of(rate: f64) -> Look {
    Look::new().bottom(relative(rate as f32 / 100.0))
}

pub fn percent(rate: f64) -> String {
    format!("{rate:.0}%")
}

fn label_of(run: usize, topic: &str) -> String {
    let number = run + 1;
    let rate = percent(rate_of(run, topic));
    format!("Run {number}, {}, {rate} passed", DATES[run])
}

pub struct Trend {
    key: Key,
    topic: String,
    open: usize,
    on_open: EventHandler<usize>,
}

component!(Trend);
ndekoui_gpui::default_new!(Trend);

#[allow(dead_code)]
impl Trend {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            topic: String::new(),
            open: 0,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn topic(mut self, topic: impl Into<String>) -> Self {
        self.topic = topic.into();
        self
    }

    pub fn open(mut self, open: usize) -> Self {
        self.open = open;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(usize) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for Trend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            topic,
            open,
            on_open,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().relative().h(rems(11.0)))
                    .child(
                        paint::vector(100.0, 40.0)
                            .look(
                                Look::new()
                                    .absolute()
                                    .inset_0()
                                    .size_full()
                                    .overflow_visible(),
                            )
                            .data("aria-hidden", true)
                            .stretched()
                            .shape(
                                paint::line(
                                    (0.0, y_of(TARGET) as f32),
                                    (100.0, y_of(TARGET) as f32),
                                )
                                .look(Look::new().using(|look, vars| look.stroke(vars.current())))
                                .attribute("stroke-opacity", "0.25")
                                .attribute("vector-effect", "non-scaling-stroke"),
                            )
                            .shape(
                                paint::path(&path_of(&topic))
                                    .look(cn([
                                        Look::new().stroke_width(px(2.0)),
                                        Look::new().stroke(theme().primary),
                                    ]))
                                    .attribute("fill", "none")
                                    .attribute("stroke-linejoin", "round")
                                    .attribute("vector-effect", "non-scaling-stroke"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().absolute().inset_0().flex())
                            .role(Role::Group)
                            .aria_label("Runs")
                            .children((0..RUNS).map(|run| {
                                html::button()
                                    .key(run)
                                    .look(column_look_of(run == open))
                                    .aria_pressed(run == open)
                                    .aria_label(label_of(run, &topic))
                                    .on_click({
                                        let on_open = on_open.clone();
                                        let run = run.clone();
                                        move |_| on_open.call(run)
                                    })
                                    .child(div().look(cn([
                                        dot_look_of(run == open),
                                        dot_style_of(rate_of(run, &topic)),
                                    ])))
                            })),
                    ),
            )
            .child(
                div()
                    .look(cn([hint_look(), Look::new().flex().text_center()]))
                    .data("aria-hidden", true)
                    .children(
                        DATES.into_iter().map(|date| {
                            div().id(date).look(Look::new().flex_1().px_1()).child(date)
                        }),
                    ),
            )
            .child(
                div()
                    .look(hint_look())
                    .child(format!("The line across is the goal, {}.", percent(TARGET))),
            )
    }
}

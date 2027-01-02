use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::TriangleAlertIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::page_moves::focus_on;

use super::parts::looks::card_look;

const DAYS: usize = 60;

const NARROW_START: usize = DAYS / 2;

#[derive(Clone)]
struct Trouble {
    day: usize,
    minutes: usize,
    text: &'static str,
}

struct Service {
    name: &'static str,
    text: &'static str,
    troubles: &'static [Trouble],
}

const SERVICES: [Service; 4] = [
    Service {
        name: "Online shop",
        text: "Orders and accounts",
        troubles: &[
            Trouble {
                day: 14,
                minutes: 22,
                text: "Slow pages after a busy newsletter",
            },
            Trouble {
                day: 47,
                minutes: 130,
                text: "New orders were refused",
            },
        ],
    },
    Service {
        name: "Payments",
        text: "Cards and transfers",
        troubles: &[Trouble {
            day: 47,
            minutes: 96,
            text: "The bank did not answer",
        }],
    },
    Service {
        name: "Van tracking",
        text: "The map and the messages",
        troubles: &[
            Trouble {
                day: 5,
                minutes: 40,
                text: "Positions arrived late",
            },
            Trouble {
                day: 30,
                minutes: 15,
                text: "Positions arrived late",
            },
            Trouble {
                day: 59,
                minutes: 25,
                text: "The map shows the last known place",
            },
        ],
    },
    Service {
        name: "Receipts",
        text: "Letters by mail",
        troubles: &[],
    },
];

const LONG_MINUTES: usize = 60;

fn day_bar_look() -> Look {
    Look::new()
        .h_8()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .rounded_xs()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.scale_y(1.1))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .motion_reduce(|look| look.no_transition())
}

fn trouble_on(service: usize, day: usize) -> Option<&'static Trouble> {
    let mut troubles = SERVICES[service].troubles.iter();
    troubles.find(|trouble| trouble.day == day)
}

fn day_look_of(service: usize, day: usize) -> Look {
    match trouble_on(service, day) {
        None => Look::new().bg(theme().success.opacity(0.7)),
        Some(trouble) if trouble.minutes < LONG_MINUTES => Look::new().bg(theme().warning),
        Some(_) => Look::new().bg(theme().destructive),
    }
}

fn day_text_of(day: usize) -> String {
    match DAYS - 1 - day {
        0 => "Today".to_string(),
        1 => "Yesterday".to_string(),
        ago => format!("{ago} days ago"),
    }
}

fn trouble_text_of(service: usize, day: usize) -> String {
    match trouble_on(service, day) {
        Some(trouble) => format!("{}, {} minutes", trouble.text, trouble.minutes),
        None => "Nothing to report".to_string(),
    }
}

fn day_label_of(service: usize, day: usize) -> String {
    format!("{}: {}", day_text_of(day), trouble_text_of(service, day))
}

fn uptime_text_of(service: usize) -> String {
    let troubles = SERVICES[service].troubles.iter();
    let lost: usize = troubles.map(|trouble| trouble.minutes).sum();
    let whole = DAYS * 24 * 60;
    let share = (whole - lost) as f64 * 100.0 / whole as f64;
    format!("{share:.2}%")
}

fn is_down_today(service: usize) -> bool {
    trouble_on(service, DAYS - 1).is_some()
}

fn affected_today() -> usize {
    let services = 0..SERVICES.len();
    services.filter(|service| is_down_today(*service)).count()
}

fn headline() -> String {
    match affected_today() {
        0 => "Everything works".to_string(),
        count => format!(
            "{} running with a problem",
            count_of(count, "service", None)
        ),
    }
}

fn moved_day(day: usize, key: &str) -> Option<usize> {
    match key {
        "ArrowLeft" => Some(day.saturating_sub(1)),
        "ArrowRight" => Some((day + 1).min(DAYS - 1)),
        "Home" => Some(0),
        "End" => Some(DAYS - 1),
        _ => None,
    }
}

fn day_id_of(base: &str, service: usize, day: usize) -> String {
    format!("{base}-{service}-{day}")
}

fn tab_stop_of(is_stop: bool) -> i32 {
    if is_stop {
        return 0;
    }
    -1
}

fn narrow_look_of(day: usize) -> Look {
    if day < NARROW_START {
        return Look::new().max_sm(|look| look.hidden());
    }
    Look::new()
}

struct ServiceRow {
    key: Key,
    service: usize,
}

component!(ServiceRow);

impl ServiceRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            service: 0,
        }
    }

    pub fn service(mut self, service: usize) -> Self {
        self.service = service;
        self
    }
}

impl RenderOnce for ServiceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { service, .. } = self;

        let day = use_signal(window, cx, || DAYS - 1);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let press_key = {
            let base = base.clone();
            let day = day.clone();
            let service = service.clone();
            move |event: KeyDownEvent| {
                let current = *day.peek();
                if let Some(next) = moved_day(current, &html::key_of(&event).to_string()) {
                    prevent_default();
                    if next == 0 {
                        focus_on(&day_id_of(&base.peek(), service, NARROW_START));
                    }
                    focus_on(&day_id_of(&base.peek(), service, next));
                }
            }
        };
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .px_4()
                    .py_4()
                    .last(|look| look.border_b_0()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(SERVICES[service].name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(SERVICES[service].text),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(uptime_text_of(service)),
                    ),
            )
            .child(
                html::tag()
                    .look(Look::new().flex().gap_0p5().sm(|look| look.gap(px(3.0))))
                    .role(Role::Group)
                    .aria_label(format!("{}, last 60 days", SERVICES[service].name))
                    .on_key_down(press_key)
                    .on_pointer_leave({
                        let day = day.clone();
                        move |_| day.set(DAYS - 1)
                    })
                    .children((0..DAYS).map(|index| {
                        html::button()
                            .key(index)
                            .look(cn([
                                day_bar_look(),
                                day_look_of(service, index),
                                narrow_look_of(index),
                            ]))
                            .id(day_id_of(&base.peek(), service, index))
                            .tabindex(tab_stop_of(*day.read() == index))
                            .aria_label(day_label_of(service, index))
                            .on_pointer_enter({
                                let day = day.clone();
                                let index = index.clone();
                                move |_| day.set(index)
                            })
                            .on_focus({
                                let day = day.clone();
                                let index = index.clone();
                                move |_| day.set(index)
                            })
                            .on_click({
                                let day = day.clone();
                                move |_| day.set(index)
                            })
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM).tabular())
                            .child(day_text_of(*day.read())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .truncate(),
                            )
                            .child(trouble_text_of(service, *day.read())),
                    ),
            )
    }
}

const PERIOD: &str = "The last 60 days, illustrative figures";

const PERIOD_ON_A_PHONE: &str =
    "The last 60 days, illustrative figures. The bars show the last 30.";

pub struct Trace04 {
    key: Key,
}

component!(Trace04);
ndekoui_gpui::default_new!(Trace04);

#[allow(dead_code)]
impl Trace04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trace04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(48.0))
                    .flex_col()
                    .gap_4(),
            )
            .role(Role::Region)
            .aria_label("Status of the services")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().warning.opacity(0.15))
                                    .text_color(theme().warning_foreground)
                                    .flex()
                                    .size_10()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full(),
                            )
                            .child(TriangleAlertIcon::new().look(Look::new().size_5())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(headline()),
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
                                        div()
                                            .look(Look::new().sm(|look| look.hidden()))
                                            .child(PERIOD_ON_A_PHONE),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().hidden().sm(|look| look.block()))
                                            .child(PERIOD),
                                    ),
                            ),
                    ),
            )
            .child(div().look(card_look()).role(Role::List).children(
                (0..SERVICES.len()).map(|service| ServiceRow::new().key(service).service(service)),
            ))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_wrap()
                            .gap_4()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .role(Role::List)
                    .aria_label("Colours")
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().success.opacity(0.7))
                                        .size_2p5()
                                        .rounded_xs(),
                                ),
                            )
                            .child("Nothing to report"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                div().look(Look::new().bg(theme().warning).size_2p5().rounded_xs()),
                            )
                            .child("Under an hour"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                div().look(
                                    Look::new().bg(theme().destructive).size_2p5().rounded_xs(),
                                ),
                            )
                            .child("An hour or more"),
                    ),
            )
    }
}

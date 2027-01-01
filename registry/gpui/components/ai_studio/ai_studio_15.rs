use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BellIcon, BellOffIcon, TriangleAlertIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;
use crate::components::ui::switch::Switch;

use super::parts::panel::{PanelCard, enter_look, hint_look, well_look};

const DAYS: usize = 30;

const SPEND: [f64; DAYS] = [
    6.0, 7.0, 5.0, 9.0, 11.0, 4.0, 3.0, 8.0, 10.0, 12.0, 9.0, 14.0, 5.0, 4.0, 13.0, 15.0, 11.0,
    16.0, 18.0, 6.0, 5.0, 14.0, 17.0, 19.0, 15.0, 21.0, 8.0, 7.0, 18.0, 20.0,
];

const HIGHEST_DAY: f64 = 21.0;

fn bar_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .origin(0.5, 1.0)
        .rounded_t(px(3.0))
        .transition(Moves::COLORS | Moves::OPACITY, 200, Curve::Default)
}

#[derive(Clone, Copy, PartialEq)]
struct Alert {
    share: f64,
    title: &'static str,
    action: &'static str,
    is_on: bool,
}

const START_ALERTS: [Alert; 3] = [
    Alert {
        share: 0.5,
        title: "Half of the budget",
        action: "Send an email to the owner",
        is_on: true,
    },
    Alert {
        share: 0.8,
        title: "80% of the budget",
        action: "Email everyone with a key",
        is_on: true,
    },
    Alert {
        share: 1.0,
        title: "Budget reached",
        action: "Pause every key until next month",
        is_on: false,
    },
];

fn spent_by(day: usize) -> f64 {
    SPEND.iter().take(day).sum()
}

fn day_reaching(amount: f64) -> Option<usize> {
    let mut days = 1..=DAYS;
    days.find(|day| spent_by(*day) >= amount)
}

fn is_stopped_by(alerts: &[Alert; 3], budget: f64) -> Option<usize> {
    let last = alerts[2];
    if !last.is_on {
        return None;
    }
    day_reaching(budget * last.share)
}

fn counted_day_of(day: usize, stop: Option<usize>) -> usize {
    match stop {
        Some(stop) => day.min(stop),
        None => day,
    }
}

fn projection_of(day: usize) -> f64 {
    let pace = spent_by(day) / day as f64;
    pace * DAYS as f64
}

fn money(amount: f64) -> String {
    format!("${amount:.0}")
}

fn percent(share: f64) -> String {
    let percent = share * 100.0;
    format!("{percent:.0}%")
}

fn projection_line_of(day: usize, budget: f64, stop: Option<usize>) -> String {
    if let Some(stop) = stop.filter(|stop| *stop <= day) {
        return format!("Keys are paused since day {stop}.");
    }
    let projected = projection_of(day);
    let amount = money(projected);
    if projected > budget {
        return format!("At this pace the month ends at {amount}, above the budget.");
    }
    format!("At this pace the month ends at {amount}.")
}

fn alert_line_of(alert: &Alert, budget: f64, day: usize) -> String {
    let amount = budget * alert.share;
    if !alert.is_on {
        return "Off".to_string();
    }
    match day_reaching(amount) {
        Some(reached) if reached <= day => {
            format!("Sent on day {reached}, at {}", money(amount))
        }
        _ => format!("Waits for {}", money(amount)),
    }
}

fn is_fired(alert: &Alert, budget: f64, day: usize) -> bool {
    let reached = day_reaching(budget * alert.share);
    let is_reached = reached.is_some_and(|reached| reached <= day);
    alert.is_on && is_reached
}

fn alert_look_of(is_fired: bool) -> Look {
    let base = Look::new().flex().items_center().gap_3().p_3().transition(
        Moves::COLORS,
        200,
        Curve::Default,
    );
    if is_fired {
        return cn([
            well_look(),
            base,
            Look::new().bg(theme().warning.opacity(0.1)),
        ]);
    }
    cn([well_look(), base])
}

fn bar_look_of(index: usize, day: usize, stop: Option<usize>) -> Look {
    let is_ahead = index >= day;
    let is_paused = stop.is_some_and(|stop| index >= stop);
    if is_ahead {
        return cn([bar_look(), Look::new().bg(theme().foreground.opacity(0.1))]);
    }
    if is_paused {
        return cn([
            bar_look(),
            Look::new().bg(theme().foreground.opacity(0.1)).opacity(0.5),
        ]);
    }
    cn([bar_look(), Look::new().bg(theme().primary)])
}

fn bar_style_of(index: usize) -> Look {
    let share = SPEND[index] / HIGHEST_DAY * 100.0;
    Look::new().h(relative(share as f32 / 100.0))
}

fn fill_style_of(share: f64) -> Look {
    let shown = share.min(1.0);
    Look::new().scale_x(shown as f32).scale_y(1.0)
}

fn fill_look_of(share: f64) -> Look {
    if share >= 1.0 {
        return Look::new()
            .bg(theme().destructive)
            .absolute()
            .inset_0()
            .origin(0.0, 0.5)
            .transition(Moves::MOVE | Moves::COLORS, 300, Curve::OutStrong)
            .motion_reduce(|look| look.no_transition());
    }
    if share >= 0.8 {
        return Look::new()
            .bg(theme().warning)
            .absolute()
            .inset_0()
            .origin(0.0, 0.5)
            .transition(Moves::MOVE | Moves::COLORS, 300, Curve::OutStrong)
            .motion_reduce(|look| look.no_transition());
    }
    Look::new()
        .bg(theme().primary)
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .transition(Moves::MOVE | Moves::COLORS, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn tick_style_of(share: f64) -> Look {
    let left = share * 100.0;
    Look::new().left(relative(left as f32 / 100.0))
}

pub struct AiStudio15 {
    key: Key,
}

component!(AiStudio15);
ndekoui_gpui::default_new!(AiStudio15);

#[allow(dead_code)]
impl AiStudio15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let budget = use_signal(window, cx, || 300.0);
        let day = use_signal(window, cx, || 18_usize);
        let alerts = use_signal(window, cx, || START_ALERTS);
        let limit = budget();
        let today = day();
        let current = alerts();
        let stop = is_stopped_by(&current, limit);
        let spent = spent_by(counted_day_of(today, stop));
        let share = spent / limit;

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Usage and budget")
            .hint("Move the day to see when each alert goes out.")
            .note("Illustrative spend for a fictional workspace.")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_x_4()
                                    .gap_y_1(),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(money(spent))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .child(format!(" of {}", money(limit))),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_size(px(13.0)).tabular())
                                    .child(format!("{} used", percent(share))),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().pb_1p5())
                            .data("aria-hidden", true)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.1))
                                            .relative()
                                            .h_2()
                                            .overflow_hidden()
                                            .rounded_full(),
                                    )
                                    .child(
                                        div().look(cn([fill_look_of(share), fill_style_of(share)])),
                                    ),
                            )
                            .children(
                                current
                                    .iter()
                                    .filter(|alert| alert.is_on && alert.share < 1.0)
                                    .map(|alert| {
                                        div().id(alert.title).look(cn([
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.5))
                                                .absolute()
                                                .top_0()
                                                .h_3p5()
                                                .w_px(),
                                            tick_style_of(alert.share),
                                        ]))
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(hint_look())
                            .child(projection_line_of(today, limit, stop)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_24().items_end().gap(px(3.0)))
                    .data("aria-hidden", true)
                    .children((0..DAYS).map(|index| {
                        div()
                            .id(index)
                            .look(cn([bar_look_of(index, today, stop), bar_style_of(index)]))
                    })),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_5().sm(|look| look.grid_cols(2)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2p5())
                            .child(
                                div()
                                    .look(Look::new().flex().justify_between().text_size(px(13.0)))
                                    .child(div().child("Day of the month"))
                                    .child(
                                        div().look(Look::new().tabular()).child(today.to_string()),
                                    ),
                            )
                            .child(
                                Slider::new()
                                    .value(vec![today as f64])
                                    .min(1.0)
                                    .max(30.0)
                                    .step(1.0)
                                    .thumb_labels(vec!["Day of the month".to_string()])
                                    .on_value_change(move |next: Vec<f64>| {
                                        day.set(next[0] as usize)
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2p5())
                            .child(
                                div()
                                    .look(Look::new().flex().justify_between().text_size(px(13.0)))
                                    .child(div().child("Monthly budget"))
                                    .child(div().look(Look::new().tabular()).child(money(limit))),
                            )
                            .child(
                                Slider::new()
                                    .value(vec![limit])
                                    .min(100.0)
                                    .max(500.0)
                                    .step(20.0)
                                    .thumb_labels(vec!["Monthly budget in dollars".to_string()])
                                    .on_value_change(move |next: Vec<f64>| budget.set(next[0])),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .children(current.into_iter().enumerate().map(|(index, alert)| {
                        Label::new()
                            .key(index)
                            .look(alert_look_of(is_fired(&alert, limit, today)))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .svg_look(|look| look.size_4()),
                                    )
                                    .map(|parent| {
                                        if is_fired(&alert, limit, today) {
                                            return parent.child(
                                                TriangleAlertIcon::new().look(cn([
                                                    Look::new()
                                                        .text_color(theme().warning_foreground),
                                                    enter_look(),
                                                ])),
                                            );
                                        }
                                        if alert.is_on {
                                            return parent.child(BellIcon::new());
                                        }
                                        parent.child(BellOffIcon::new())
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                                    .child(div().child(alert.title))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(relative(1.5))
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .child(format!(
                                                "{}. {}",
                                                alert.action,
                                                alert_line_of(&alert, limit, today)
                                            )),
                                    ),
                            )
                            .child(Switch::new().checked(alert.is_on).on_checked_change({
                                let alerts = alerts.clone();
                                move |next: bool| alerts.write()[index].is_on = next
                            }))
                    })),
            )
    }
}

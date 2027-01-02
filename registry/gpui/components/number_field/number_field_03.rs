use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::number_field::{
    Currency, NumberField, NumberFormatOptions, NumberStyle,
};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .grid()
        .w_full()
        .min_w_0()
        .max_w(rems(42.0))
        .gap_6()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .sm(|look| look.grid_columns(&[Track::Rem(13.0), Track::Fr(1.0)]))
}

fn bar_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .origin(0.5, 1.0)
        .flex_col()
        .justify_end()
        .gap_px()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

const FIRST_AMOUNT: f64 = 18_000.0;

const FIRST_RATE: f64 = 4.5;

const FIRST_YEARS: f64 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Year {
    number: u32,
    interest: f64,
    capital: f64,
}

fn currency_format() -> NumberFormatOptions {
    NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        maximum_fraction_digits: Some(0),
        ..NumberFormatOptions::new()
    }
}

fn monthly_of(amount: f64, rate: f64, years: f64) -> f64 {
    let months = years * 12.0;
    let monthly_rate = rate / 1200.0;
    if monthly_rate == 0.0 {
        return amount / months;
    }
    let growth = (1.0 + monthly_rate).powf(-months);
    amount * monthly_rate / (1.0 - growth)
}

fn schedule_of(amount: f64, rate: f64, years: f64) -> Vec<Year> {
    let payment = monthly_of(amount, rate, years);
    let monthly_rate = rate / 1200.0;
    let mut left = amount;
    let mut schedule = Vec::new();
    for number in 1..=years as u32 {
        let mut interest = 0.0;
        for _ in 0..12 {
            let due = left * monthly_rate;
            interest += due;
            left -= payment - due;
        }
        schedule.push(Year {
            number,
            interest,
            capital: payment * 12.0 - interest,
        });
    }
    schedule
}

fn money_of(amount: f64) -> String {
    let whole = amount.round() as u64;
    let thousands = whole / 1000;
    let rest = whole % 1000;
    if thousands == 0 {
        return format!("${rest}");
    }
    format!("${thousands},{rest:03}")
}

fn part_style_of(part: f64, whole: f64) -> Look {
    let share = part / whole * 100.0;
    Look::new().h(relative(share as f32 / 100.0))
}

pub struct NumberField03 {
    key: Key,
}

component!(NumberField03);
ndekoui_gpui::default_new!(NumberField03);

#[allow(dead_code)]
impl NumberField03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NumberField03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let amount = use_signal(window, cx, || FIRST_AMOUNT);
        let rate = use_signal(window, cx, || FIRST_RATE);
        let years = use_signal(window, cx, || FIRST_YEARS);
        let monthly = monthly_of(amount(), rate(), years());
        let schedule = schedule_of(amount(), rate(), years());
        let interest: f64 = schedule.iter().map(|year| year.interest).sum();
        let yearly = monthly * 12.0;
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Loan calculator")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .child(
                        NumberField::new()
                            .label("Amount to borrow")
                            .value(amount())
                            .min(1_000.0)
                            .max(90_000.0)
                            .step(500.0)
                            .format(currency_format())
                            .on_value_change(move |next: Option<f64>| {
                                amount.set(next.unwrap_or(FIRST_AMOUNT))
                            }),
                    )
                    .child(
                        NumberField::new()
                            .label("Yearly rate, in percent")
                            .value(rate())
                            .min(0.0)
                            .max(15.0)
                            .step(0.1)
                            .on_value_change(move |next: Option<f64>| {
                                rate.set(next.unwrap_or(FIRST_RATE))
                            }),
                    )
                    .child(
                        NumberField::new()
                            .label("Years to pay back")
                            .description("Drag a label sideways to try values quickly.")
                            .value(years())
                            .min(1.0)
                            .max(15.0)
                            .on_value_change(move |next: Option<f64>| {
                                years.set(next.unwrap_or(FIRST_YEARS).round())
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_4())
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Each month, illustrative"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(money_of(monthly)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!("{} of interest in total", money_of(interest))),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().h(rems(9.0)).items_end().gap_1())
                            .role(Role::Image)
                            .aria_label("Interest and capital paid each year")
                            .children(schedule.into_iter().map(|year| {
                                div()
                                    .id(year.number.to_string())
                                    .look(
                                        Look::new()
                                            .flex()
                                            .h_full()
                                            .min_w_0()
                                            .flex_1()
                                            .flex_col()
                                            .gap_1(),
                                    )
                                    .child(
                                        div()
                                            .look(bar_look())
                                            .child(div().look(cn([
                                                Look::new().rounded_t_xs().bg(theme().series_3),
                                                part_style_of(year.interest, yearly),
                                            ])))
                                            .child(div().look(cn([
                                                Look::new().rounded_b_xs().bg(theme().series_1),
                                                part_style_of(year.capital, yearly),
                                            ]))),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_center()
                                                    .text_size(px(11.0))
                                                    .tabular(),
                                            )
                                            .child(year.number.to_string()),
                                    )
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .gap_4()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1p5())
                                    .child(div().look(cn([
                                        Look::new().size_2().rounded_full(),
                                        Look::new().bg(theme().series_3),
                                    ])))
                                    .child("Interest"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1p5())
                                    .child(div().look(cn([
                                        Look::new().size_2().rounded_full(),
                                        Look::new().bg(theme().series_1),
                                    ])))
                                    .child("Capital"),
                            ),
                    ),
            )
    }
}

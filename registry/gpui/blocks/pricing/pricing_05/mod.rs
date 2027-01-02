pub mod data;
pub mod pattern_frame;

use gpui::Role;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::wash::Wash;

use self::data::{BillingPeriod, PLAN, SECTION};
use self::pattern_frame::PatternFrame;

const MONTHS_PER_YEAR: f64 = 12.0;

const MONTHLY: &str = "monthly";

const YEARLY: &str = "yearly";

const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const LOOP_AFTER_MS: f64 = 2000.0;

fn periods() -> Vec<Segment> {
    vec![
        Segment::new(MONTHLY, "Monthly"),
        Segment::new(YEARLY, "Yearly"),
    ]
}

fn period_value_of(period: BillingPeriod) -> &'static str {
    match period {
        BillingPeriod::Monthly => MONTHLY,
        BillingPeriod::Yearly => YEARLY,
    }
}

fn period_of_value(value: &str) -> Option<BillingPeriod> {
    match value {
        MONTHLY => Some(BillingPeriod::Monthly),
        YEARLY => Some(BillingPeriod::Yearly),
        _ => None,
    }
}

fn period_order_of(period: BillingPeriod) -> f64 {
    match period {
        BillingPeriod::Monthly => 0.0,
        BillingPeriod::Yearly => 1.0,
    }
}

fn format_price(amount: f64) -> String {
    let options = PRICE_FORMAT;
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(amount)
}

fn monthly_figure_of(period: BillingPeriod) -> f64 {
    if period == BillingPeriod::Yearly {
        let yearly = f64::from(PLAN.yearly_price);
        return yearly / MONTHS_PER_YEAR;
    }
    f64::from(PLAN.monthly_price)
}

fn billing_note_of(period: BillingPeriod) -> String {
    if period == BillingPeriod::Yearly {
        let yearly = f64::from(PLAN.yearly_price);
        let total = format_price(yearly);
        return format!("Billed {total} once a year");
    }
    "Billed every month".to_string()
}

fn announcement_of(period: BillingPeriod) -> String {
    let figure = monthly_figure_of(period);
    let price = format_price(figure);
    let note = billing_note_of(period);
    format!("{price} a month. {note}.")
}

pub struct Pricing05 {
    key: Key,
}

component!(Pricing05);
ndekoui_gpui::default_new!(Pricing05);

#[allow(dead_code)]
impl Pricing05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pricing05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let period = use_signal(window, cx, || BillingPeriod::Monthly);
        let announcement = use_signal(window, cx, String::new);
        let change_period = {
            let announcement = announcement.clone();
            let period = period.clone();
            move |value: String| {
                let Some(next) = period_of_value(&value) else {
                    return;
                };
                period.set(next);
                announcement.set(announcement_of(next));
            }
        };
        let start_over = {
            let period = period.clone();
            move || period.set(BillingPeriod::Monthly)
        };
        let steps = vec![
            AutoplayStep::new(2600.0, {
                let period = period.clone();
                move || period.set(BillingPeriod::Yearly)
            }),
            AutoplayStep::new(3400.0, {
                let period = period.clone();
                move || period.set(BillingPeriod::Monthly)
            }),
        ];
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(start_over);
        let autoplay = use_autoplay(window, cx, steps, options);
        let current_period = period();
        let figure = monthly_figure_of(current_period);
        let note = billing_note_of(current_period);
        let period_order = period_order_of(current_period);
        let period_value = period_value_of(current_period);
        let message = announcement();
        div()
            .look(Look::new().container())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(64.0))
                            .flex_col()
                            .items_center()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .max_w(rems(36.0))
                                    .flex_col()
                                    .items_center()
                                    .gap_3()
                                    .text_center(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(672.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SECTION.description),
                            ),
                    )
                    .child(
                        PatternFrame::new()
                            .look(Look::new().w_full().max_w(rems(36.0)))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .surface_brand()
                                            .relative()
                                            .flex()
                                            .flex_col()
                                            .gap_6()
                                            .rounded(theme().radius_xl)
                                            .p_6()
                                            .at_container(px(448.0), |look| look.p_7()),
                                    )
                                    .child(Wash::new())
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_3())
                                            .child(
                                                CompanyMark::new()
                                                    .seed(PLAN.product)
                                                    .size(CompanyMarkSize::Lg),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .min_w_0()
                                                            .flex_col()
                                                            .gap_0p5(),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_sm()
                                                                    .line_height(rems(1.25))
                                                                    .font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ),
                                                            )
                                                            .child(PLAN.product),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(PLAN.description),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .gap_2(),
                                            )
                                            .child(
                                                Segments::new()
                                                    .value(period_value)
                                                    .segments(periods())
                                                    .on_value_change(change_period)
                                                    .label("Billing period"),
                                            )
                                            .child(
                                                Badge::new()
                                                    .variant(BadgeVariant::Secondary)
                                                    .child(PLAN.yearly_note),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .items_baseline()
                                                            .gap_1p5(),
                                                    )
                                                    .child(
                                                        MotionNumber::new()
                                                            .look(
                                                                Look::new()
                                                                    .text_size(rems(3.0))
                                                                    .line_height(relative(1.0))
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    ),
                                                            )
                                                            .value(figure)
                                                            .format(PRICE_FORMAT),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child("per month"),
                                                    ),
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
                                                    .child(
                                                        WordRoll::new()
                                                            .text(note)
                                                            .value(period_order),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::Lg)
                                            .href("#")
                                            .child(PLAN.action),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_2p5()
                                                    .text_size(px(13.0)),
                                            )
                                            .role(Role::List)
                                            .children(PLAN.features.iter().map(|feature| {
                                                div()
                                                    .id(*feature)
                                                    .look(
                                                        Look::new().flex().items_center().gap_2p5(),
                                                    )
                                                    .child(
                                                        div().look(
                                                            Look::new()
                                                                .bg(theme()
                                                                    .foreground
                                                                    .opacity(0.25))
                                                                .size_1()
                                                                .flex_shrink_0()
                                                                .rounded_full(),
                                                        ),
                                                    )
                                                    .child(*feature)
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
                                            .child(PLAN.trial),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_center()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(SECTION.footnote),
                    )
                    .child(autoplay.probe()),
            )
            .child(LiveRegion::new().message(message))
    }
}

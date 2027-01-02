pub mod data;

use gpui::Role;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};
use crate::components::ui::wash::Wash;

use self::data::{BillingPeriod, DEFAULT_PERIOD, PLANS, Plan, SECTION};

const MONTHS_PER_YEAR: i32 = 12;

fn period_order_entry_of(billing_period: BillingPeriod) -> i32 {
    match billing_period {
        BillingPeriod::Monthly => 0,
        BillingPeriod::Yearly => 1,
    }
}

fn plan_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn is_billing_period(value: BillingPeriod) -> bool {
    let is_monthly = value == BillingPeriod::Monthly;
    let is_yearly = value == BillingPeriod::Yearly;
    is_monthly || is_yearly
}

fn format_price(amount: i32) -> String {
    price_formatter(f64::from(amount))
}

fn monthly_figure_of(plan: &'static Plan, period: BillingPeriod) -> f64 {
    if period == BillingPeriod::Yearly {
        return f64::from(plan.yearly_price) / f64::from(MONTHS_PER_YEAR);
    }
    f64::from(plan.monthly_price)
}

fn billing_note_of(plan: &'static Plan, period: BillingPeriod) -> String {
    if period == BillingPeriod::Yearly {
        let total = format_price(plan.yearly_price);
        return format!("Billed {total} once a year");
    }
    "Billed every month".to_string()
}

fn surface_of(plan: &'static Plan) -> Look {
    if plan.is_featured {
        return Look::new().surface_brand();
    }
    plan_surface_look()
}

fn action_variant_of(plan: &'static Plan) -> ButtonVariant {
    if plan.is_featured {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

impl PartialEq for Plan {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn price_formatter(value: f64) -> String {
    let options = PRICE_FORMAT;
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn billing_period_from_text(text: &str) -> Option<BillingPeriod> {
    match text {
        "monthly" => Some(BillingPeriod::Monthly),
        "yearly" => Some(BillingPeriod::Yearly),
        _ => None,
    }
}

fn billing_period_text(billing_period: BillingPeriod) -> &'static str {
    match billing_period {
        BillingPeriod::Monthly => "monthly",
        BillingPeriod::Yearly => "yearly",
    }
}

struct PlanCard {
    key: Key,
    plan: &'static Plan,
    period: BillingPeriod,
}

component!(PlanCard);

impl PlanCard {
    #[track_caller]
    pub fn new(plan: &'static Plan, period: BillingPeriod) -> Self {
        Self {
            key: Key::here(),
            plan,
            period,
        }
    }
}

impl RenderOnce for PlanCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { plan, period, .. } = self;

        let figure = monthly_figure_of(plan, period);
        let note = billing_note_of(plan, period);
        let period_order = period_order_entry_of(period);
        let surface = surface_of(plan);
        let action_variant = action_variant_of(plan);
        let look = cn([
            Look::new()
                .relative()
                .flex()
                .flex_col()
                .gap_6()
                .rounded(theme().radius_xl)
                .p_6()
                .sm(|look| look.p_7()),
            surface,
        ]);
        let period_order_value = f64::from(period_order);
        div()
            .look(look)
            .when(plan.is_featured, |parent| parent.child(Wash::new()))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(plan.name),
                            )
                            .when_some(plan.tag, |parent, tag| {
                                parent.child(Chip::new().child(tag))
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(plan.description),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_1p5())
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_size(rems(2.25))
                                            .line_height(rems(2.5))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(figure)
                                    .format(PRICE_FORMAT),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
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
                            .child(WordRoll::new().text(note).value(period_order_value)),
                    ),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Lg)
                    .variant(action_variant)
                    .href("#")
                    .child(plan.action),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5().text_size(px(13.0)))
                    .role(Role::List)
                    .children(plan.features.iter().copied().map(|feature| {
                        div()
                            .id(feature)
                            .look(Look::new().flex().items_center().gap_2p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.25))
                                            .size_1()
                                            .flex_shrink_0()
                                            .rounded_full(),
                                    )
                                    .data("aria-hidden", true),
                            )
                            .child(feature)
                    })),
            )
    }
}

pub struct Pricing01 {
    key: Key,
}

component!(Pricing01);
ndekoui_gpui::default_new!(Pricing01);

#[allow(dead_code)]
impl Pricing01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pricing01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let period: Signal<BillingPeriod> = use_signal(window, cx, || DEFAULT_PERIOD);
        let value = billing_period_text(period());
        let change_period = {
            let period = period.clone();
            move |value: String| {
                if let Some(value) = billing_period_from_text(&value)
                    && is_billing_period(value)
                {
                    period.set(value);
                }
            }
        };
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_16()
                    .sm(|look| look.px_6().py_24())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(56.0))
                            .flex_col()
                            .gap_10(),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().gap_6().md(|look| {
                                look.grid_columns(&[Track::Fr(1.0), Track::Auto])
                                    .items_end()
                            }))
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .sm(|look| {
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
                                                    .max_w(rems(32.0))
                                                    .text_base()
                                                    .line_height(rems(1.5)),
                                            )
                                            .child(SECTION.description),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3())
                                    .child(
                                        Tabs::new()
                                            .value(value)
                                            .on_value_change(change_period)
                                            .child(
                                                TabsList::new()
                                                    .variant(TabsListVariant::Segmented)
                                                    .aria_label("Billing period")
                                                    .child(
                                                        TabsTab::new()
                                                            .value("monthly")
                                                            .child("Monthly"),
                                                    )
                                                    .child(
                                                        TabsTab::new()
                                                            .value("yearly")
                                                            .child("Yearly"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        Badge::new()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .variant(BadgeVariant::Secondary)
                                            .child(SECTION.yearly_note),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().gap_4().md(|look| look.grid_cols(2)))
                            .children(
                                PLANS
                                    .iter()
                                    .map(|plan| PlanCard::new(plan, period()).key(plan.id)),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(SECTION.footnote),
                    ),
            )
    }
}

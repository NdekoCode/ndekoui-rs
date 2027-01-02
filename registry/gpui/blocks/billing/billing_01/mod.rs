pub mod billing_model;
pub mod data;
pub mod save_button;
pub mod spend_cap;
pub mod usage_meters;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;

use self::billing_model::{
    MONEY_FORMAT, MONEY_LOCALE, SpendCap, days_label_of, format_whole_money, on_demand_total,
};
use self::data::{INITIAL_CAP, PLAN};
use self::spend_cap::SpendCapCard;
use self::usage_meters::UsageMeters;

fn card_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn charged_on_demand_of(cap: SpendCap, spent: f64) -> f64 {
    if !cap.is_capped {
        return spent;
    }
    spent.min(cap.amount)
}

pub struct Billing01 {
    key: Key,
}

component!(Billing01);
ndekoui_gpui::default_new!(Billing01);

#[allow(dead_code)]
impl Billing01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Billing01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cap = use_signal(window, cx, || INITIAL_CAP);
        let spent = on_demand_total();
        let current_cap = cap();
        let charged_on_demand = charged_on_demand_of(current_cap, spent);
        let estimate = PLAN.monthly_price + charged_on_demand;
        let plan_price = format_whole_money(PLAN.monthly_price);
        let resets_in = days_label_of(PLAN.resets_in_days);
        let invoice_look = cn([
            card_surface_look(),
            Look::new()
                .flex()
                .flex_wrap()
                .items_end()
                .justify_between()
                .gap_x_6()
                .gap_y_3()
                .p_4()
                .sm(|look| look.p_5()),
        ]);
        let usage_look = cn([
            card_surface_look(),
            Look::new()
                .flex()
                .flex_col()
                .gap_5()
                .p_4()
                .sm(|look| look.p_5()),
        ]);
        let spending_look = cn([card_surface_look(), Look::new().p_4().sm(|look| look.p_5())]);
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(48.0))
                            .flex_col()
                            .gap_4()
                            .px_4()
                            .py_6()
                            .md(|look| look.px_6().py_10()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(PLAN.workspace),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance(),
                                    )
                                    .child("Usage and billing"),
                            ),
                    )
                    .child(
                        div()
                            .look(invoice_look)
                            .role(Role::Region)
                            .aria_label("Next invoice")
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(format!("Next invoice, {}", PLAN.renews_on)),
                                    )
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .value(estimate)
                                            .locale(MONEY_LOCALE)
                                            .format(MONEY_FORMAT),
                                    )
                                    .child(
                                        html::inline()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(format!(
                                                "{} {plan_price}, on demand ",
                                                PLAN.name
                                            ))
                                            .child(
                                                MotionNumber::new()
                                                    .value(charged_on_demand)
                                                    .locale(MONEY_LOCALE)
                                                    .format(MONEY_FORMAT),
                                            ),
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
                                    .child(format!(
                                        "Usage resets in {resets_in} · Illustrative figures"
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .look(usage_look)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("This month"),
                            )
                            .child(UsageMeters::new()),
                    )
                    .child(
                        div()
                            .look(spending_look)
                            .role(Role::Region)
                            .aria_label("On-demand spending")
                            .child(
                                SpendCapCard::new(current_cap)
                                    .spent(spent)
                                    .on_cap_change(move |next_cap: SpendCap| cap.set(next_cap)),
                            ),
                    ),
            )
    }
}

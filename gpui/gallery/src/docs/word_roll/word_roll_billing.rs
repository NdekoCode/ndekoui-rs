use gpui::Role;
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

const MONTHLY: &str = "monthly";

const YEARLY: &str = "yearly";

const BILLINGS: [&str; 2] = [MONTHLY, YEARLY];

#[derive(Clone)]
struct BillingPlan {
    monthly_figure: u32,
    note: &'static str,
}

const MONTHLY_PLAN: BillingPlan = BillingPlan {
    monthly_figure: 16,
    note: "Billed every month",
};

const YEARLY_PLAN: BillingPlan = BillingPlan {
    monthly_figure: 12,
    note: "Billed $144 once a year",
};

const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn is_billing(value: &str) -> bool {
    BILLINGS.contains(&value)
}

fn plan_of(billing: &str) -> &'static BillingPlan {
    if billing == YEARLY {
        return &YEARLY_PLAN;
    }
    &MONTHLY_PLAN
}

fn billing_order_of(billing: &str) -> f64 {
    let mut order = 0.0;
    for known in BILLINGS {
        if known == billing {
            return order;
        }
        order += 1.0;
    }
    -1.0
}

pub struct WordRollBilling {
    key: Key,
}

component!(WordRollBilling);
ndekoui_gpui::default_new!(WordRollBilling);

#[allow(dead_code)]
impl WordRollBilling {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WordRollBilling {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let billing = use_signal(window, cx, || MONTHLY.to_string());
        let current = billing();
        let plan = plan_of(&current);
        let monthly_figure = f64::from(plan.monthly_figure);
        let billing_order = billing_order_of(&current);

        let select_billing = move |next_billing: String| {
            let is_known = is_billing(&next_billing);
            if is_known {
                billing.set(next_billing);
            }
        };

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Studio plan"),
                    )
                    .child(
                        Tabs::new()
                            .value(current)
                            .on_value_change(select_billing)
                            .child(
                                TabsList::new()
                                    .variant(TabsListVariant::Segmented)
                                    .aria_label("Billing period")
                                    .child(TabsTab::new().value(MONTHLY).child("Monthly"))
                                    .child(TabsTab::new().value(YEARLY).child("Yearly")),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .role(Role::Status)
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_1p5())
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .text_size(rems(2.25))
                                            .line_height(rems(2.5))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(monthly_figure)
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
                        WordRoll::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .text(plan.note)
                            .value(billing_order),
                    ),
            )
    }
}

pub mod data;

use gpui::prelude::*;
use gpui::{
    Context, Div, FontWeight, IntoElement, Render, SharedString, Window, black, div, px, relative,
};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::tabs::SegmentedTabs;
use crate::components::ui::wash::Wash;
use ndekoui_gpui::theme::{FONT, Theme, drop, ring};

use self::data::{BillingPeriod, DEFAULT_PERIOD, PLANS, Plan, SECTION};

const MONTHS_PER_YEAR: i32 = 12;
const MONTHLY: &str = "monthly";
const YEARLY: &str = "yearly";
const TWO_COLUMNS_FROM: f32 = 768.0;

pub struct Pricing01 {
    period: BillingPeriod,
}

impl Default for Pricing01 {
    fn default() -> Self {
        Self {
            period: DEFAULT_PERIOD,
        }
    }
}

fn monthly_figure_of(plan: &Plan, period: BillingPeriod) -> i32 {
    match period {
        BillingPeriod::Monthly => plan.monthly_price,
        BillingPeriod::Yearly => plan.yearly_price / MONTHS_PER_YEAR,
    }
}

fn billing_note_of(plan: &Plan, period: BillingPeriod) -> String {
    match period {
        BillingPeriod::Monthly => "Billed every month".to_string(),
        BillingPeriod::Yearly => format!("Billed ${} once a year", plan.yearly_price),
    }
}

fn feature_of(feature: &'static str, theme: &Theme) -> Div {
    let dot = div()
        .flex_shrink_0()
        .size(px(4.0))
        .rounded_full()
        .bg(theme.foreground.opacity(0.25));
    div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(dot)
        .child(feature)
}

fn plan_card(plan: &'static Plan, period: BillingPeriod, theme: &Theme) -> Div {
    let radius = px(14.0);
    let edge = if plan.is_featured {
        theme.border.blend(theme.primary.opacity(0.35))
    } else {
        theme.border
    };
    let fill = if theme.is_dark && !plan.is_featured {
        theme.background.blend(theme.foreground.opacity(0.03))
    } else {
        theme.card
    };
    let action_variant = if plan.is_featured {
        ButtonVariant::Default
    } else {
        ButtonVariant::Outline
    };
    let figure = monthly_figure_of(plan, period);
    let muted = theme.muted_foreground;
    let name = div()
        .text_size(px(14.0))
        .font_weight(FontWeight::MEDIUM)
        .child(plan.name);
    let heading = div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(20.0))
        .child(name)
        .children(plan.tag.map(Chip::new));
    let description = div()
        .text_size(px(13.0))
        .text_color(muted)
        .child(plan.description);
    let amount = div()
        .text_size(px(36.0))
        .line_height(px(40.0))
        .font_weight(FontWeight::SEMIBOLD)
        .child(format!("${figure}"));
    let price = div()
        .flex()
        .items_baseline()
        .gap(px(6.0))
        .child(amount)
        .child(
            div()
                .text_size(px(13.0))
                .text_color(muted)
                .child("per month"),
        );
    let note = div()
        .text_size(px(12.0))
        .text_color(muted)
        .child(billing_note_of(plan, period));
    let action = Button::new(plan.id)
        .size(ButtonSize::Lg)
        .variant(action_variant)
        .child(plan.action);
    let features = plan
        .features
        .iter()
        .map(|feature| feature_of(feature, theme));

    div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .gap_6()
        .p(px(28.0))
        .rounded(radius)
        .bg(fill)
        .shadow(vec![
            ring(edge, px(1.0)),
            drop(black().opacity(0.04), px(1.0), px(2.0)),
        ])
        .when(plan.is_featured, |card| card.child(Wash::new(radius)))
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(heading)
                .child(description),
        )
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .gap_1()
                .child(price)
                .child(note),
        )
        .child(action)
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .text_size(px(13.0))
                .children(features),
        )
}

impl Render for Pricing01 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let period = self.period;
        let is_wide = window.viewport_size().width >= px(TWO_COLUMNS_FROM);
        let value = match period {
            BillingPeriod::Monthly => MONTHLY,
            BillingPeriod::Yearly => YEARLY,
        };
        let change = cx.listener(|this, value: &SharedString, _window, cx| {
            this.period = if value.as_ref() == YEARLY {
                BillingPeriod::Yearly
            } else {
                BillingPeriod::Monthly
            };
            cx.notify();
        });
        let title = div()
            .text_size(px(if is_wide { 30.0 } else { 24.0 }))
            .line_height(relative(1.2))
            .font_weight(FontWeight::SEMIBOLD)
            .child(SECTION.title);
        let description = div()
            .max_w(px(512.0))
            .text_size(px(16.0))
            .line_height(px(24.0))
            .text_color(theme.muted_foreground)
            .child(SECTION.description);
        let tabs = SegmentedTabs::new("billing-period", value)
            .tab(MONTHLY, "Monthly")
            .tab(YEARLY, "Yearly")
            .on_change(change);
        let controls = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_3()
            .child(tabs)
            .child(Badge::new(SECTION.yearly_note).variant(BadgeVariant::Secondary));
        let heading = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap_3()
            .child(title)
            .child(description);
        let top = div()
            .flex()
            .gap_6()
            .map(|top| {
                if is_wide {
                    return top.items_end();
                }
                top.flex_col()
            })
            .child(heading)
            .child(controls);
        let plans = PLANS.iter().map(|plan| plan_card(plan, period, &theme));
        let cards = div()
            .flex()
            .gap_4()
            .when(!is_wide, |cards| cards.flex_col())
            .children(plans);
        let footnote = div()
            .text_size(px(12.0))
            .text_color(theme.muted_foreground)
            .child(SECTION.footnote);
        let column = div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(896.0))
            .gap(px(40.0))
            .child(top)
            .child(cards)
            .child(footnote);

        div()
            .size_full()
            .flex()
            .justify_center()
            .px(px(if is_wide { 32.0 } else { 16.0 }))
            .py(px(if is_wide { 96.0 } else { 64.0 }))
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(FONT)
            .child(column)
    }
}

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::InfoIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{BillingPeriod, SECTION};
use super::pricing_model::{
    CapNotice, Estimate, MONEY_FORMAT, format_money, format_rate, period_order_of,
    yearly_seat_bill_of,
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The amount keeps its place while its digits roll; only a change of
/// period rolls the words around it.
fn billing_words_of(period: BillingPeriod, estimate: &Estimate) -> Vec<WordRollWord> {
    if period == BillingPeriod::Monthly {
        return vec!["Billed".into(), "every".into(), "month".into()];
    }
    let yearly_bill = yearly_seat_bill_of(estimate);
    let text = format_money(yearly_bill);
    let number = rsx! {
        MotionNumber { value: yearly_bill, format: MONEY_FORMAT }
    };
    let amount = WordRollWord::node("yearly-bill", text, number);
    vec![
        "Seats".into(),
        "billed".into(),
        amount,
        "once".into(),
        "a".into(),
        "year".into(),
    ]
}

#[component]
fn Line(term: &'static str, detail: Element, children: Element) -> Element {
    rsx! {
        div { class: "flex items-start justify-between gap-3",
            dt { class: "flex min-w-0 flex-col gap-0.5",
                span { "{term}" }
                span { class: "text-muted-foreground text-xs tabular-nums", {detail} }
            }
            dd { class: "font-medium tabular-nums", {children} }
        }
    }
}

#[component]
fn Notice(notice: CapNotice, is_fix_pressed: bool, on_fix: EventHandler<()>) -> Element {
    let total = format_money(notice.total);
    let name = notice.plan.name;
    let seats = notice.seats;
    let sentence = format!(
        "{name} holds up to {seats} seats. With {seats} seats there, your month comes to {total}."
    );
    let action = format!("Use {seats} seats on {name}");
    let pressed = pressed_quiet_of(is_fix_pressed);
    let classes = cn(&["ms-6 self-start", pressed]);
    rsx! {
        div { class: "pt-4",
            div { class: "bg-info/10 flex flex-col gap-2.5 rounded-lg p-3",
                p { class: "flex gap-2 text-[13px] text-pretty",
                    InfoIcon { class: "text-info-foreground mt-0.5 size-4 shrink-0" }
                    span { "{sentence}" }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_fix.call(()),
                    class: classes,
                    "{action}"
                }
            }
        }
    }
}

/// The month on the plan that fits, line by line, with the seat-cap notice
/// and its fix.
#[component]
pub fn EstimateCard(
    estimate: Estimate,
    period: BillingPeriod,
    notice: Option<CapNotice>,
    is_fix_pressed: bool,
    on_fix: EventHandler<()>,
) -> Element {
    let mut start_link = use_signal(|| None::<Rc<MountedData>>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence_motion = row_presence_of(should_reduce_motion());
    let has_notice = notice.is_some();
    let presence = use_presence(has_notice, presence_motion);
    // The notice that shows, or the last one while it folds away.
    let mut kept_notice = use_hook(|| CopyValue::new(notice));
    let last_notice = kept_notice.cloned();
    let shown_notice = notice.or(last_notice);
    kept_notice.set(shown_notice);
    let plan_name = estimate.plan.name;
    let title = format!("Your month on {plan_name}");
    let action = format!("Start with {plan_name}");
    let extra_hour_price = format_rate(estimate.plan.price_per_extra_hour);
    let billing_words = billing_words_of(period, &estimate);
    let period_order = period_order_of(period);
    // The fix folds the notice away with the button that was pressed: the
    // focus goes on to the next action.
    let fix_by_hand = move |()| {
        on_fix.call(());
        let Some(link) = start_link.cloned() else {
            return;
        };
        spawn(async move {
            let _ = link.set_focus(true).await;
        });
    };
    let seats_detail = rsx! {
        MotionNumber { value: estimate.seats }
        " × "
        MotionNumber { value: estimate.seat_price, format: MONEY_FORMAT }
    };
    let hours_detail = rsx! {
        MotionNumber { value: estimate.included_hours }
        " included with the seats"
    };
    let extra_detail = rsx! {
        MotionNumber { value: estimate.extra_hours }
        " × {extra_hour_price}"
    };
    rsx! {
        section { aria_label: "Your estimate", class: CARD,
            div { class: "flex items-center justify-between gap-3",
                h3 { class: "min-w-0 text-sm font-medium",
                    WordRoll { text: title }
                }
                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
            }
            dl { class: "mt-4 flex flex-col gap-3 text-[13px]",
                Line { term: "Seats", detail: seats_detail,
                    MotionNumber { value: estimate.seat_cost, format: MONEY_FORMAT }
                }
                Line { term: "Hours recorded", detail: hours_detail,
                    MotionNumber { value: estimate.recorded_hours, suffix: " h" }
                }
                Line { term: "Extra hours", detail: extra_detail,
                    MotionNumber { value: estimate.extra_cost, format: MONEY_FORMAT }
                }
            }
            div { class: "bg-foreground/[0.04] mt-4 flex flex-col gap-1 rounded-lg p-3",
                div { class: "flex items-baseline justify-between gap-3",
                    span { class: "text-[13px]", "Total per month" }
                    MotionNumber {
                        value: estimate.total,
                        format: MONEY_FORMAT,
                        class: "text-[1.75rem] leading-none font-semibold",
                    }
                }
                p { class: "text-muted-foreground text-xs tabular-nums",
                    WordRoll { words: billing_words, value: period_order }
                }
            }
            if presence.is_mounted() {
                div {
                    class: "overflow-hidden",
                    style: presence.style(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    if let Some(shown) = shown_notice {
                        Notice {
                            notice: shown,
                            is_fix_pressed,
                            on_fix: fix_by_hand,
                        }
                    }
                }
            }
            Button {
                size: ButtonSize::Lg,
                href: "#",
                class: "mt-5 w-full",
                onmounted: move |event: MountedEvent| start_link.set(Some(event.data())),
                WordRoll { text: action }
            }
            p { class: "text-muted-foreground mt-3 text-xs text-pretty", "{SECTION.footnote}" }
        }
    }
}

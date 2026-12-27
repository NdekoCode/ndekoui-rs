use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::segments::{Segment, Segments};

use super::model::{Billing, Order, PLANS, Plan, money_of};

const PLAN: &str = "has-[:focus-visible]:ring-ring/25 flex cursor-pointer items-center gap-3 rounded-lg px-3 py-3 transition-colors duration-150 has-[:focus-visible]:ring-[3px]";

fn plan_look_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "bg-primary/10";
    }
    "hover:bg-foreground/[0.04]"
}

fn cycle_of(is_yearly: bool) -> &'static str {
    if is_yearly {
        return "yearly";
    }
    "monthly"
}

#[component]
fn PlanRow(plan: Plan, billing: Signal<Billing>) -> Element {
    let draft = billing.read().draft;
    let is_current = billing.read().is_current(plan);
    let is_chosen = draft.plan == plan;
    let price = money_of(Order { plan, ..draft }.seat_cents());
    rsx! {
        label { class: cn(&[PLAN, plan_look_of(is_chosen)]),
            RadioGroupItem { value: plan.label(), aria_label: plan.label() }
            span { class: "min-w-0 flex-1",
                span { class: "flex items-center gap-2 text-[13px] font-medium",
                    "{plan.label()}"
                    if is_current {
                        Badge { variant: BadgeVariant::Secondary, "Yours" }
                    }
                }
                span { class: "text-muted-foreground block truncate text-xs", "{plan.hint()}" }
            }
            span { class: "shrink-0 text-right text-[13px] font-medium tabular-nums",
                "{price}"
                span { class: "text-muted-foreground block text-xs font-normal", "each seat" }
            }
        }
    }
}

#[component]
pub fn OrderForm(billing: Signal<Billing>) -> Element {
    let mut billing = billing;
    let draft = billing.read().draft;
    let can_add = billing.read().can_add_seat();
    let can_remove = billing.read().can_remove_seat();
    let is_paying = billing.read().is_paying;
    rsx! {
        div { "inert": is_paying.then_some(true), class: "flex flex-col gap-5",
            div { class: "flex flex-wrap items-center justify-between gap-2",
                h2 { class: "text-sm font-medium", "Plan" }
                Segments {
                    label: "Paid",
                    value: cycle_of(draft.is_yearly),
                    segments: vec![Segment::new("monthly", "Monthly"), Segment::new("yearly", "Yearly, 20% less")],
                    on_value_change: move |id: String| billing.write().draft.is_yearly = id == "yearly",
                }
            }
            RadioGroup {
                value: draft.plan.label(),
                aria_label: "Plan",
                class: "-mx-3 flex flex-col gap-0.5",
                on_value_change: move |label: String| {
                    if let Some(plan) = Plan::named(&label) {
                        billing.write().draft.plan = plan;
                    }
                },
                for plan in PLANS {
                    PlanRow { key: "{plan.label()}", plan, billing }
                }
            }
            div { class: "flex items-center justify-between gap-3",
                div {
                    p { class: "text-[13px] font-medium", "Seats" }
                    p { class: "text-muted-foreground text-xs", "6 people use one today" }
                }
                div { role: "group", aria_label: "Seats", class: "flex items-center gap-1",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::IconSm,
                        disabled: !can_remove,
                        aria_label: "Remove a seat",
                        onclick: move |_| billing.write().remove_seat(),
                        MinusIcon {}
                    }
                    output { "aria-live": "polite", class: "w-10 text-center text-sm font-semibold tabular-nums", "{draft.seats}" }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::IconSm,
                        disabled: !can_add,
                        aria_label: "Add a seat",
                        onclick: move |_| billing.write().add_seat(),
                        PlusIcon {}
                    }
                }
            }
        }
    }
}

#[component]
pub fn Summary(billing: Signal<Billing>) -> Element {
    let mut billing = billing;
    let draft = billing.read().draft;
    let is_changed = billing.read().is_changed();
    let is_paying = billing.read().is_paying;
    let lines = billing.read().lines();
    let due = money_of(billing.read().due());
    let pay_label = billing.read().pay_label();
    rsx! {
        div { class: "bg-foreground/[0.03] flex flex-col gap-4 rounded-lg p-4",
            div {
                p { class: "text-muted-foreground text-xs", "Each month" }
                p { class: "text-2xl font-semibold tabular-nums", "{money_of(draft.month_cents())}" }
            }
            if is_changed {
                dl { class: "flex flex-col gap-2 text-[13px] transition-opacity duration-200 starting:opacity-0",
                    for (label, cents) in lines {
                        div { key: "{label}", class: "flex justify-between gap-3",
                            dt { class: "text-muted-foreground", "{label}" }
                            dd { class: "tabular-nums", "{money_of(cents)}" }
                        }
                    }
                    div { class: "flex justify-between gap-3 font-medium",
                        dt { "Due today" }
                        dd { class: "tabular-nums", "{due}" }
                    }
                }
                div { class: "flex flex-col gap-1.5",
                    Button {
                        disabled: is_paying,
                        aria_busy: "{is_paying}",
                        onclick: move |_| billing.write().pay(),
                        "{pay_label}"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        disabled: is_paying,
                        onclick: move |_| billing.write().discard(),
                        "Keep my plan"
                    }
                }
            } else {
                p { class: "text-muted-foreground text-xs text-pretty", "Next payment on 1 January. Change the plan or the seats to see what is due today." }
            }
        }
    }
}

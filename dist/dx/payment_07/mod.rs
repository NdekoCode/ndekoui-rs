use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};
use ndekoui_dioxus::use_id;

use crate::components::payment_07::parts::confirm::Confirm;
use crate::components::payment_07::parts::money::money_of_cents;
use crate::components::payment_07::parts::panel::{Outcome, Panel, morph_state_of, use_work};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::label::Label;
use crate::components::morph_button::{MorphButton, MorphLabels};
use crate::components::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::status_orb::StatusOrbTone;

const REFUND_MS: u64 = 1300;

const SHIPPING_CENTS: i64 = 650;

#[derive(Debug, PartialEq)]
struct Item {
    name: &'static str,
    cents: i64,
    bought: i64,
}

static ITEMS: [Item; 3] = [
    Item {
        name: "Linen notebook",
        cents: 1_800,
        bought: 3,
    },
    Item {
        name: "Brass ruler",
        cents: 2_450,
        bought: 1,
    },
    Item {
        name: "Pencil set",
        cents: 990,
        bought: 2,
    },
];

const REASONS: [(&str, &str); 4] = [
    ("damaged", "Arrived damaged"),
    ("wrong", "Wrong item sent"),
    ("late", "Arrived too late"),
    ("changed", "Changed their mind"),
];

type Counts = [i64; 3];

fn refund_of(counts: Counts, has_shipping: bool) -> i64 {
    let items: i64 = ITEMS
        .iter()
        .zip(counts)
        .map(|(item, count)| item.cents * count)
        .sum();
    if has_shipping {
        return items + SHIPPING_CENTS;
    }
    items
}

fn paid() -> i64 {
    let everything = ITEMS.each_ref().map(|item| item.bought);
    refund_of(everything, true)
}

fn with_count(counts: Counts, index: usize, step: i64) -> Counts {
    let mut next = counts;
    let changed = next[index] + step;
    next[index] = changed.clamp(0, ITEMS[index].bought);
    next
}

fn reason_items() -> Vec<ItemLabel> {
    REASONS
        .iter()
        .map(|(value, label)| ItemLabel::new(*value, *label))
        .collect()
}

fn action_of(amount: i64, reason: Option<String>) -> String {
    if amount == 0 {
        return "Choose what to refund".to_string();
    }
    if reason.is_none() {
        return "Choose a reason".to_string();
    }
    format!("Refund {}", money_of_cents(amount))
}

fn confirm_words_of(amount: i64) -> String {
    let amount = money_of_cents(amount);
    format!("{amount} goes back to the card ending in 4242. A refund cannot be cancelled.")
}

fn unit_words_of(item: &Item) -> String {
    let price = money_of_cents(item.cents);
    format!("{} bought, {price} each", item.bought)
}

#[component]
fn ItemRow(item: &'static Item, count: i64, disabled: bool, on_step: EventHandler<i64>) -> Element {
    rsx! {
        li { class: "flex items-center gap-3",
            div { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium", "{item.name}" }
                span { class: "text-muted-foreground text-xs tabular-nums", {unit_words_of(item)} }
            }
            div { class: "flex items-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::IconSm,
                    class: "rounded-md",
                    aria_label: "One {item.name} less",
                    disabled: disabled || count == 0,
                    onclick: move |_| on_step.call(-1),
                    MinusIcon { class: "size-3.5" }
                }
                span { "aria-live": "polite", class: "w-4 text-center text-[13px] tabular-nums", "{count}" }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::IconSm,
                    class: "rounded-md",
                    aria_label: "One {item.name} more",
                    disabled: disabled || count == item.bought,
                    onclick: move |_| on_step.call(1),
                    PlusIcon { class: "size-3.5" }
                }
            }
        }
    }
}

#[component]
pub fn Payment07() -> Element {
    let mut counts = use_signal(|| [0_i64; 3]);
    let mut has_shipping = use_signal(|| false);
    let mut reason = use_signal(|| None::<String>);
    let mut is_asking = use_signal(|| false);
    let mut is_refunding = use_signal(|| false);
    let mut is_done = use_signal(|| false);
    let check_id = use_id();
    let amount = refund_of(counts(), has_shipping());
    let is_blocked = amount == 0 || reason().is_none();

    use_work(is_refunding, REFUND_MS, move || is_done.set(true));

    let restart = move |_| {
        counts.set([0; 3]);
        has_shipping.set(false);
        reason.set(None);
        is_done.set(false);
    };

    if is_done() {
        return rsx! {
            Panel { title: "Refund order 3318",
                Outcome {
                    tone: StatusOrbTone::Success,
                    title: "{money_of_cents(amount)} refunded",
                    text: "It reaches the customer in 3 to 5 days. They got a message about it.",
                    Button { variant: ButtonVariant::Outline, onclick: restart, "Refund something else" }
                }
            }
        };
    }

    rsx! {
        Panel { title: "Refund order 3318", hint: "{money_of_cents(paid())} paid by Mara Oduya",
            ul { class: "flex flex-col gap-3",
                for (index, item) in ITEMS.iter().enumerate() {
                    ItemRow {
                        key: "{item.name}",
                        item,
                        count: counts()[index],
                        disabled: is_refunding(),
                        on_step: move |step: i64| {
                            let next = with_count(counts(), index, step);
                            counts.set(next);
                        },
                    }
                }
            }
            div { class: "flex items-center gap-2.5",
                Checkbox {
                    id: "{check_id}",
                    checked: has_shipping(),
                    disabled: is_refunding(),
                    on_checked_change: move |next: bool| has_shipping.set(next),
                }
                Label { r#for: "{check_id}", class: "flex-1 font-normal", "Refund the shipping too" }
                span { class: "text-[13px] tabular-nums", {money_of_cents(SHIPPING_CENTS)} }
            }
            Select {
                items: reason_items(),
                value: reason(),
                disabled: is_refunding(),
                on_value_change: move |next: Option<String>| reason.set(next),
                SelectTrigger { aria_label: "Reason", class: "w-full",
                    SelectValue { placeholder: "Reason for the refund" }
                }
                SelectContent {
                    for (value, label) in REASONS {
                        SelectItem { key: "{value}", value, label, "{label}" }
                    }
                }
            }
            MorphButton {
                state: morph_state_of(is_refunding()),
                labels: MorphLabels::new(action_of(amount, reason()), "Refunding", "Refunded"),
                size: ButtonSize::Lg,
                class: "w-full",
                disabled: is_blocked,
                onclick: move |_| is_asking.set(true),
            }
            Confirm {
                is_open: is_asking(),
                title: "Send this refund?",
                text: confirm_words_of(amount),
                action: "Send the refund",
                on_close: move |_| is_asking.set(false),
                on_confirm: move |_| is_refunding.set(true),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BankIcon, CreditCardIcon, LoaderCircleIcon, Trash2Icon};
use ndekoui_dioxus::payment_card::CardType;
use ndekoui_dioxus::toast::ToastOptions;
use ndekoui_dioxus::{toast, use_id};

use crate::components::payment_03::parts::card::CardMark;
use crate::components::payment_03::parts::confirm::Confirm;
use crate::components::payment_03::parts::panel::{EmptyNote, Panel, use_work};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::radio_group::{RadioGroup, RadioGroupItem};

const REMOVE_MS: u64 = 700;

const EXPIRES_SOON: &str = "Expires next month";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Method {
    id: &'static str,
    name: &'static str,
    detail: &'static str,
    card: Option<CardType>,
    warning: Option<&'static str>,
}

const METHODS: [Method; 4] = [
    Method {
        id: "visa",
        name: "Visa ending in 4242",
        detail: "Expires 11 / 31",
        card: Some(CardType::Visa),
        warning: None,
    },
    Method {
        id: "mastercard",
        name: "Mastercard ending in 4444",
        detail: "Expires 01 / 27",
        card: Some(CardType::Mastercard),
        warning: Some(EXPIRES_SOON),
    },
    Method {
        id: "bank",
        name: "Alderbank account",
        detail: "Ends in 0871, takes 2 days",
        card: None,
        warning: None,
    },
    Method {
        id: "amex",
        name: "American Express ending in 0005",
        detail: "Expired 08 / 26",
        card: Some(CardType::AmericanExpress),
        warning: Some("Expired"),
    },
];

const EXPIRED: &str = "amex";

const ROW: &str = "bg-foreground/[0.03] has-data-checked:bg-foreground/[0.07] flex items-center gap-3 rounded-lg p-3 transition-colors duration-150";

fn kept_methods(removed: &[&'static str]) -> Vec<Method> {
    METHODS
        .into_iter()
        .filter(|method| !removed.contains(&method.id))
        .collect()
}

fn name_of(id: &str) -> &'static str {
    let method = METHODS.iter().find(|method| method.id == id);
    method.map_or("This method", |method| method.name)
}

fn next_default(kept: &[Method], current: &str) -> &'static str {
    let still_there = kept.iter().find(|method| method.id == current);
    if let Some(method) = still_there {
        return method.id;
    }
    let usable = kept.iter().find(|method| method.id != EXPIRED);
    usable.map_or("", |method| method.id)
}

fn remove_words_of(id: &str, is_default: bool) -> String {
    let name = name_of(id);
    if is_default {
        return format!("{name} pays your next bill. The next method in the list takes over.");
    }
    format!("{name} will no longer be offered at checkout.")
}

fn with(removed: &[&'static str], id: &'static str) -> Vec<&'static str> {
    let mut next = removed.to_vec();
    next.push(id);
    next
}

#[component]
fn MethodRow(
    method: Method,
    is_default: bool,
    is_removing: bool,
    disabled: bool,
    on_remove: EventHandler<&'static str>,
) -> Element {
    let item_id = use_id();
    let is_expired = method.id == EXPIRED;
    rsx! {
        li { class: ROW,
            RadioGroupItem { id: "{item_id}", value: method.id, disabled: is_expired }
            if let Some(card) = method.card {
                CardMark { card }
            } else {
                BankIcon { class: "text-muted-foreground size-4 w-6 shrink-0" }
            }
            label { r#for: "{item_id}", class: "flex min-w-0 flex-1 cursor-pointer flex-col",
                span { class: "text-[13px] font-medium", "{method.name}" }
                span { class: "text-muted-foreground truncate text-xs tabular-nums", "{method.detail}" }
            }
            if is_default {
                Badge { variant: BadgeVariant::Secondary, class: "max-sm:hidden", "Default" }
            }
            if let Some(warning) = method.warning {
                Badge { variant: BadgeVariant::Warning, class: "max-sm:hidden", "{warning}" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Remove {method.name}",
                class: "text-muted-foreground",
                disabled,
                onclick: move |_| on_remove.call(method.id),
                if is_removing {
                    LoaderCircleIcon { class: "size-3.5 animate-spin" }
                } else {
                    Trash2Icon { class: "size-3.5" }
                }
            }
        }
    }
}

#[component]
pub fn Payment03() -> Element {
    let mut removed = use_signal(Vec::<&'static str>::new);
    let mut picked = use_signal(|| "visa".to_string());
    let mut target = use_signal(|| "visa");
    let mut is_asking = use_signal(|| false);
    let mut is_removing = use_signal(|| false);
    let kept = kept_methods(&removed());
    let is_empty = kept.is_empty();
    let target_id = target();
    let is_target_default = target_id == picked();

    use_work(is_removing, REMOVE_MS, move || {
        let next = with(&removed(), target());
        let kept = kept_methods(&next);
        let default = next_default(&kept, &picked());
        picked.set(default.to_string());
        removed.set(next);
        toast::success("Payment method removed", ToastOptions::new());
    });

    rsx! {
        Panel {
            title: "Payment methods",
            hint: "The selected one pays your next bill.",
            class: "max-w-lg",
            if is_empty {
                EmptyNote {
                    icon: rsx! {
                        CreditCardIcon {}
                    },
                    title: "No payment method",
                    hint: "Add one so that your next bill can be paid.",
                    Button {
                        variant: ButtonVariant::Outline,
                        onclick: move |_| {
                            removed.set(Vec::new());
                            picked.set("visa".to_string());
                        },
                        "Restore the example"
                    }
                }
            } else {
                RadioGroup {
                    aria_label: "Default payment method",
                    class: "grid-cols-1",
                    value: picked(),
                    on_value_change: move |next: String| picked.set(next),
                    ul { class: "flex flex-col gap-1.5",
                        for method in kept {
                            MethodRow {
                                key: "{method.id}",
                                method,
                                is_default: method.id == picked(),
                                is_removing: is_removing() && method.id == target_id,
                                disabled: is_removing(),
                                on_remove: move |id: &'static str| {
                                    target.set(id);
                                    is_asking.set(true);
                                },
                            }
                        }
                    }
                }
            }
            Confirm {
                is_open: is_asking(),
                title: "Remove this method?",
                text: remove_words_of(target_id, is_target_default),
                action: "Remove",
                on_close: move |_| is_asking.set(false),
                on_confirm: move |_| is_removing.set(true),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

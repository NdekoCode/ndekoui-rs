use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CreditCardIcon, DownloadIcon, TriangleAlertIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Billing, Invoice, Standing, money_of};

fn badge_of(standing: Standing) -> (BadgeVariant, &'static str) {
    match standing {
        Standing::Paid => (BadgeVariant::Success, "Paid"),
        Standing::Failed => (BadgeVariant::Destructive, "Card refused"),
        Standing::Retrying => (BadgeVariant::Secondary, "Trying again"),
    }
}

#[component]
pub fn FailedNotice(invoice: Invoice, billing: Signal<Billing>) -> Element {
    let mut billing = billing;
    let is_retrying = invoice.standing == Standing::Retrying;
    rsx! {
        div { role: "status", class: "bg-destructive/10 flex flex-wrap items-center gap-3 rounded-xl px-4 py-3",
            TriangleAlertIcon { class: "text-destructive-ink size-4 shrink-0" }
            div { class: "min-w-48 flex-1",
                p { class: "text-[13px] font-medium", "The card refused {money_of(invoice.cents)}" }
                p { class: "text-muted-foreground text-xs", "Invoice {invoice.number}, {invoice.date}. Your work stays open until 5 January." }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                disabled: is_retrying,
                onclick: move |_| billing.write().retry(),
                CreditCardIcon {}
                if is_retrying {
                    "Trying again"
                } else {
                    "Try the card again"
                }
            }
        }
    }
}

#[component]
pub fn InvoiceRow(invoice: Invoice) -> Element {
    let (variant, label) = badge_of(invoice.standing);
    let number = invoice.number;
    rsx! {
        li { class: "flex items-center gap-3 py-2.5 transition-opacity duration-200 starting:opacity-0",
            div { class: "min-w-0 flex-1",
                p { class: "text-[13px] font-medium whitespace-nowrap", "{invoice.date}" }
                p { class: "text-muted-foreground text-xs tabular-nums", "{number}" }
            }
            Badge { variant, "{label}" }
            p { class: "w-16 text-right @lg:w-20 text-[13px] font-medium tabular-nums", "{money_of(invoice.cents)}" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Download invoice {number}",
                onclick: move |_| {
                    toast::message("The invoice would download here", ToastOptions::new().description(number.clone()));
                },
                DownloadIcon {}
            }
        }
    }
}

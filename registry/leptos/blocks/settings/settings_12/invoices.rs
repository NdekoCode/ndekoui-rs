use leptos::prelude::*;
use ndekoui_leptos::icons::{CreditCardIcon, DownloadIcon, TriangleAlertIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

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

fn retry_label_of(is_retrying: bool) -> &'static str {
    if is_retrying {
        return "Trying again";
    }
    "Try the card again"
}

#[component]
pub fn FailedNotice(invoice: Invoice, billing: RwSignal<Billing>) -> impl IntoView {
    let is_retrying = invoice.standing == Standing::Retrying;
    view! {
        <div
            role="status"
            class="bg-destructive/10 flex flex-wrap items-center gap-3 rounded-xl px-4 py-3"
        >
            <TriangleAlertIcon class="text-destructive-ink size-4 shrink-0" />
            <div class="min-w-48 flex-1">
                <p class="text-[13px] font-medium">
                    "The card refused " {money_of(invoice.cents)}
                </p>
                <p class="text-muted-foreground text-xs">
                    "Invoice " {invoice.number} ", " {invoice.date}
                    ". Your work stays open until 5 January."
                </p>
            </div>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                disabled=is_retrying
                on_click=move |_| billing.update(Billing::retry)
            >
                <CreditCardIcon />
                {retry_label_of(is_retrying)}
            </Button>
        </div>
    }
}

#[component]
pub fn InvoiceRow(invoice: Invoice) -> impl IntoView {
    let (variant, label) = badge_of(invoice.standing);
    let number = invoice.number;
    let shown_number = number.clone();
    let download_label = format!("Download invoice {number}");
    let download = move |_| {
        let options = ToastOptions::new().description(number.clone());
        toast::message("The invoice would download here", options);
    };
    view! {
        <li class="flex items-center gap-3 py-2.5 transition-opacity duration-200 starting:opacity-0">
            <div class="min-w-0 flex-1">
                <p class="text-[13px] font-medium whitespace-nowrap">{invoice.date}</p>
                <p class="text-muted-foreground text-xs tabular-nums">{shown_number}</p>
            </div>
            <Badge variant=variant>{label}</Badge>
            <p class="w-16 text-right @lg:w-20 text-[13px] font-medium tabular-nums">
                {money_of(invoice.cents)}
            </p>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=download_label
                on_click=download
            >
                <DownloadIcon />
            </Button>
        </li>
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{DownloadIcon, LockIcon};
use ndekoui_dioxus::toast;
use ndekoui_dioxus::toast::ToastOptions;

use crate::components::payment_06::parts::money::money_of_cents;
use crate::components::payment_06::parts::panel::{
    Callout, CalloutTone, DetailRow, Panel, morph_state_of, use_work,
};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::morph_button::{MorphButton, MorphLabels};
use crate::components::segments::{Segment, Segments};

const PAY_MS: u64 = 1400;

const TAX_PERCENT: i64 = 8;

struct Line {
    name: &'static str,
    detail: &'static str,
    cents: i64,
}

static LINES: [Line; 3] = [
    Line {
        name: "Brand workshop",
        detail: "2 days at $640",
        cents: 128_000,
    },
    Line {
        name: "Icon set",
        detail: "48 icons",
        cents: 72_000,
    },
    Line {
        name: "Print proofs",
        detail: "3 rounds",
        cents: 13_500,
    },
];

fn subtotal() -> i64 {
    LINES.iter().map(|line| line.cents).sum()
}

fn tax() -> i64 {
    let share = subtotal() * TAX_PERCENT;
    (share + 50) / 100
}

fn total() -> i64 {
    subtotal() + tax()
}

fn due_now(is_half: bool, paid: i64) -> i64 {
    let left = total() - paid;
    let pays_half = is_half && paid == 0;
    if pays_half {
        return (left + 1) / 2;
    }
    left
}

fn state_label_of(paid: i64) -> &'static str {
    if paid == 0 {
        return "Due in 5 days";
    }
    if paid < total() {
        return "Half paid";
    }
    "Paid"
}

fn state_variant_of(paid: i64) -> BadgeVariant {
    if paid == 0 {
        return BadgeVariant::Warning;
    }
    if paid < total() {
        return BadgeVariant::Info;
    }
    BadgeVariant::Success
}

fn choices() -> Vec<Segment> {
    vec![
        Segment::new("full", "Pay in full"),
        Segment::new("half", "Pay half now"),
    ]
}

#[component]
pub fn Payment06() -> Element {
    let mut choice = use_signal(|| "full".to_string());
    let mut paid = use_signal(|| 0_i64);
    let mut is_paying = use_signal(|| false);
    let is_settled = paid() >= total();
    let due = due_now(choice() == "half", paid());

    use_work(is_paying, PAY_MS, move || {
        let due = due_now(choice() == "half", paid());
        paid += due;
        toast::success("Payment received", ToastOptions::new());
    });

    rsx! {
        Panel {
            title: "Invoice 0147",
            hint: "From Studio Marram to Fieldnote",
            action: rsx! {
                Badge { variant: state_variant_of(paid()), {state_label_of(paid())} }
            },
            ul { class: "flex flex-col gap-3",
                for line in LINES.iter() {
                    li { key: "{line.name}", class: "flex items-baseline justify-between gap-4",
                        div { class: "flex min-w-0 flex-col",
                            span { class: "truncate text-[13px] font-medium", "{line.name}" }
                            span { class: "text-muted-foreground text-xs", "{line.detail}" }
                        }
                        span { class: "text-[13px] tabular-nums", {money_of_cents(line.cents)} }
                    }
                }
            }
            div { class: "bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3",
                DetailRow { label: "Subtotal", {money_of_cents(subtotal())} }
                DetailRow { label: "Tax, {TAX_PERCENT}%", {money_of_cents(tax())} }
                DetailRow { label: "Total",
                    span { class: "font-medium", {money_of_cents(total())} }
                }
                if paid() > 0 {
                    DetailRow { label: "Already paid", {money_of_cents(paid())} }
                }
            }
            if is_settled {
                Callout { tone: CalloutTone::Success, "This invoice is settled. Thank you for paying on time." }
                div { class: "flex gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        class: "flex-1",
                        onclick: move |_| {
                            toast::message("The receipt would download here", ToastOptions::new());
                        },
                        DownloadIcon {}
                        "Download the receipt"
                    }
                    Button { variant: ButtonVariant::Ghost, onclick: move |_| paid.set(0), "Start over" }
                }
            } else {
                if paid() == 0 {
                    Segments {
                        value: choice(),
                        segments: choices(),
                        label: "How much to pay now",
                        class: "w-full",
                        item_class: "flex-1",
                        on_value_change: move |next: String| {
                            if !is_paying() {
                                choice.set(next);
                            }
                        },
                    }
                }
                MorphButton {
                    state: morph_state_of(is_paying()),
                    labels: MorphLabels::new(format!("Pay {}", money_of_cents(due)), "Paying", "Paid"),
                    idle_icon: rsx! {
                        LockIcon {}
                    },
                    size: ButtonSize::Lg,
                    class: "w-full",
                    onclick: move |_| is_paying.set(true),
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, MinusIcon, PlusIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::mesh::mesh_of;
use crate::components::words::count_of;
use crate::components::payment_05::parts::money::money_of_cents;
use crate::components::payment_05::parts::panel::{
    Callout, CalloutTone, INSET, Outcome, SURFACE, morph_state_of, use_work,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::morph_button::{MorphButton, MorphLabels};
use crate::components::segments::{Segment, Segments};
use crate::components::status_orb::StatusOrbTone;

const PAY_MS: u64 = 1500;

const TICKET_CENTS: i64 = 4_800;

const MOST_SEATS: i64 = 6;

const FRAME: &str =
    "relative flex min-h-[34rem] w-full max-w-sm flex-col overflow-hidden rounded-2xl";

const ART: &str = "mesh-fill block h-40 w-full shrink-0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Ready,
    Refused,
    Paid,
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("card", "Card"),
        Segment::new("bank", "Bank"),
        Segment::new("credit", "Credit"),
    ]
}

fn method_name_of(method: &str) -> &'static str {
    match method {
        "bank" => "Alderbank, ends in 0871",
        "credit" => "Harbor credit, $20.00 left",
        _ => "Visa, ends in 4242",
    }
}

fn method_note_of(method: &str) -> &'static str {
    match method {
        "bank" => "Taken from your account in 2 days",
        "credit" => "Your credit does not cover this order",
        _ => "Taken right away",
    }
}

fn stage_after(method: &str) -> Stage {
    if method == "credit" {
        return Stage::Refused;
    }
    Stage::Paid
}

fn seats_words_of(seats: i64) -> String {
    let count = usize::try_from(seats).unwrap_or(1);
    count_of(count, "seat", None)
}

const TOUR: &str = "harbor kayak tour";

fn art_style() -> String {
    mesh_of(TOUR).css()
}

#[component]
pub fn Payment05() -> Element {
    let mut is_open = use_signal(|| false);
    let mut seats = use_signal(|| 2_i64);
    let mut method = use_signal(|| "card".to_string());
    let mut stage = use_signal(|| Stage::Ready);
    let mut is_paying = use_signal(|| false);
    let title_id = use_id();
    let total = money_of_cents(TICKET_CENTS * seats());
    let is_paid = stage() == Stage::Paid;

    use_work(is_paying, PAY_MS, move || stage.set(stage_after(&method())));

    let mut close = move || {
        is_open.set(false);
        is_paying.set(false);
        if stage() == Stage::Refused {
            stage.set(Stage::Ready);
        }
    };

    rsx! {
        div { class: cn(&[SURFACE, FRAME]),
            span { "aria-hidden": "true", "data-slot": "mesh-tile", "data-seed": TOUR, class: ART, style: art_style() }
            div { class: "flex flex-1 flex-col gap-4 p-5",
                div { class: "flex flex-col gap-1",
                    h3 { class: "text-base font-medium text-balance", "Kayak tour of the old harbor" }
                    p { class: "text-muted-foreground text-[13px] text-pretty",
                        "Saturday at 9:00, two hours on calm water with a guide."
                    }
                }
                div { class: "flex items-center justify-between gap-3",
                    span { class: "text-[13px]", "Seats" }
                    div { class: "flex items-center gap-2",
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::IconSm,
                            class: "rounded-md",
                            aria_label: "One seat less",
                            disabled: seats() <= 1 || is_paid,
                            onclick: move |_| seats -= 1,
                            MinusIcon { class: "size-3.5" }
                        }
                        span { "aria-live": "polite", class: "w-5 text-center text-[13px] tabular-nums", "{seats}" }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::IconSm,
                            class: "rounded-md",
                            aria_label: "One seat more",
                            disabled: seats() >= MOST_SEATS || is_paid,
                            onclick: move |_| seats += 1,
                            PlusIcon { class: "size-3.5" }
                        }
                    }
                }
                div { class: "mt-auto flex items-center justify-between gap-3",
                    span { class: "text-lg font-semibold tabular-nums", "{total}" }
                    if is_paid {
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Lg,
                            onclick: move |_| is_open.set(true),
                            CheckIcon {}
                            "See the receipt"
                        }
                    } else {
                        Button { size: ButtonSize::Lg, onclick: move |_| is_open.set(true), "Book now" }
                    }
                }
            }
            InlineSheet {
                side: InlineSheetSide::Bottom,
                is_open: is_open(),
                on_close: move |_| close(),
                labelled_by: title_id.clone(),
                close_label: "Close the payment",
                div { class: "flex flex-col gap-4 p-5",
                    h4 { id: "{title_id}", class: "text-sm font-medium", "Pay Harbor Tours" }
                    if is_paid {
                        Outcome {
                            tone: StatusOrbTone::Success,
                            title: "Your seats are booked",
                            text: "{seats_words_of(seats())}, {total}. The receipt is in your inbox.",
                            Button {
                                variant: ButtonVariant::Outline,
                                onclick: move |_| {
                                    close();
                                    stage.set(Stage::Ready);
                                },
                                "Book again"
                            }
                        }
                    } else {
                        Segments {
                            value: method(),
                            segments: segments(),
                            label: "Pay with",
                            class: "w-full",
                            item_class: "flex-1",
                            on_value_change: move |next: String| {
                                if is_paying() {
                                    return;
                                }
                                stage.set(Stage::Ready);
                                method.set(next);
                            },
                        }
                        div { class: "flex flex-col items-center gap-0.5 py-2",
                            span { class: "text-3xl font-semibold tabular-nums", "{total}" }
                            span { class: "text-muted-foreground text-xs", {seats_words_of(seats())} }
                        }
                        div { class: INSET,
                            p { class: "truncate text-[13px] font-medium", {method_name_of(&method())} }
                            p { class: "text-muted-foreground text-xs", {method_note_of(&method())} }
                        }
                        Fold { open: stage() == Stage::Refused,
                            div { role: "alert",
                                Callout { tone: CalloutTone::Danger,
                                    "The payment was refused and nothing was taken. Choose another way to pay."
                                }
                            }
                        }
                        MorphButton {
                            state: morph_state_of(is_paying()),
                            labels: MorphLabels::new(format!("Pay {total}"), "Paying", "Paid"),
                            size: ButtonSize::Lg,
                            class: "w-full",
                            onclick: move |_| {
                                stage.set(Stage::Ready);
                                is_paying.set(true);
                            },
                        }
                        p { class: "text-muted-foreground text-center text-xs text-pretty",
                            "Free to cancel until the day before."
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

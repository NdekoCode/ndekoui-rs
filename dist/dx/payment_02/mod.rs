use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::date::{CalendarDate, use_today};
use ndekoui_dioxus::icons::{CircleCheckIcon, CircleDashedIcon, CircleXIcon};
use ndekoui_dioxus::payment_card::{CardType, card_number_error, expiry_date_error};

use crate::components::payment_02::parts::card::{CardMark, card_of, expiry_after, number_after};
use crate::components::payment_02::parts::panel::Panel;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;

const BRANDS: [CardType; 3] = [
    CardType::Visa,
    CardType::Mastercard,
    CardType::AmericanExpress,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Check {
    Waiting,
    Passed,
    Failed,
}

#[derive(Clone, Debug, PartialEq)]
struct CheckLine {
    state: Check,
    text: String,
}

struct Example {
    label: &'static str,
    number: &'static str,
    expiry: &'static str,
}

const EXAMPLES: [Example; 3] = [
    Example {
        label: "Good card",
        number: "4242 4242 4242 4242",
        expiry: "11 / 31",
    },
    Example {
        label: "Typing mistake",
        number: "4242 4242 4242 4241",
        expiry: "11 / 31",
    },
    Example {
        label: "Expired card",
        number: "5555 5555 5555 4444",
        expiry: "03 / 21",
    },
];

fn is_accepted(card: Option<CardType>) -> bool {
    card.is_some_and(|card| BRANDS.contains(&card))
}

fn brand_line_of(number: &str) -> CheckLine {
    if number.is_empty() {
        return CheckLine {
            state: Check::Waiting,
            text: "Card brand".to_string(),
        };
    }
    let card = card_of(number);
    let Some(card) = card.filter(|card| is_accepted(Some(*card))) else {
        return CheckLine {
            state: Check::Failed,
            text: "This brand is not accepted here".to_string(),
        };
    };
    CheckLine {
        state: Check::Passed,
        text: format!("{} is accepted", card.display_name()),
    }
}

fn line_of(is_empty: bool, error: Option<&'static str>, idle: &str, good: &str) -> CheckLine {
    if is_empty {
        return CheckLine {
            state: Check::Waiting,
            text: idle.to_string(),
        };
    }
    if let Some(error) = error {
        return CheckLine {
            state: Check::Failed,
            text: error.to_string(),
        };
    }
    CheckLine {
        state: Check::Passed,
        text: good.to_string(),
    }
}

fn lines_of(number: &str, expiry: &str, today: Option<CalendarDate>) -> [CheckLine; 3] {
    let number_error = card_number_error(number);
    let expiry_error = today.and_then(|today| expiry_date_error(expiry, today));
    [
        brand_line_of(number),
        line_of(
            number.is_empty(),
            number_error,
            "Number without a typing mistake",
            "The number is complete",
        ),
        line_of(
            expiry.is_empty(),
            expiry_error,
            "Date in the future",
            "The card is still valid",
        ),
    ]
}

fn check_ink_of(state: Check) -> &'static str {
    match state {
        Check::Waiting => "text-muted-foreground",
        Check::Passed => "text-success-foreground",
        Check::Failed => "text-destructive-ink",
    }
}

fn brand_class_of(card: Option<CardType>, brand: CardType) -> &'static str {
    let is_other = card.is_some_and(|card| card != brand);
    if is_other {
        return "opacity-25 grayscale transition-opacity duration-200";
    }
    "transition-opacity duration-200"
}

const LINE: &str = "flex items-center gap-2 text-[13px] transition-colors duration-150 [&>svg]:size-4 [&>svg]:shrink-0";

fn check_icon(state: Check) -> Element {
    match state {
        Check::Waiting => rsx! {
            CircleDashedIcon {}
        },
        Check::Passed => rsx! {
            CircleCheckIcon {}
        },
        Check::Failed => rsx! {
            CircleXIcon {}
        },
    }
}

#[component]
pub fn Payment02() -> Element {
    let mut number = use_signal(String::new);
    let mut expiry = use_signal(String::new);
    let today = use_today();
    let card = card_of(&number());
    let lines = lines_of(&number(), &expiry(), today());

    rsx! {
        Panel {
            title: "Card check",
            hint: "Each rule is checked while you type.",
            action: rsx! {
                div { class: "flex gap-1.5",
                    for brand in BRANDS {
                        CardMark { key: "{brand.display_name()}", card: brand, class: brand_class_of(card, brand) }
                    }
                }
            },
            div { class: "grid grid-cols-[1fr_6rem] gap-3 sm:grid-cols-[1fr_7rem]",
                Field { class: "gap-1.5",
                    FieldLabel { "Card number" }
                    Input {
                        inputmode: "numeric",
                        autocomplete: "off",
                        placeholder: "1234 1234 1234 1234",
                        class: "tabular-nums",
                        value: number(),
                        on_value_change: move |typed: String| number.set(number_after(&typed)),
                    }
                }
                Field { class: "gap-1.5",
                    FieldLabel { "Expiry" }
                    Input {
                        inputmode: "numeric",
                        autocomplete: "off",
                        placeholder: "MM / YY",
                        class: "tabular-nums",
                        value: expiry(),
                        on_value_change: move |typed: String| {
                            let next = expiry_after(&typed, &expiry());
                            expiry.set(next);
                        },
                    }
                }
            }
            ul { "aria-live": "polite", class: "bg-foreground/[0.03] flex flex-col gap-2.5 rounded-lg p-3",
                for (index, line) in lines.into_iter().enumerate() {
                    li { key: "{index}", class: cn(&[LINE, check_ink_of(line.state)]),
                        {check_icon(line.state)}
                        "{line.text}"
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-1.5",
                span { class: "text-muted-foreground me-1 text-xs", "Try" }
                for example in EXAMPLES {
                    Button {
                        key: "{example.label}",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        class: "rounded-md",
                        onclick: move |_| {
                            number.set(example.number.to_string());
                            expiry.set(example.expiry.to_string());
                        },
                        "{example.label}"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

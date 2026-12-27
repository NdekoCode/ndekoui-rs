use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::date::{CalendarDate, use_today};
use ndekoui_dioxus::payment_card::{card_number_error, expiry_date_error, without_whitespace};

use crate::components::payment_01::parts::card::{
    CardGlyph, CardMark, EXAMPLE_CARD, card_of, code_after, code_error_of, expiry_after,
    number_after,
};
use crate::components::payment_01::parts::panel::{Outcome, Panel, morph_state_of, use_work};
use crate::components::auth_card::ErrorPresence;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::morph_button::{MorphButton, MorphLabels};
use crate::components::status_orb::StatusOrbTone;

const SAVE_MS: u64 = 1200;

const FACE: &str = "bg-primary text-primary-foreground absolute inset-0 flex flex-col rounded-xl p-5 backface-hidden inset-ring inset-ring-white/10";

const CARD: &str = "relative aspect-[1.586] w-full transition-[rotate] duration-500 ease-(--ease-out-strong) transform-3d motion-reduce:duration-0";

#[derive(Clone, Debug, PartialEq)]
struct Errors {
    number: Option<String>,
    name: Option<String>,
    expiry: Option<String>,
    code: Option<String>,
}

impl Errors {
    fn is_clear(&self) -> bool {
        let is_card_clear = self.number.is_none() && self.name.is_none();
        let is_rest_clear = self.expiry.is_none() && self.code.is_none();
        is_card_clear && is_rest_clear
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Draft {
    number: String,
    name: String,
    expiry: String,
    code: String,
}

fn errors_of(draft: &Draft, today: Option<CalendarDate>) -> Errors {
    let is_nameless = draft.name.trim().is_empty();
    let expiry_error = today.and_then(|today| expiry_date_error(&draft.expiry, today));
    Errors {
        number: card_number_error(&draft.number).map(str::to_string),
        name: is_nameless.then(|| "Enter the name on the card".to_string()),
        expiry: expiry_error.map(str::to_string),
        code: code_error_of(&draft.code, &draft.number),
    }
}

fn shown_error(error: Option<String>, has_tried: bool) -> Option<String> {
    error.filter(|_| has_tried)
}

fn padded_number_of(number: &str) -> String {
    let mut shown: Vec<char> = "•••• •••• •••• ••••".chars().collect();
    for (index, character) in number.chars().enumerate() {
        if index < shown.len() {
            shown[index] = character;
            continue;
        }
        shown.push(character);
    }
    shown.into_iter().collect()
}

fn text_or(value: &str, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return fallback.to_string();
    }
    trimmed.to_string()
}

fn turn_of(is_turned: bool) -> &'static str {
    if is_turned {
        return "rotate-y-180";
    }
    "rotate-y-0"
}

fn ending_of(number: &str) -> String {
    let digits = without_whitespace(number);
    let skipped = digits.chars().count().saturating_sub(4);
    digits.chars().skip(skipped).collect()
}

#[component]
fn CardPreview(draft: Draft, is_turned: bool) -> Element {
    let number = padded_number_of(&draft.number);
    let name = text_or(&draft.name, "Name on card");
    let expiry = text_or(&draft.expiry, "MM / YY");
    let code = text_or(&draft.code, "•••");
    rsx! {
        div { "aria-hidden": "true", class: "mx-auto w-full max-w-80 perspective-distant",
            div { class: cn(&[CARD, turn_of(is_turned)]),
                div { class: FACE,
                    div { class: "flex items-start justify-between",
                        span { class: "h-7 w-9 rounded-md bg-white/25 inset-ring inset-ring-white/20" }
                        if let Some(card) = card_of(&draft.number) {
                            CardMark { card, class: "h-6 w-9" }
                        }
                    }
                    p { class: "mt-auto font-mono text-base whitespace-nowrap tabular-nums sm:text-lg", "{number}" }
                    div { class: "mt-3 flex items-end justify-between gap-4 text-xs",
                        span { class: "min-w-0 truncate", "{name}" }
                        span { class: "shrink-0 tabular-nums", "{expiry}" }
                    }
                }
                div { class: cn(&[FACE, "rotate-y-180 px-0"]),
                    span { class: "h-9 w-full bg-black/40" }
                    div { class: "mt-4 flex items-center justify-end gap-3 px-5 text-xs",
                        span { class: "opacity-80", "Security code" }
                        span { class: "rounded-md bg-white px-2.5 py-1 font-mono text-black tabular-nums", "{code}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Payment01() -> Element {
    let mut draft = use_signal(Draft::default);
    let mut is_turned = use_signal(|| false);
    let mut has_tried = use_signal(|| false);
    let mut is_saving = use_signal(|| false);
    let mut is_saved = use_signal(|| false);
    let today = use_today();
    let current = draft();
    let errors = errors_of(&current, today());
    let number_error = shown_error(errors.number, has_tried());
    let name_error = shown_error(errors.name, has_tried());
    let expiry_error = shown_error(errors.expiry, has_tried());
    let code_error = shown_error(errors.code, has_tried());
    let card = card_of(&current.number);

    use_work(is_saving, SAVE_MS, move || is_saved.set(true));

    let submit = move |event: FormEvent| {
        event.prevent_default();
        has_tried.set(true);
        let errors = errors_of(&draft(), today());
        if errors.is_clear() {
            is_saving.set(true);
        }
    };
    let restart = move |_| {
        draft.set(Draft::default());
        has_tried.set(false);
        is_saved.set(false);
    };

    if is_saved() {
        return rsx! {
            Panel { title: "Add a card",
                Outcome {
                    tone: StatusOrbTone::Success,
                    title: "Card added",
                    text: "The card ending in {ending_of(&current.number)} is ready to use.",
                    Button { variant: ButtonVariant::Outline, onclick: restart, "Add another card" }
                }
            }
        };
    }

    rsx! {
        Panel { title: "Add a card", hint: "Try {EXAMPLE_CARD}, any future date and any code.",
            CardPreview { draft: current.clone(), is_turned: is_turned() }
            form { class: "flex flex-col gap-3.5", novalidate: true, onsubmit: submit,
                Field { invalid: number_error.is_some(), class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Card number" }
                    div { class: "relative",
                        Input {
                            inputmode: "numeric",
                            autocomplete: "cc-number",
                            placeholder: "1234 1234 1234 1234",
                            class: "pe-10 tabular-nums",
                            value: current.number.clone(),
                            on_value_change: move |typed: String| {
                                let number = number_after(&typed);
                                draft.write().number = number;
                            },
                        }
                        span { class: "pointer-events-none absolute inset-y-0 end-3 flex items-center",
                            CardGlyph { card }
                        }
                    }
                    ErrorPresence { error: number_error }
                }
                Field { invalid: name_error.is_some(), class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Name on card" }
                    Input {
                        autocomplete: "cc-name",
                        placeholder: "Ines Varga",
                        value: current.name.clone(),
                        on_value_change: move |typed: String| draft.write().name = typed,
                    }
                    ErrorPresence { error: name_error }
                }
                div { class: "grid grid-cols-2 items-start gap-3",
                    Field { invalid: expiry_error.is_some(), class: "gap-0",
                        FieldLabel { class: "mb-1.5", "Expiry date" }
                        Input {
                            inputmode: "numeric",
                            autocomplete: "cc-exp",
                            placeholder: "MM / YY",
                            class: "tabular-nums",
                            value: current.expiry.clone(),
                            on_value_change: move |typed: String| {
                                let expiry = expiry_after(&typed, &draft().expiry);
                                draft.write().expiry = expiry;
                            },
                        }
                        ErrorPresence { error: expiry_error }
                    }
                    Field { invalid: code_error.is_some(), class: "gap-0",
                        FieldLabel { class: "mb-1.5", "Security code" }
                        Input {
                            inputmode: "numeric",
                            autocomplete: "cc-csc",
                            placeholder: "123",
                            class: "tabular-nums",
                            value: current.code.clone(),
                            onfocus: move |_| is_turned.set(true),
                            onblur: move |_| is_turned.set(false),
                            on_value_change: move |typed: String| {
                                let code = code_after(&typed, &draft().number);
                                draft.write().code = code;
                            },
                        }
                        ErrorPresence { error: code_error }
                    }
                }
                MorphButton {
                    r#type: "submit",
                    state: morph_state_of(is_saving()),
                    labels: MorphLabels::new("Add card", "Checking the card", "Card added"),
                    size: ButtonSize::Lg,
                    class: "w-full",
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

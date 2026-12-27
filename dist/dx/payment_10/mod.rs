use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::payment_10::parts::confirm::Confirm;
use crate::components::payment_10::parts::money::{cents_of, money_of, money_text_of, number_from};
use crate::components::payment_10::parts::panel::{Panel, morph_state_of, use_work};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::copy_button::CopyButton;
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::morph_button::{MorphButton, MorphLabels};
use crate::components::qr_code::QrCode;
use crate::components::switch::Switch;

const CREATE_MS: u64 = 800;

const LONGEST_NOTE: usize = 48;

fn slug_of(note: &str) -> String {
    let mut slug = String::new();
    for character in note.trim().to_lowercase().chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
            continue;
        }
        let needs_dash = !slug.is_empty() && !slug.ends_with('-');
        if needs_dash {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_string()
}

fn link_of(note: &str, amount: &str, is_reusable: bool) -> String {
    let slug = slug_of(note);
    let cents = cents_of(number_from(amount));
    let kind = kind_of(is_reusable);
    format!("https://pay.marram.example/{kind}/{slug}-{cents}")
}

fn kind_of(is_reusable: bool) -> &'static str {
    if is_reusable {
        return "open";
    }
    "once"
}

fn uses_words_of(is_reusable: bool) -> &'static str {
    if is_reusable {
        return "Anyone with the link can pay, as often as they like.";
    }
    "Closes by itself after the first payment."
}

fn problem_of(note: &str, amount: &str) -> Option<&'static str> {
    if slug_of(note).is_empty() {
        return Some("Say what the payment is for");
    }
    let has_amount = number_from(amount) >= 1.0;
    (!has_amount).then_some("Ask for at least $1.00")
}

fn qr_label_of(note: &str) -> String {
    format!("QR code of the payment link for {}", note.trim())
}

#[component]
pub fn Payment10() -> Element {
    let mut note = use_signal(|| "Portrait session".to_string());
    let mut amount = use_signal(|| "120".to_string());
    let mut is_reusable = use_signal(|| false);
    let mut is_creating = use_signal(|| false);
    let mut link = use_signal(|| None::<String>);
    let mut is_asking = use_signal(|| false);
    let switch_id = use_id();
    let problem = problem_of(&note(), &amount());
    let idle_label = problem.unwrap_or("Create the link");
    let price = money_of(number_from(&amount()));

    use_work(is_creating, CREATE_MS, move || {
        let next = link_of(&note(), &amount(), is_reusable());
        link.set(Some(next));
    });

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if problem.is_none() {
            is_creating.set(true);
        }
    };

    rsx! {
        Panel { title: "Payment link", hint: "Send it in a message or show the code at the counter.", class: "max-w-sm",
            if let Some(link) = link() {
                div { class: "flex flex-col items-center gap-3 transition-opacity duration-200 starting:opacity-0",
                    QrCode { value: link.clone(), label: qr_label_of(&note()), class: "size-44" }
                    div { class: "flex flex-col items-center gap-0.5 text-center",
                        span { class: "text-2xl font-semibold tabular-nums", "{price}" }
                        span { class: "text-muted-foreground text-[13px] text-pretty", "{note}" }
                    }
                }
                div { class: "bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1.5 ps-3 pe-1.5",
                    span { class: "min-w-0 flex-1 truncate font-mono text-xs", "{link}" }
                    CopyButton { text: link.clone(), label: "Copy the payment link" }
                }
                p { class: "text-muted-foreground text-xs", {uses_words_of(is_reusable())} }
                Button {
                    variant: ButtonVariant::Outline,
                    class: "w-full",
                    onclick: move |_| is_asking.set(true),
                    "Close this link"
                }
            } else {
                form { class: "flex flex-col gap-4", onsubmit: submit,
                    Field { class: "gap-1.5",
                        FieldLabel { "What is it for" }
                        Input {
                            maxlength: "{LONGEST_NOTE}",
                            autocomplete: "off",
                            value: note(),
                            on_value_change: move |next: String| note.set(next),
                        }
                    }
                    Field { class: "gap-1.5",
                        FieldLabel { "Amount in dollars" }
                        Input {
                            inputmode: "decimal",
                            autocomplete: "off",
                            placeholder: "0.00",
                            class: "tabular-nums",
                            value: amount(),
                            on_value_change: move |typed: String| amount.set(money_text_of(&typed)),
                        }
                    }
                    div { class: "flex items-center justify-between gap-3",
                        div { class: "flex min-w-0 flex-col gap-1",
                            Label { r#for: "{switch_id}", "Can be paid many times" }
                            span { class: "text-muted-foreground text-xs text-pretty", {uses_words_of(is_reusable())} }
                        }
                        Switch {
                            id: "{switch_id}",
                            checked: is_reusable(),
                            on_checked_change: move |next: bool| is_reusable.set(next),
                        }
                    }
                    MorphButton {
                        r#type: "submit",
                        state: morph_state_of(is_creating()),
                        labels: MorphLabels::new(idle_label, "Creating the link", "Created"),
                        size: ButtonSize::Lg,
                        class: "w-full",
                        disabled: problem.is_some(),
                    }
                }
            }
            Confirm {
                is_open: is_asking(),
                title: "Close this link?",
                text: "People who open it will see that it is closed. You cannot open the same link again.",
                action: "Close the link",
                on_close: move |_| is_asking.set(false),
                on_confirm: move |_| link.set(None),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

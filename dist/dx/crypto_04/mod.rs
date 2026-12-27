use dioxus::prelude::*;
use ndekoui_dioxus::icons::HistoryIcon;

use crate::components::crypto_04::parts::contacts::{
    AddressReport, Contact, LOOKALIKE_ADDRESS, address_report_of, contacts,
};
use crate::components::crypto_04::parts::panel::{
    Callout, CalloutTone, DetailRow, Illustrative, LINK_ROW, Outcome, Panel, morph_state_of,
    use_work,
};
use crate::components::crypto_04::parts::wallet::{
    Network, Token, network_of, token_amount_of, token_of, usd_of, value_of,
};
use crate::components::address_text::short_address_of;
use crate::components::amount_input::{AmountInput, number_of};
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::morph_button::{MorphButton, MorphLabels};
use crate::components::status_orb::StatusOrbTone;

const SEND_MS: u64 = 1500;

const FEE_USD: f64 = 1.24;

const PICKS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    To,
    Amount,
    Review,
    Sent,
}

fn step_words_of(step: Step) -> &'static str {
    match step {
        Step::To => "Step 1 of 3, who receives it",
        Step::Amount => "Step 2 of 3, how much",
        Step::Review => "Step 3 of 3, last check",
        Step::Sent => "On its way",
    }
}

fn token() -> &'static Token {
    token_of("TRN")
}

fn network() -> &'static Network {
    network_of("tarnway")
}

fn picks() -> Vec<Contact> {
    let mut picks = contacts();
    picks.truncate(PICKS);
    picks
}

fn report_tone_of(report: &AddressReport) -> CalloutTone {
    match report {
        AddressReport::Known(_) => CalloutTone::Success,
        AddressReport::Lookalike(_) => CalloutTone::Danger,
        AddressReport::New => CalloutTone::Warning,
        AddressReport::Empty | AddressReport::Invalid(_) => CalloutTone::Info,
    }
}

fn report_words_of(report: &AddressReport) -> String {
    match report {
        AddressReport::Empty => "Paste an address or pick one below.".to_string(),
        AddressReport::Invalid(problem) => format!("{problem}."),
        AddressReport::Lookalike(name) => format!(
            "This looks like {name}, but the middle is different. Someone may have planted it in your history."
        ),
        AddressReport::Known(name) => format!("This is {name}, from your address book."),
        AddressReport::New => {
            "You have never sent to this address. Compare it with the source once more.".to_string()
        }
    }
}

fn receiver_of(report: &AddressReport) -> String {
    match report {
        AddressReport::Known(name) => name.clone(),
        _ => "New address".to_string(),
    }
}

fn amount_problem_of(amount: &str) -> Option<&'static str> {
    let count = number_of(amount);
    if count <= 0.0 {
        return None;
    }
    if count > token().balance {
        return Some("Not enough TRN");
    }
    let cost = count * token().price + FEE_USD;
    let is_too_much = cost > value_of(token());
    is_too_much.then_some("Keep a little TRN aside for the network fee")
}

fn can_review(amount: &str) -> bool {
    let has_amount = number_of(amount) > 0.0;
    let has_problem = amount_problem_of(amount).is_some();
    has_amount && !has_problem
}

fn most_to_send() -> f64 {
    let fee = FEE_USD / token().price;
    token().balance - fee
}

fn sent_words_of(amount: &str, receiver: &str) -> String {
    let sent = token_amount_of(number_of(amount), "TRN");
    format!("{sent} to {receiver}. It is final in about 2 minutes.")
}

#[component]
fn PickRow(
    #[props(into)] name: String,
    #[props(into)] address: String,
    icon: Element,
    on_pick: EventHandler<String>,
) -> Element {
    let short = short_address_of(&address);
    rsx! {
        button {
            r#type: "button",
            class: LINK_ROW,
            onclick: move |_| on_pick.call(address.clone()),
            {icon}
            span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{name}" }
            span { class: "text-muted-foreground font-mono text-xs", "{short}" }
        }
    }
}

#[component]
pub fn Crypto04() -> Element {
    let mut step = use_signal(|| Step::To);
    let mut address = use_signal(String::new);
    let mut amount = use_signal(String::new);
    let mut is_sending = use_signal(|| false);
    let report = address_report_of(&address(), network());
    let can_continue = report.can_continue();
    let receiver = receiver_of(&report);
    let problem = amount_problem_of(&amount());
    let problem_words = problem.unwrap_or("Goes out on Tarnway");
    let sent = token_amount_of(number_of(&amount()), "TRN");
    let worth = usd_of(number_of(&amount()) * token().price);

    use_work(is_sending, SEND_MS, move || step.set(Step::Sent));

    let restart = move |_| {
        address.set(String::new());
        amount.set(String::new());
        step.set(Step::To);
    };

    rsx! {
        Panel { title: "Send TRN", hint: step_words_of(step()),
            match step() {
                Step::To => rsx! {
                    form {
                        class: "flex flex-col gap-4",
                        onsubmit: move |event: FormEvent| {
                            event.prevent_default();
                            if can_continue {
                                step.set(Step::Amount);
                            }
                        },
                        Field { class: "gap-1.5",
                            FieldLabel { "To" }
                            Input {
                                placeholder: "trn1…",
                                autocomplete: "off",
                                "spellcheck": "false",
                                class: "font-mono",
                                value: address(),
                                on_value_change: move |next: String| address.set(next),
                            }
                        }
                        div { "aria-live": "polite",
                            Callout { tone: report_tone_of(&report), {report_words_of(&report)} }
                        }
                        div { class: "-mx-2.5 flex flex-col gap-0.5",
                            for contact in picks() {
                                PickRow {
                                    key: "{contact.address}",
                                    name: contact.name.clone(),
                                    address: contact.address.clone(),
                                    icon: rsx! {
                                        Avatar { seed: contact.name.clone(), class: "size-6" }
                                    },
                                    on_pick: move |picked: String| address.set(picked),
                                }
                            }
                            PickRow {
                                name: "Last received dust",
                                address: LOOKALIKE_ADDRESS,
                                icon: rsx! {
                                    HistoryIcon { class: "text-muted-foreground mx-1 size-4 shrink-0" }
                                },
                                on_pick: move |picked: String| address.set(picked),
                            }
                        }
                        Button {
                            r#type: "submit",
                            size: ButtonSize::Lg,
                            class: "w-full",
                            disabled: !can_continue,
                            "Choose the amount"
                        }
                    }
                },
                Step::Amount => rsx! {
                    AmountInput {
                        class: "py-4",
                        label: "Amount to send",
                        value: amount(),
                        on_value_change: move |next: String| amount.set(next),
                        symbol: "TRN",
                        price: token().price,
                        balance: most_to_send(),
                        invalid: problem.is_some(),
                    }
                    p { "aria-live": "polite", class: "text-muted-foreground text-center text-xs", "{problem_words}" }
                    div { class: "flex gap-2",
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Lg,
                            onclick: move |_| step.set(Step::To),
                            "Back"
                        }
                        Button {
                            size: ButtonSize::Lg,
                            class: "flex-1",
                            disabled: !can_review(&amount()),
                            onclick: move |_| step.set(Step::Review),
                            "Review"
                        }
                    }
                    Illustrative {}
                },
                Step::Review => rsx! {
                    div { class: "flex flex-col gap-2.5",
                        DetailRow { label: "Amount", "{sent}" }
                        DetailRow { label: "Worth", "{worth}" }
                        DetailRow { label: "To", "{receiver}" }
                        DetailRow { label: "Network fee", {usd_of(FEE_USD)} }
                    }
                    p { class: "bg-foreground/[0.03] rounded-lg p-3 font-mono text-[13px] break-all", "{address}" }
                    Callout { tone: CalloutTone::Warning,
                        "Nobody can bring this back once it is sent. Read the address in full first."
                    }
                    div { class: "flex gap-2",
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Lg,
                            disabled: is_sending(),
                            onclick: move |_| step.set(Step::Amount),
                            "Back"
                        }
                        MorphButton {
                            state: morph_state_of(is_sending()),
                            labels: MorphLabels::new(format!("Send {sent}"), "Sending", "Sent"),
                            size: ButtonSize::Lg,
                            class: "flex-1",
                            onclick: move |_| is_sending.set(true),
                        }
                    }
                },
                Step::Sent => rsx! {
                    Outcome {
                        tone: StatusOrbTone::Success,
                        title: "Transfer sent",
                        text: sent_words_of(&amount(), &receiver),
                        Button { variant: ButtonVariant::Outline, onclick: restart, "Send another transfer" }
                    }
                },
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

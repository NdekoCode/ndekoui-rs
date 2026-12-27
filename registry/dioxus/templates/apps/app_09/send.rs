use dioxus::prelude::*;
use ndekoui_dioxus::icons::CircleCheckIcon;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::choice_menu::ChoiceMenu;
use super::data::{NETWORK_NAME, PEOPLE, TOKENS};
use super::format::{money_of, short_address_of};
use super::model::{Page, SPEEDS, SendStep, Wallet};
use super::parts::{DetailRow, PageCard, token_choices};

pub fn speed_segments() -> Vec<Segment> {
    let speeds = SPEEDS.into_iter();
    let segments = speeds.map(|speed| Segment::new(speed.id(), speed.label()));
    segments.collect()
}

#[component]
fn SendForm(wallet: Signal<Wallet>) -> Element {
    let mut wallet = wallet;
    let address = wallet.read().address.clone();
    let address_error = wallet.read().address_error.clone();
    let amount = wallet.read().amount.clone();
    let amount_error = wallet.read().amount_error.clone();
    let token = wallet.read().token;
    let holding = wallet.read().holding_label(token);
    let worth = wallet.read().amount_worth();
    let speed = wallet.read().speed;
    let submit = move |event: FormEvent| {
        event.prevent_default();
        wallet.write().review();
    };
    rsx! {
        form { novalidate: true, onsubmit: submit, class: "flex flex-col gap-5",
            Field { invalid: address_error.is_some(), class: "gap-0",
                FieldLabel { class: "mb-1.5", "To" }
                Input {
                    value: address,
                    placeholder: "vy1",
                    autocomplete: "off",
                    "spellcheck": "false",
                    on_value_change: move |text: String| wallet.write().change_address(text),
                }
                ErrorPresence { error: address_error }
            }
            div { role: "group", "aria-label": "People you know", class: "-mt-2 flex flex-wrap gap-1.5",
                for person in PEOPLE.iter() {
                    Button {
                        key: "{person.address}",
                        r#type: "button",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| wallet.write().change_address(person.address.to_string()),
                        Avatar { seed: person.name, class: "size-4" }
                        "{person.name}"
                    }
                }
            }
            Field { invalid: amount_error.is_some(), class: "gap-0",
                FieldLabel { class: "mb-1.5", "Amount" }
                div { class: "flex gap-2",
                    Input {
                        value: amount,
                        placeholder: "0",
                        inputmode: "decimal",
                        autocomplete: "off",
                        class: "tabular-nums",
                        on_value_change: move |text: String| wallet.write().change_amount(text),
                    }
                    ChoiceMenu {
                        label: "Token",
                        value: TOKENS[token].symbol,
                        choices: token_choices(),
                        on_change: move |symbol: String| wallet.write().pick_token(&symbol),
                        class: "w-28 shrink-0",
                    }
                }
                ErrorPresence { error: amount_error }
                div { class: "text-muted-foreground mt-1.5 flex items-center justify-between gap-2 text-xs tabular-nums",
                    span { "{worth}" }
                    button {
                        r#type: "button",
                        onclick: move |_| wallet.write().use_all(),
                        class: "hover:text-foreground focus-visible:ring-ring/25 cursor-pointer rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]",
                        "Use all, {holding}"
                    }
                }
            }
            div { class: "flex flex-col gap-1.5",
                Segments {
                    label: "Speed",
                    value: speed.id(),
                    segments: speed_segments(),
                    on_value_change: move |id: String| wallet.write().change_speed(&id),
                    class: "w-full",
                    item_class: "flex-1",
                }
                p { class: "text-muted-foreground text-xs tabular-nums",
                    "Fee "
                    {money_of(speed.fee())}
                    ", arrives in {speed.wait()}"
                }
            }
            Button { r#type: "submit", class: "w-full", "Continue" }
        }
    }
}

#[component]
fn SendReview(wallet: Signal<Wallet>) -> Element {
    let mut wallet = wallet;
    let token = &TOKENS[wallet.read().token];
    let amount = wallet.read().amount.trim().to_string();
    let worth = wallet.read().amount_worth();
    let recipient = wallet.read().recipient();
    let address = short_address_of(wallet.read().address.trim());
    let speed = wallet.read().speed;
    rsx! {
        div { class: "flex flex-col gap-5",
            p { class: "text-center",
                span { class: "block text-2xl font-semibold tabular-nums", "{amount} {token.symbol}" }
                span { class: "text-muted-foreground text-[13px] tabular-nums", "{worth}" }
            }
            dl { class: "bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3",
                DetailRow { label: "To", value: recipient }
                DetailRow { label: "Address", value: address }
                DetailRow { label: "Network", value: NETWORK_NAME.to_string() }
                DetailRow { label: "Fee", value: money_of(speed.fee()) }
                DetailRow { label: "Arrives in", value: speed.wait().to_string() }
            }
            p { class: "text-muted-foreground text-xs text-pretty",
                "A transfer cannot be undone. Check the last characters of the address."
            }
            div { class: "grid grid-cols-2 gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| wallet.write().back_to_form(),
                    "Back"
                }
                Button { onclick: move |_| wallet.write().send(), "Send now" }
            }
        }
    }
}

#[component]
fn SendDone(wallet: Signal<Wallet>) -> Element {
    let mut wallet = wallet;
    let recipient = wallet.read().recipient();
    let wait = wallet.read().speed.wait();
    rsx! {
        div { class: "flex flex-col items-center gap-4 py-4 text-center",
            CircleCheckIcon { class: "text-success-foreground size-10" }
            div { class: "flex flex-col gap-1",
                p { class: "text-sm font-medium", "On its way to {recipient}" }
                p { class: "text-muted-foreground text-[13px]", "The network confirms it in {wait}." }
            }
            div { class: "grid w-full grid-cols-2 gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| wallet.write().start_sending(),
                    "Send again"
                }
                Button { onclick: move |_| wallet.write().go_to(Page::Activity), "See activity" }
            }
        }
    }
}

#[component]
pub fn SendPage(wallet: Signal<Wallet>) -> Element {
    let step = wallet.read().send_step;
    rsx! {
        PageCard { title: "Send", line: "To anyone with an address on the Veyra network.",
            match step {
                SendStep::Form => rsx! {
                    SendForm { wallet }
                },
                SendStep::Review => rsx! {
                    SendReview { wallet }
                },
                SendStep::Sent => rsx! {
                    SendDone { wallet }
                },
            }
        }
    }
}

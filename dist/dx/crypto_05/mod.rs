use dioxus::prelude::*;

use crate::components::crypto_05::parts::panel::{Callout, CalloutTone, Panel};
use crate::components::crypto_05::parts::token_field::amount_text_of;
use crate::components::crypto_05::parts::wallet::{NETWORKS, TOKENS, WALLET_ADDRESS, network_of};
use crate::components::address_text::AddressText;
use crate::components::amount_input::number_of;
use crate::components::chat_motion::Swap;
use crate::components::field::{Field, FieldDescription, FieldLabel};
use crate::components::input::Input;
use crate::components::qr_code::QrCode;
use crate::components::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::token_mark::{TokenMark, TokenMarkSize};

fn address_of(id: &str) -> &'static str {
    match id {
        "veldra" => "vld1tb999c39wfgrmevf8dq472sgrw8mursftfmemt",
        "quorin" => "qrn1ft6bumncaqaxztkdqwhjjsxqcxrzf7ukqkn447",
        "lumeth" => "lmh1qq3mpvpd2rm7p2aj0vf6d7bkvb06u3yd6yyu4d",
        _ => WALLET_ADDRESS,
    }
}

fn symbols_on(id: &str) -> String {
    let symbols: Vec<&str> = TOKENS
        .iter()
        .filter(|token| token.network == id)
        .map(|token| token.symbol)
        .collect();
    symbols.join(" and ")
}

fn request_of(id: &str, amount: &str) -> String {
    let network = network_of(id);
    let address = address_of(id);
    let count = number_of(amount);
    if count <= 0.0 {
        return format!("{}:{address}", network.id);
    }
    format!("{}:{address}?amount={amount}", network.id)
}

fn qr_label_of(id: &str) -> String {
    let network = network_of(id);
    format!("QR code of your {} address", network.name)
}

fn warning_of(id: &str) -> String {
    let network = network_of(id);
    let symbols = symbols_on(id);
    format!(
        "Send only {symbols} on {} to this address. Tokens sent from another network are lost.",
        network.name
    )
}

fn native_hint_of(id: &str) -> String {
    let network = network_of(id);
    format!(
        "Optional, in {}. The code fills it in for the sender.",
        network.native
    )
}

#[component]
pub fn Crypto05() -> Element {
    let mut picked = use_signal(|| "tarnway".to_string());
    let mut amount = use_signal(String::new);
    let id = picked();
    let request = request_of(&id, &amount());

    rsx! {
        Panel {
            title: "Receive",
            hint: "Pick the network the sender will use.",
            class: "max-w-sm",
            RadioGroup {
                aria_label: "Network",
                class: "grid grid-cols-2 gap-2",
                value: id.clone(),
                on_value_change: move |next: String| picked.set(next),
                for network in NETWORKS.iter() {
                    label {
                        key: "{network.id}",
                        class: "bg-foreground/[0.03] has-data-checked:bg-foreground/[0.07] flex cursor-pointer items-center gap-2 rounded-lg p-2 text-[13px] transition-colors duration-150",
                        TokenMark { seed: network.id, size: TokenMarkSize::Sm }
                        span { class: "min-w-0 flex-1 truncate", "{network.name}" }
                        RadioGroupItem { value: network.id }
                    }
                }
            }
            div { class: "flex flex-col items-center gap-3 py-2",
                Swap { swap_key: id.clone(),
                    QrCode { value: request, label: qr_label_of(&id), class: "size-44" }
                }
                AddressText { value: address_of(&id) }
            }
            Field { class: "gap-1.5",
                FieldLabel { "Amount to request" }
                Input {
                    inputmode: "decimal",
                    placeholder: "0",
                    class: "tabular-nums",
                    value: amount(),
                    on_value_change: move |typed: String| amount.set(amount_text_of(&typed)),
                }
                FieldDescription { class: "text-xs", {native_hint_of(&id)} }
            }
            Callout { tone: CalloutTone::Warning, {warning_of(&id)} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

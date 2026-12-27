use dioxus::prelude::*;

use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::qr_code::QrCode;

use super::choice_menu::ChoiceMenu;
use super::data::TOKENS;
use super::model::Wallet;
use super::parts::{PageCard, token_choices};

#[component]
pub fn ReceivePage(wallet: Signal<Wallet>) -> Element {
    let mut wallet = wallet;
    let token = &TOKENS[wallet.read().receive_token];
    rsx! {
        PageCard { title: "Receive", line: "Share this address with the person who pays you.",
            div { class: "flex flex-col items-center gap-4",
                ChoiceMenu {
                    label: "Token to receive",
                    value: token.symbol,
                    choices: token_choices(),
                    on_change: move |symbol: String| wallet.write().pick_receive(&symbol),
                    class: "w-32",
                }
                QrCode { value: token.address, label: "Code of the {token.symbol} address", class: "size-44" }
                p { class: "text-muted-foreground max-w-64 text-center text-xs text-pretty",
                    "Scan it with a wallet, or copy the address below."
                }
            }
            div { class: "bg-foreground/[0.03] flex items-center gap-2 rounded-lg py-2 ps-3 pe-2",
                p { class: "min-w-0 flex-1 font-mono text-xs break-all", "{token.address}" }
                CopyButton { text: token.address, label: "Copy the address" }
            }
            p { class: "text-muted-foreground text-xs text-pretty",
                "Only send {token.symbol} on the Veyra network here."
            }
        }
    }
}

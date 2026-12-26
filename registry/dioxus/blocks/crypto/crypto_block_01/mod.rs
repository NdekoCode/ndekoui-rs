pub mod activity;
pub mod balance;
pub mod chart;
pub mod data;
pub mod lists;
pub mod panel;
pub mod wallet;

use dioxus::prelude::*;

use self::balance::Balance;
use self::lists::{RecentActivity, TokenList};
use self::wallet::{WALLET_ADDRESS, WALLET_NAME, network_of};
use crate::components::ui::address_text::AddressText;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::qr_code::QrCode;
use crate::components::ui::token_mark::TokenMark;

const PAGE: &str = "bg-background text-foreground min-h-dvh w-full";

const CONTENT: &str = "mx-auto flex w-full max-w-5xl flex-col gap-4 px-4 py-6 md:px-6 md:py-10";

#[component]
pub fn CryptoBlock01() -> Element {
    let is_hidden = use_signal(|| false);
    let mut is_receiving = use_signal(|| false);
    let network = network_of("tarnway");
    rsx! {
        div { class: PAGE,
            main { class: CONTENT,
                header { class: "flex flex-wrap items-center justify-between gap-3",
                    div { class: "flex min-w-0 items-center gap-3",
                        TokenMark { seed: WALLET_NAME, badge: network.id }
                        div { class: "flex min-w-0 flex-col",
                            h1 { class: "truncate text-sm font-medium", "{WALLET_NAME}" }
                            AddressText { value: WALLET_ADDRESS, class: "text-muted-foreground -ms-1" }
                        }
                    }
                    Badge { variant: BadgeVariant::Success, "Connected to {network.name}" }
                }
                Balance { is_hidden, on_receive: move |_| is_receiving.set(true) }
                div { class: "grid items-start gap-4 lg:grid-cols-[3fr_2fr]",
                    TokenList { is_hidden: is_hidden() }
                    RecentActivity { is_hidden: is_hidden() }
                }
            }
            Dialog { open: is_receiving(), on_open_change: move |next: bool| is_receiving.set(next),
                DialogContent { class: "max-w-xs",
                    DialogHeader {
                        DialogTitle { "Receive on {network.name}" }
                        DialogDescription { "Send only TRN and OXD to this address. Tokens from another network are lost." }
                    }
                    div { class: "flex flex-col items-center gap-3",
                        QrCode {
                            value: "tarnway:{WALLET_ADDRESS}",
                            label: "QR code of your Tarnway address",
                            class: "size-44",
                        }
                        AddressText { value: WALLET_ADDRESS }
                    }
                }
            }
        }
    }
}

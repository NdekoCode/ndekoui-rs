use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronRightIcon, UnlinkIcon, WalletIcon};

use crate::components::crypto_01::parts::panel::{Callout, CalloutTone, LINK_ROW, use_work};
use crate::components::crypto_01::parts::wallet::WALLET_ADDRESS;
use crate::components::address_text::{AddressText, short_address_of};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::live_region::LiveRegion;
use crate::components::token_mark::{TokenMark, TokenMarkSize};

const CONNECT_MS: u64 = 1300;

const TILE: &str = "keycap-3d flex size-9 shrink-0 items-center justify-center rounded-lg";

#[derive(Debug, PartialEq)]
struct Wallet {
    id: &'static str,
    name: &'static str,
    hint: &'static str,
    is_locked: bool,
}

static WALLETS: [Wallet; 4] = [
    Wallet {
        id: "alder",
        name: "Alder",
        hint: "Found in this browser",
        is_locked: false,
    },
    Wallet {
        id: "pocketfern",
        name: "Pocketfern",
        hint: "Opens on your phone",
        is_locked: false,
    },
    Wallet {
        id: "stonekey",
        name: "Stonekey",
        hint: "Hardware key, plug it in first",
        is_locked: true,
    },
    Wallet {
        id: "harbor-vault",
        name: "Harbor vault",
        hint: "Shared wallet for a team",
        is_locked: false,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Choosing,
    Asking(&'static Wallet),
    Refused(&'static Wallet),
    Connected(&'static Wallet),
}

fn stage_after(wallet: &'static Wallet, attempts: u32) -> Stage {
    let is_refused = wallet.is_locked && attempts < 2;
    if is_refused {
        return Stage::Refused(wallet);
    }
    Stage::Connected(wallet)
}

fn title_of(stage: Stage) -> String {
    match stage {
        Stage::Choosing => "Connect a wallet".to_string(),
        Stage::Asking(wallet) => format!("Waiting for {}", wallet.name),
        Stage::Refused(wallet) => format!("{} did not answer", wallet.name),
        Stage::Connected(wallet) => format!("{} is connected", wallet.name),
    }
}

fn text_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Choosing => {
            "The app sees your address and balances. It cannot move anything without your approval."
        }
        Stage::Asking(_) => "Approve the request in your wallet. This window follows on its own.",
        Stage::Refused(_) => "The device is locked. Unlock it, keep it plugged in, then ask again.",
        Stage::Connected(_) => "Each payment or signature will still ask for your approval.",
    }
}

fn wallet_of(stage: Stage) -> Option<&'static Wallet> {
    match stage {
        Stage::Choosing => None,
        Stage::Asking(wallet) | Stage::Refused(wallet) | Stage::Connected(wallet) => Some(wallet),
    }
}

fn trigger_class() -> String {
    button_variants(ButtonVariant::Outline, ButtonSize::Lg)
}

#[component]
fn WalletRow(wallet: &'static Wallet, on_pick: EventHandler<&'static Wallet>) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: LINK_ROW,
            onclick: move |_| on_pick.call(wallet),
            span { class: TILE,
                TokenMark { seed: wallet.id, size: TokenMarkSize::Sm }
            }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium", "{wallet.name}" }
                span { class: "text-muted-foreground truncate text-xs", "{wallet.hint}" }
            }
            ChevronRightIcon { class: "text-muted-foreground size-4 shrink-0" }
        }
    }
}

#[component]
pub fn Crypto01() -> Element {
    let mut is_open = use_signal(|| false);
    let mut stage = use_signal(|| Stage::Choosing);
    let mut attempts = use_signal(|| 0_u32);
    let mut is_asking = use_signal(|| false);
    let current = stage();
    let title = title_of(current);
    let is_connected = matches!(current, Stage::Connected(_));

    use_work(is_asking, CONNECT_MS, move || {
        let Some(wallet) = wallet_of(stage()) else {
            return;
        };
        stage.set(stage_after(wallet, attempts()));
    });

    let mut ask = move |wallet: &'static Wallet| {
        attempts += 1;
        stage.set(Stage::Asking(wallet));
        is_asking.set(true);
    };
    let mut start_over = move || {
        is_asking.set(false);
        attempts.set(0);
        stage.set(Stage::Choosing);
    };
    let change_open = move |next: bool| {
        is_open.set(next);
        let is_done = matches!(stage(), Stage::Connected(_));
        let should_reset = !next && !is_done;
        if should_reset {
            start_over();
        }
    };

    rsx! {
        Dialog { open: is_open(), on_open_change: change_open,
            DialogTrigger { class: trigger_class(),
                if is_connected {
                    span { "aria-hidden": "true", class: "bg-success size-2 rounded-full" }
                    span { class: "font-mono", {short_address_of(WALLET_ADDRESS)} }
                } else {
                    WalletIcon {}
                    "Connect wallet"
                }
            }
            DialogContent { class: "max-w-sm",
                DialogHeader {
                    DialogTitle { "{title}" }
                    DialogDescription { {text_of(current)} }
                }
                match current {
                    Stage::Choosing => rsx! {
                        div { class: "-mx-2.5 flex flex-col gap-0.5",
                            for wallet in WALLETS.iter() {
                                WalletRow { key: "{wallet.id}", wallet, on_pick: ask }
                            }
                        }
                    },
                    Stage::Asking(wallet) => rsx! {
                        div { class: "flex flex-col items-center gap-4 py-3",
                            div { class: "relative flex items-center justify-center",
                                TokenMark { seed: wallet.id, size: TokenMarkSize::Lg }
                                span { class: "border-foreground/10 border-t-primary absolute -inset-2 animate-spin rounded-full border-2" }
                            }
                            Button {
                                variant: ButtonVariant::Ghost,
                                onclick: move |_| start_over(),
                                "Cancel the request"
                            }
                        }
                    },
                    Stage::Refused(wallet) => rsx! {
                        Callout { tone: CalloutTone::Danger, "No connection was made and nothing was shared." }
                        DialogFooter {
                            Button { variant: ButtonVariant::Outline, onclick: move |_| start_over(),
                                "Choose another wallet"
                            }
                            Button { onclick: move |_| ask(wallet), "Ask again" }
                        }
                    },
                    Stage::Connected(wallet) => rsx! {
                        div { class: "bg-foreground/[0.03] flex items-center gap-3 rounded-lg p-3",
                            TokenMark { seed: wallet.id }
                            div { class: "flex min-w-0 flex-1 flex-col",
                                span { class: "text-[13px] font-medium", "Main account" }
                                AddressText { value: WALLET_ADDRESS, class: "-ms-1" }
                            }
                        }
                        DialogFooter {
                            Button { variant: ButtonVariant::Outline, onclick: move |_| start_over(),
                                UnlinkIcon {}
                                "Disconnect"
                            }
                            Button { onclick: move |_| is_open.set(false), "Go to the app" }
                        }
                    },
                }
                LiveRegion { message: title.clone() }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

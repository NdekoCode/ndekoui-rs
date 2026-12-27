use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronRightIcon, SignatureIcon};

use crate::components::auth_kit_23::parts::done_step::DoneStep;
use crate::components::auth_kit_23::parts::step_action::StepAction;
use crate::components::auth_kit_23::parts::timing::use_after;
use crate::components::recipes::FOCUS_RING;
use crate::components::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::button::{Button, ButtonSize};
use crate::components::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::qr_code::QrCode;
use crate::components::status_orb::{StatusOrb, StatusOrbTone};

const SIGN_MS: u64 = 1500;

const ADDRESS: &str = "7Fq2wL9xKd3TzVb8";

const SHORT_ADDRESS: &str = "7Fq2...zVb8";

const WALLET_ROW: &str = "hover:bg-foreground/5 flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-start transition-colors duration-150";

const MESSAGE: &str = "bg-foreground/[0.03] rounded-lg p-4 font-mono text-xs leading-5 break-words whitespace-pre-line";

struct Wallet {
    name: &'static str,
    detail: &'static str,
    is_on_phone: bool,
}

const WALLETS: [Wallet; 3] = [
    Wallet {
        name: "Marrowgate",
        detail: "Found in this browser",
        is_on_phone: false,
    },
    Wallet {
        name: "Kestrel Vault",
        detail: "On your phone",
        is_on_phone: true,
    },
    Wallet {
        name: "Palisade Key",
        detail: "On a hardware key",
        is_on_phone: false,
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Wallets,
    Connect(usize),
    Sign(usize),
    Refused(usize),
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Wallets => "wallets",
        Step::Connect(_) => "connect",
        Step::Sign(_) => "sign",
        Step::Refused(_) => "refused",
        Step::Done => "done",
    }
}

fn first_step_of(index: usize) -> Step {
    if WALLETS[index].is_on_phone {
        return Step::Connect(index);
    }
    Step::Sign(index)
}

fn pairing_link_of(index: usize) -> String {
    let name = WALLETS[index].name;
    let slug = name.to_lowercase().replace(' ', "-");
    format!("wallet:{slug}?app=halden.example&session=4d1e9a70c25b")
}

fn message_text() -> String {
    format!(
        "halden.example asks you to sign in\n\nAccount {ADDRESS}\nRequest 4d1e-9a70\n\nThis moves no money and costs nothing."
    )
}

#[component]
fn WalletRow(index: usize, on_pick: EventHandler<usize>) -> Element {
    let wallet = &WALLETS[index];
    rsx! {
        li {
            button {
                r#type: "button",
                class: cn(&[WALLET_ROW, FOCUS_RING]),
                onclick: move |_| on_pick.call(index),
                MeshTile { seed: wallet.name }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px] font-medium", "{wallet.name}" }
                    span { class: "text-muted-foreground text-xs", "{wallet.detail}" }
                }
                ChevronRightIcon { class: "text-muted-foreground size-4 shrink-0" }
            }
        }
    }
}

#[component]
pub fn AuthKit23() -> Element {
    let mut step = use_signal(|| Step::Wallets);
    let mut is_signing = use_signal(|| false);
    let finish = move || {
        is_signing.set(false);
        step.set(Step::Done);
    };
    use_after(move || *is_signing.read(), SIGN_MS, finish);

    let pick = move |index: usize| step.set(first_step_of(index));
    let open_wallets = move |_: ()| step.set(Step::Wallets);
    let sign = move |event: FormEvent| {
        event.prevent_default();
        is_signing.set(true);
    };

    let current = step();
    let shown_step = match current {
        Step::Wallets => rsx! {
            AuthHead {
                title: "Sign in with a wallet",
                "Your wallet proves who you are. Halden never sees its keys."
            }
            ul { class: "-mx-3 flex flex-col gap-0.5",
                for index in 0..WALLETS.len() {
                    WalletRow { key: "{index}", index, on_pick: pick }
                }
            }
            p { class: "text-muted-foreground text-center text-xs", "The wallets in this preview are made up." }
        },
        Step::Connect(index) => rsx! {
            AuthHead {
                title: "Scan with {WALLETS[index].name}",
                "Open the wallet on your phone and point its camera here."
            }
            QrCode {
                value: pairing_link_of(index),
                label: "QR code that connects {WALLETS[index].name} to Halden",
                class: "hairline-ring ring-border size-52 self-center",
            }
            div { class: "flex flex-col gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Lg,
                    class: "w-full",
                    onclick: move |_| step.set(Step::Sign(index)),
                    "Continue as if scanned"
                }
                StepAction { is_quiet: true, on_action: open_wallets, "Choose another wallet" }
            }
        },
        Step::Sign(index) => rsx! {
            AuthHead {
                mark: rsx! {
                    MeshTile { seed: WALLETS[index].name, size: MeshTileSize::Lg }
                },
                title: "Sign the message",
                "Connected as "
                span { class: "text-foreground font-mono", "{SHORT_ADDRESS}" }
            }
            div { class: "flex flex-col gap-2",
                h3 { class: "text-muted-foreground flex items-center gap-1.5 text-xs font-medium",
                    SignatureIcon { class: "size-3.5" }
                    "What your wallet will show"
                }
                p { class: MESSAGE, "{message_text()}" }
            }
            form { onsubmit: sign, class: "flex flex-col gap-2",
                SubmitButton {
                    label: "Sign and continue",
                    working_label: "Waiting for {WALLETS[index].name}",
                    is_working: is_signing(),
                }
                StepAction {
                    is_quiet: true,
                    disabled: is_signing(),
                    on_action: move |_| step.set(Step::Refused(index)),
                    "Refuse"
                }
            }
        },
        Step::Refused(index) => rsx! {
            div { role: "status",
                AuthHead {
                    mark: rsx! {
                        StatusOrb { tone: StatusOrbTone::Error }
                    },
                    title: "The message was not signed",
                    "Without a signature we cannot tell that the wallet is yours."
                }
            }
            div { class: "flex flex-col gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Lg,
                    class: "w-full",
                    onclick: move |_| step.set(Step::Sign(index)),
                    "Read the message again"
                }
                StepAction { is_quiet: true, on_action: open_wallets, "Choose another wallet" }
            }
        },
        Step::Done => rsx! {
            DoneStep {
                title: "Wallet confirmed",
                action: "Disconnect",
                on_action: open_wallets,
                "Signed in as "
                span { class: "text-foreground font-mono", "{SHORT_ADDRESS}" }
            }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(current), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

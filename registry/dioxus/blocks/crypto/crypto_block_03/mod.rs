pub mod data;
pub mod panel;
pub mod wallet;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{ArrowLeftIcon, ArrowUpRightIcon};
use ndekoui_dioxus::toast::ToastOptions;
use ndekoui_dioxus::{cn, toast};

use self::data::{
    AMOUNT, FACTS, FEE_LIMIT, FEE_USED, NEEDED, RAW, RECEIVER, RECEIVER_NAME,
    STARTING_CONFIRMATIONS, TRANSACTION_ID, fee_share, progress_of, state_label_of,
    state_variant_of, state_words_of,
};
use self::panel::{DetailRow, Illustrative, SURFACE};
use self::wallet::{WALLET_ADDRESS, WALLET_NAME, amount_of, token_amount_of, token_of, usd_of};
use crate::components::ui::address_text::AddressText;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::progress::Progress;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const TICK_MS: u64 = 1200;

const PAGE: &str = "bg-background text-foreground min-h-dvh w-full";

const CONTENT: &str = "mx-auto flex w-full max-w-3xl flex-col gap-4 px-4 py-6 md:px-6 md:py-10";

const CARD: &str = "flex flex-col gap-4 p-5";

const PARTY: &str = "bg-foreground/[0.03] flex min-w-0 items-center gap-3 rounded-lg p-3";

fn say(text: &'static str) {
    toast::message(text, ToastOptions::new());
}

#[component]
fn Party(
    #[props(into)] label: String,
    #[props(into)] name: String,
    #[props(into)] address: String,
    mark: Element,
) -> Element {
    rsx! {
        div { class: PARTY,
            {mark}
            div { class: "flex min-w-0 flex-col",
                span { class: "text-muted-foreground text-xs", "{label}" }
                span { class: "truncate text-[13px] font-medium", "{name}" }
                AddressText { value: address, class: "text-muted-foreground -ms-1" }
            }
        }
    }
}

#[component]
pub fn CryptoBlock03() -> Element {
    let mut confirmations = use_signal(|| STARTING_CONFIRMATIONS);
    let token = token_of("TRN");
    let count = confirmations();
    let words = state_words_of(count);

    use_cleanup_effect(move || {
        let count = confirmations();
        if count >= NEEDED {
            return;
        }
        let timer = start_timeout(move || confirmations.set(count + 1), TICK_MS);
        on_cleanup(move || timer.clear());
    });

    rsx! {
        div { class: PAGE,
            main { class: CONTENT,
                div {
                    Button {
                        variant: ButtonVariant::Ghost,
                        class: "text-muted-foreground -ms-3",
                        onclick: move |_| say("The activity page would open here"),
                        ArrowLeftIcon {}
                        "Activity"
                    }
                }
                section { aria_label: "Summary", class: cn(&[SURFACE, CARD]),
                    div { class: "flex items-start justify-between gap-3",
                        div { class: "flex min-w-0 items-center gap-3",
                            TokenMark { seed: token.symbol, badge: token.network, size: TokenMarkSize::Lg }
                            div { class: "flex min-w-0 flex-col",
                                h1 { class: "text-xl font-semibold tabular-nums", "Sent {amount_of(AMOUNT)} TRN" }
                                p { class: "text-muted-foreground text-[13px] tabular-nums",
                                    "{usd_of(AMOUNT * token.price)}, today at 14:02"
                                }
                            }
                        }
                        Badge { variant: state_variant_of(count), class: "shrink-0", {state_label_of(count)} }
                    }
                    Progress { value: progress_of(count), aria_label: "Confirmations" }
                    div { class: "flex items-baseline justify-between gap-3 text-xs",
                        p { "aria-live": "polite", class: "text-muted-foreground", "{words}" }
                        span { class: "shrink-0 tabular-nums", "{count} of {NEEDED}" }
                    }
                }
                section { aria_label: "Sender and receiver", class: cn(&[SURFACE, CARD]),
                    div { class: "grid gap-2 sm:grid-cols-2",
                        Party {
                            label: "From",
                            name: WALLET_NAME,
                            address: WALLET_ADDRESS,
                            mark: rsx! {
                                TokenMark { seed: WALLET_NAME }
                            },
                        }
                        Party {
                            label: "To",
                            name: RECEIVER_NAME,
                            address: RECEIVER,
                            mark: rsx! {
                                Avatar { seed: RECEIVER_NAME }
                            },
                        }
                    }
                }
                div { class: "grid items-start gap-4 sm:grid-cols-2",
                    section { aria_label: "Details", class: cn(&[SURFACE, CARD]),
                        h2 { class: "text-sm font-medium", "Details" }
                        div { class: "flex flex-col gap-2.5",
                            DetailRow { label: "Transaction",
                                AddressText { value: TRANSACTION_ID, copy_label: "Copy the transaction id" }
                            }
                            for fact in FACTS.iter() {
                                DetailRow { key: "{fact.label}", label: fact.label, "{fact.value}" }
                            }
                        }
                    }
                    section { aria_label: "Fee", class: cn(&[SURFACE, CARD]),
                        h2 { class: "text-sm font-medium", "Fee" }
                        div { class: "flex flex-col gap-2.5",
                            DetailRow { label: "Paid", {token_amount_of(FEE_USED, "TRN")} }
                            DetailRow { label: "Limit you set", {token_amount_of(FEE_LIMIT, "TRN")} }
                            DetailRow { label: "Worth", {usd_of(FEE_USED * token.price)} }
                        }
                        Progress { value: fee_share(), aria_label: "Share of the fee limit used" }
                        p { class: "text-muted-foreground text-xs text-pretty",
                            "The part of the limit that was not used stayed in your wallet."
                        }
                    }
                }
                section { aria_label: "Raw data", class: cn(&[SURFACE, CARD]),
                    div { class: "flex items-center justify-between gap-3",
                        h2 { class: "text-sm font-medium", "Raw data" }
                        CopyButton { text: RAW, label: "Copy the raw data" }
                    }
                    pre { class: "bg-foreground/[0.04] overflow-x-auto rounded-lg p-3 font-mono text-xs", "{RAW}" }
                }
                div { class: "flex flex-wrap items-center justify-between gap-3",
                    Illustrative { text: "Illustrative transaction and prices" }
                    div { class: "flex gap-2",
                        Button {
                            variant: ButtonVariant::Ghost,
                            disabled: count < NEEDED,
                            onclick: move |_| confirmations.set(STARTING_CONFIRMATIONS),
                            "Replay"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            onclick: move |_| say("The send screen would open with the same receiver"),
                            ArrowUpRightIcon {}
                            "Send again"
                        }
                    }
                }
            }
        }
    }
}

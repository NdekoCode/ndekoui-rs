use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ChevronDownIcon, LoaderCircleIcon};

use crate::components::crypto_10::parts::panel::{picked_row_of, use_work};
use crate::components::crypto_10::parts::wallet::{NETWORKS, Network, minutes_of, network_of, usd_of};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::chat_motion::Fold;
use crate::components::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::token_mark::{TokenMark, TokenMarkSize};

const SWITCH_MS: u64 = 800;

const UNREACHABLE: &str = "quorin";

fn speed_words_of(network: &Network) -> String {
    let fee = usd_of(network.fee_usd);
    let wait = minutes_of(network.minutes);
    format!("{wait}, fee near {fee}")
}

fn error_words_of(id: &str) -> String {
    let network = network_of(id);
    format!(
        "{} does not answer. You are still on the previous network.",
        network.name
    )
}

fn can_reach(id: &str, attempts: u32) -> bool {
    id != UNREACHABLE || attempts > 1
}

#[component]
fn NetworkRow(
    network: &'static Network,
    is_current: bool,
    is_joining: bool,
    on_pick: EventHandler<&'static str>,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            "aria-pressed": "{is_current}",
            class: picked_row_of(is_current),
            onclick: move |_| on_pick.call(network.id),
            TokenMark { seed: network.id }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium", "{network.name}" }
                span { class: "text-muted-foreground truncate text-xs", {speed_words_of(network)} }
            }
            if is_joining {
                LoaderCircleIcon { class: "text-muted-foreground size-4 animate-spin" }
            } else if is_current {
                CheckIcon { class: "text-primary-ink size-4" }
            }
        }
    }
}

#[component]
pub fn Crypto10() -> Element {
    let mut is_open = use_signal(|| false);
    let mut current = use_signal(|| "tarnway");
    let mut wanted = use_signal(|| "tarnway");
    let mut attempts = use_signal(|| 0_u32);
    let mut is_joining = use_signal(|| false);
    let mut has_failed = use_signal(|| false);
    let network = network_of(current());

    use_work(is_joining, SWITCH_MS, move || {
        if !can_reach(wanted(), attempts()) {
            has_failed.set(true);
            return;
        }
        attempts.set(0);
        current.set(wanted());
        is_open.set(false);
    });

    let mut join = move |id: &'static str| {
        let is_new = id != wanted();
        if is_new {
            attempts.set(0);
        }
        attempts += 1;
        wanted.set(id);
        has_failed.set(false);
        is_joining.set(true);
    };

    rsx! {
        Popover {
            open: is_open(),
            on_open_change: move |(next, _): (bool, OpenChangeReason)| is_open.set(next),
            PopoverTrigger {
                class: button_variants(ButtonVariant::Outline, ButtonSize::Lg),
                aria_label: "Network: {network.name}",
                TokenMark { seed: network.id, size: TokenMarkSize::Sm }
                span { class: "max-w-40 truncate", "{network.name}" }
                ChevronDownIcon { class: "text-muted-foreground size-4" }
            }
            PopoverContent { align: Align::Start, class: "w-72 max-w-[calc(100vw-2rem)] p-1.5",
                div { class: "flex flex-col gap-0.5",
                    for network in NETWORKS.iter() {
                        NetworkRow {
                            key: "{network.id}",
                            network,
                            is_current: network.id == current(),
                            is_joining: is_joining() && network.id == wanted(),
                            on_pick: move |id: &'static str| join(id),
                        }
                    }
                }
                Fold { open: has_failed(),
                    div { role: "alert", class: "bg-destructive/10 text-destructive-ink mt-1.5 flex flex-col items-start gap-2 rounded-lg p-3 text-xs",
                        p { {error_words_of(wanted())} }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            class: "rounded-md",
                            onclick: move |_| join(wanted()),
                            "Try again"
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

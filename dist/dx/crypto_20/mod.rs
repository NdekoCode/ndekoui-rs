use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronRightIcon, ShieldAlertIcon, ShieldBanIcon};
use ndekoui_dioxus::use_id;

use crate::components::crypto_20::parts::panel::{DetailRow, Outcome, Panel, orb_tone_of};
use crate::components::crypto_20::parts::wallet::{token_of, usd_of, value_of};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::checkbox::Checkbox;
use crate::components::label::Label;

const SITE: &str = "claim.pinecone-market.example";

const RAW: &str =
    "approve(spender: trn17be1…q940c9, amount: unlimited)\nvalid until: never\nnetwork: tarnway";

struct Finding {
    title: &'static str,
    text: &'static str,
}

const FINDINGS: [Finding; 3] = [
    Finding {
        title: "It can take all your TRN",
        text: "The request has no limit and no end date.",
    },
    Finding {
        title: "The site is 2 days old",
        text: "It copies the name of an app you already use.",
    },
    Finding {
        title: "The receiver is unknown",
        text: "None of your past transactions went there.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Open,
    Rejected,
    Signed,
}

fn choice_title_of(choice: Choice) -> &'static str {
    match choice {
        Choice::Signed => "The request is signed",
        _ => "The request is rejected",
    }
}

fn choice_words_of(choice: Choice) -> &'static str {
    match choice {
        Choice::Signed => {
            "This app can now move your TRN. Revoke the permission as soon as you can."
        }
        _ => "Nothing was signed. The site is blocked on this device.",
    }
}

#[component]
pub fn Crypto20() -> Element {
    let mut choice = use_signal(|| Choice::Open);
    let mut accepts = use_signal(|| false);
    let mut shows_raw = use_signal(|| false);
    let check_id = use_id();
    let current = choice();
    let is_signed = current == Choice::Signed;
    let at_risk = usd_of(value_of(token_of("TRN")));

    let reopen = move |_| {
        accepts.set(false);
        choice.set(Choice::Open);
    };

    if current != Choice::Open {
        return rsx! {
            Panel { title: "Signature request",
                Outcome {
                    tone: orb_tone_of(!is_signed),
                    title: choice_title_of(current),
                    text: choice_words_of(current),
                    Button { variant: ButtonVariant::Outline, onclick: reopen, "Look at the request again" }
                }
            }
        };
    }

    rsx! {
        Panel { title: "Signature request", hint: SITE,
            div { role: "alert", class: "bg-destructive/10 flex flex-col gap-3 rounded-lg p-4",
                div { class: "text-destructive-ink flex items-center gap-2",
                    ShieldAlertIcon { class: "size-5 shrink-0" }
                    p { class: "text-sm font-medium text-balance", "This request looks like a theft" }
                }
                ul { class: "flex flex-col gap-2.5",
                    for finding in FINDINGS {
                        li { key: "{finding.title}", class: "flex flex-col",
                            span { class: "text-[13px] font-medium", "{finding.title}" }
                            span { class: "text-muted-foreground text-xs text-pretty", "{finding.text}" }
                        }
                    }
                }
            }
            DetailRow { label: "You could lose", "{at_risk}, illustrative" }
            div {
                button {
                    r#type: "button",
                    "aria-expanded": "{shows_raw()}",
                    class: "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex cursor-pointer items-center gap-1.5 rounded-sm text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px]",
                    onclick: move |_| shows_raw.toggle(),
                    ChevronRightIcon { class: "size-3.5 transition-[rotate] duration-150 in-aria-expanded:rotate-90" }
                    "What the site asked, word for word"
                }
                Fold { open: shows_raw(),
                    pre { class: "bg-foreground/[0.04] mt-2 rounded-lg p-3 font-mono text-xs whitespace-pre-wrap", "{RAW}" }
                }
            }
            Button {
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| choice.set(Choice::Rejected),
                ShieldBanIcon {}
                "Reject and block the site"
            }
            div { class: "flex flex-col gap-3",
                div { class: "flex items-start gap-2.5",
                    Checkbox {
                        id: "{check_id}",
                        checked: accepts(),
                        on_checked_change: move |next: bool| accepts.set(next),
                        class: "mt-0.5",
                    }
                    Label { r#for: "{check_id}", class: "text-muted-foreground leading-snug font-normal",
                        "I know this app and accept that it can take all my TRN."
                    }
                }
                Button {
                    variant: ButtonVariant::Destructive,
                    class: "w-full",
                    disabled: !accepts(),
                    onclick: move |_| choice.set(Choice::Signed),
                    "Sign anyway"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

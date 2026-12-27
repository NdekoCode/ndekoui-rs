use dioxus::prelude::*;
use ndekoui_dioxus::icons::SignatureIcon;

use crate::components::crypto_17::parts::panel::{
    DetailRow, Outcome, Panel, morph_state_of, use_work,
};
use crate::components::words::count_of;
use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::morph_button::{MorphButton, MorphLabels};
use crate::components::status_orb::StatusOrbTone;
use crate::components::token_mark::TokenMark;

const SEND_MS: u64 = 1400;

const NEEDED: usize = 3;

const YOU: usize = 0;

struct Signer {
    name: &'static str,
    role: &'static str,
    vote: Option<bool>,
}

static SIGNERS: [Signer; 5] = [
    Signer {
        name: "You",
        role: "Treasurer",
        vote: None,
    },
    Signer {
        name: "Ines Varga",
        role: "Founder",
        vote: Some(true),
    },
    Signer {
        name: "Tomas Lindqvist",
        role: "Operations",
        vote: Some(true),
    },
    Signer {
        name: "Mara Oduya",
        role: "Legal",
        vote: Some(false),
    },
    Signer {
        name: "Jun Aldana",
        role: "Engineering",
        vote: Some(false),
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Waiting,
    Ready,
    Refused,
}

fn vote_of(index: usize, mine: Option<bool>) -> Option<bool> {
    if index == YOU {
        return mine;
    }
    SIGNERS[index].vote
}

fn votes_for(choice: bool, mine: Option<bool>) -> usize {
    (0..SIGNERS.len())
        .filter(|index| vote_of(*index, mine) == Some(choice))
        .count()
}

fn verdict_of(mine: Option<bool>) -> Verdict {
    if votes_for(true, mine) >= NEEDED {
        return Verdict::Ready;
    }
    let most_refusals = SIGNERS.len() - NEEDED;
    if votes_for(false, mine) > most_refusals {
        return Verdict::Refused;
    }
    Verdict::Waiting
}

fn verdict_words_of(mine: Option<bool>) -> String {
    let approvals = votes_for(true, mine);
    match verdict_of(mine) {
        Verdict::Ready => "Enough approvals. Anyone of the group can send it.".to_string(),
        Verdict::Refused => "Too many refusals. This payment is closed.".to_string(),
        Verdict::Waiting => {
            let missing = NEEDED.saturating_sub(approvals);
            let more = count_of(missing, "more approval", None);
            format!("{more} needed before it can go out.")
        }
    }
}

fn vote_label_of(vote: Option<bool>) -> &'static str {
    match vote {
        Some(true) => "Approved",
        Some(false) => "Refused",
        None => "Waiting",
    }
}

fn vote_variant_of(vote: Option<bool>) -> BadgeVariant {
    match vote {
        Some(true) => BadgeVariant::Success,
        Some(false) => BadgeVariant::Destructive,
        None => BadgeVariant::Secondary,
    }
}

fn tick_class_of(is_filled: bool) -> &'static str {
    if is_filled {
        return "bg-success h-1.5 flex-1 rounded-full transition-colors duration-200";
    }
    "bg-foreground/10 h-1.5 flex-1 rounded-full transition-colors duration-200"
}

#[component]
pub fn Crypto17() -> Element {
    let mut mine = use_signal(|| None::<bool>);
    let mut is_sending = use_signal(|| false);
    let mut is_sent = use_signal(|| false);
    let vote = mine();
    let approvals = votes_for(true, vote);
    let is_ready = verdict_of(vote) == Verdict::Ready;
    let words = verdict_words_of(vote);

    use_work(is_sending, SEND_MS, move || is_sent.set(true));

    let restart = move |_| {
        mine.set(None);
        is_sent.set(false);
    };

    if is_sent() {
        return rsx! {
            Panel { title: "Payment 118",
                Outcome {
                    tone: StatusOrbTone::Success,
                    title: "The payment is on its way",
                    text: "420 OXD to Studio rent, approved by {approvals} people.",
                    Button { variant: ButtonVariant::Outline, onclick: restart, "Open the request again" }
                }
            }
        };
    }

    rsx! {
        Panel {
            title: "Payment 118",
            hint: "Asked by Ines Varga this morning",
            action: rsx! {
                TokenMark { seed: "OXD", badge: "tarnway" }
            },
            div { class: "flex flex-col gap-2",
                DetailRow { label: "Amount", "420 OXD" }
                DetailRow { label: "To", "Studio rent" }
                DetailRow { label: "Reason", "January rent" }
            }
            div { class: "flex flex-col gap-2",
                div { class: "flex items-baseline justify-between text-[13px]",
                    span { class: "font-medium", "Approvals" }
                    span { class: "text-muted-foreground tabular-nums", "{approvals} of {NEEDED}" }
                }
                div { "aria-hidden": "true", class: "flex gap-1",
                    for place in 0..NEEDED {
                        span { key: "{place}", class: tick_class_of(place < approvals) }
                    }
                }
                p { "aria-live": "polite", class: "text-muted-foreground text-xs", "{words}" }
            }
            ul { class: "flex flex-col gap-3",
                for (index, signer) in SIGNERS.iter().enumerate() {
                    li { key: "{signer.name}", class: "flex items-center gap-3",
                        Avatar { seed: signer.name, class: "size-7" }
                        div { class: "flex min-w-0 flex-1 flex-col",
                            span { class: "truncate text-[13px] font-medium", "{signer.name}" }
                            span { class: "text-muted-foreground truncate text-xs", "{signer.role}" }
                        }
                        Badge { variant: vote_variant_of(vote_of(index, vote)), {vote_label_of(vote_of(index, vote))} }
                    }
                }
            }
            if vote.is_none() {
                div { class: "flex gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Lg,
                        class: "flex-1",
                        onclick: move |_| mine.set(Some(false)),
                        "Refuse"
                    }
                    Button {
                        size: ButtonSize::Lg,
                        class: "flex-1",
                        onclick: move |_| mine.set(Some(true)),
                        SignatureIcon {}
                        "Approve"
                    }
                }
            } else {
                div { class: "flex gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Lg,
                        disabled: is_sending(),
                        onclick: move |_| mine.set(None),
                        "Change my vote"
                    }
                    MorphButton {
                        state: morph_state_of(is_sending()),
                        labels: MorphLabels::new("Send 420 OXD", "Sending", "Sent"),
                        size: ButtonSize::Lg,
                        class: "flex-1",
                        disabled: !is_ready,
                        onclick: move |_| is_sending.set(true),
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

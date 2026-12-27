use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, FileTextIcon, SignatureIcon};

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::signature_pad::{SignatureInk, SignaturePad, Stroke};

use self::parts::ink::{CARD, ENTER, is_signed};

const SEND_MS: u64 = 1000;

const SIGN_HERE: &str = "border-primary/50 text-primary-ink hover:bg-primary/5 focus-visible:ring-ring/30 flex h-20 w-full cursor-pointer items-center justify-center gap-2 rounded-md border border-dashed text-[13px] font-medium outline-none transition-[background-color,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.99] motion-reduce:active:scale-100 [&_svg]:size-4";

const SIGNED: &str = "border-foreground/30 hover:bg-foreground/[0.03] focus-visible:ring-ring/30 flex h-20 w-full cursor-pointer items-center justify-center rounded-md border-b p-1 outline-none transition-colors duration-150 focus-visible:ring-[3px] disabled:pointer-events-none";

const CLAUSES: [(&str, &str); 3] = [
    (
        "The room",
        "Harbour Hall lends its ground floor to the workshop from 9:00 to 17:00 on Saturday 20 February.",
    ),
    (
        "The deposit",
        "A deposit of 120 is paid with the booking and returned within ten days, less any repair.",
    ),
    (
        "Leaving the room",
        "Tables go back to the store room. The last person out closes the shutters and returns the key.",
    ),
];

fn labels() -> MorphLabels {
    MorphLabels::new("Finish and send", "Sending", "Sent")
}

fn badge_of(is_signed: bool, state: MorphState) -> (BadgeVariant, &'static str) {
    if state == MorphState::Done {
        return (BadgeVariant::Success, "Signed by both");
    }
    if is_signed {
        return (BadgeVariant::Info, "Ready to send");
    }
    (BadgeVariant::Warning, "Waiting for you")
}

#[component]
pub fn Signature03() -> Element {
    let mut is_open = use_signal(|| false);
    let mut draft = use_signal(Vec::<Stroke>::new);
    let mut signature = use_signal(Vec::<Stroke>::new);
    let mut state = use_signal(|| MorphState::Idle);
    let has_signature = !signature.read().is_empty();
    let is_settled = state() != MorphState::Idle;
    let (badge_variant, badge_text) = badge_of(has_signature, state());

    use_cleanup_effect(move || {
        if state() != MorphState::Busy {
            return;
        }
        let timer = start_timeout(move || state.set(MorphState::Done), SEND_MS);
        on_cleanup(move || timer.clear());
    });

    let mut open = move || {
        let current = signature.peek().clone();
        draft.set(current);
        is_open.set(true);
    };
    let place = move |_| {
        let drawn = draft.peek().clone();
        signature.set(drawn);
        is_open.set(false);
    };
    let restart = move |_| {
        signature.set(Vec::new());
        state.set(MorphState::Idle);
    };
    rsx! {
        section { aria_label: "Room agreement", class: cn(&[CARD, "w-full min-w-0 max-w-lg p-1.5"]),
            header { class: "flex items-center gap-2.5 px-3 pt-2 pb-3",
                FileTextIcon { class: "text-muted-foreground size-4" }
                h3 { class: "min-w-0 flex-1 text-sm font-medium text-pretty", "Room agreement, Harbour Hall" }
                Badge { variant: badge_variant, "{badge_text}" }
            }
            div { class: "bg-background hairline-ring ring-border flex flex-col gap-4 rounded-lg px-6 py-7",
                for (index, (title, text)) in CLAUSES.into_iter().enumerate() {
                    div { key: "{title}", class: "flex gap-3 text-[13px] leading-6",
                        span { class: "text-muted-foreground w-4 tabular-nums", "{index + 1}." }
                        p {
                            span { class: "font-medium", "{title}. " }
                            "{text}"
                        }
                    }
                }
                div { class: "grid gap-6 pt-4 sm:grid-cols-2",
                    div { class: "flex flex-col gap-1.5",
                        div { class: "border-foreground/30 flex h-20 items-end border-b pb-2",
                            span { class: "truncate text-2xl leading-relaxed", style: "font-family:'Snell Roundhand','Segoe Script',cursive", "Oskar Lindqvist" }
                        }
                        span { class: "text-muted-foreground text-xs", "Oskar Lindqvist, for the hall" }
                    }
                    div { class: "flex flex-col gap-1.5",
                        if has_signature {
                            button {
                                r#type: "button",
                                class: SIGNED,
                                aria_label: "Change your signature",
                                disabled: is_settled,
                                onclick: move |_| open(),
                                SignatureInk { strokes: signature(), class: "h-full w-auto" }
                            }
                        } else {
                            button { r#type: "button", class: SIGN_HERE, onclick: move |_| open(),
                                SignatureIcon {}
                                "Sign here"
                            }
                        }
                        span { class: "text-muted-foreground text-xs", "Tomasa Reyes, for the workshop" }
                    }
                }
            }
            footer { class: "flex min-h-14 flex-wrap items-center justify-between gap-2 px-3 pt-3 pb-1.5",
                if state() == MorphState::Done {
                    p { role: "status", class: cn(&[ENTER, "flex items-center gap-1.5 text-[13px]"]),
                        CheckIcon { class: "text-success-foreground size-4" }
                        "Both sides have a copy."
                    }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, onclick: restart, "Start again" }
                } else {
                    p { class: "text-muted-foreground text-xs", "Fictional agreement" }
                    MorphButton {
                        state: state(),
                        labels: labels(),
                        disabled: !has_signature,
                        onclick: move |_| {
                            if !is_settled {
                                state.set(MorphState::Busy);
                            }
                        },
                    }
                }
            }
        }
        Dialog { open: is_open(), on_open_change: move |next| is_open.set(next),
            DialogContent { class: "sm:max-w-md",
                DialogHeader {
                    DialogTitle { "Sign as Tomasa Reyes" }
                    DialogDescription { "Use a finger, a pen or the mouse. You can change it until you send." }
                }
                SignaturePad { strokes: draft(), on_strokes_change: move |next| draft.set(next) }
                DialogFooter {
                    Button { variant: ButtonVariant::Outline, onclick: move |_| is_open.set(false), "Cancel" }
                    Button { disabled: !is_signed(&draft.read()), onclick: place, "Place signature" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

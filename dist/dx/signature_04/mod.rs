use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowDownIcon, CheckIcon, PencilIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::progress::Progress;
use crate::components::signature_pad::{SignatureInk, SignaturePad};

use self::parts::field::focus_on;
use self::parts::ink::{CARD, ENTER, is_signed, sample_initials};

const PLACE: &str = "focus-visible:ring-ring/50 flex h-11 w-20 shrink-0 cursor-pointer items-center justify-center rounded-md border text-xs outline-none transition-[background-color,border-color,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.97] motion-reduce:active:scale-100";

const PLACE_EMPTY: &str =
    "border-dashed border-primary/50 text-primary-ink hover:bg-primary/5 font-medium";

const PLACE_DONE: &str = "border-transparent bg-foreground/[0.04] hover:bg-foreground/[0.07]";

const PLACE_COUNT: usize = 4;

static PLACES: [(&str, &str); PLACE_COUNT] = [
    (
        "Opening hours",
        "The studio is open to members from 8:00 to 22:00, every day except the first Monday of the month.",
    ),
    (
        "Kiln",
        "Only people who followed the kiln session may start it. Write the temperature in the book.",
    ),
    (
        "Materials",
        "Clay and glazes are counted by weight and paid at the end of the month.",
    ),
    (
        "Leaving",
        "A month of notice is enough. Shelves are emptied within two weeks.",
    ),
];

type Placed = [bool; PLACE_COUNT];

fn placed_count_of(placed: &Placed) -> usize {
    placed.iter().filter(|is_placed| **is_placed).count()
}

fn next_open_of(placed: &Placed) -> Option<usize> {
    placed.iter().position(|is_placed| !is_placed)
}

fn place_class_of(is_placed: bool) -> String {
    match is_placed {
        true => cn(&[PLACE, PLACE_DONE]),
        false => cn(&[PLACE, PLACE_EMPTY]),
    }
}

fn place_label_of(is_placed: bool, title: &str) -> String {
    match is_placed {
        true => format!("Remove your initials from {title}"),
        false => format!("Initial {title}"),
    }
}

fn place_id_of(prefix: &str, index: usize) -> String {
    format!("{prefix}-place-{index}")
}

#[component]
pub fn Signature04() -> Element {
    let prefix = use_id();
    let mut initials = use_signal(sample_initials);
    let mut is_editing = use_signal(|| false);
    let mut placed = use_signal(|| [true, false, false, false]);
    let mut is_done = use_signal(|| false);
    let count = placed_count_of(&placed.read());
    let is_complete = count == PLACE_COUNT;
    let has_initials = is_signed(&initials.read());
    let toggle_prefix = prefix.clone();
    let place_prefix = prefix.clone();
    let toggle = move |index: usize| {
        let mut placed = placed;
        let mut next = *placed.peek();
        next[index] = !next[index];
        placed.set(next);
        let following = next_open_of(&next).filter(|_| next[index]);
        if let Some(following) = following {
            focus_on(&place_id_of(&toggle_prefix, following));
        }
    };
    let go_next = move |_| {
        let open = next_open_of(&placed.peek());
        if let Some(index) = open {
            focus_on(&place_id_of(&prefix, index));
        }
    };
    let restart = move |_| {
        placed.set([false; PLACE_COUNT]);
        is_done.set(false);
    };
    rsx! {
        section { aria_label: "Initials on every part", class: cn(&[CARD, "flex w-full max-w-lg flex-col gap-4 p-4"]),
            div { class: "flex items-center gap-3",
                div { class: "bg-foreground/[0.03] flex h-14 w-28 shrink-0 items-center justify-center rounded-lg p-1",
                    SignatureInk { strokes: initials(), weight: 2.5, class: "h-full w-auto" }
                }
                div { class: "flex min-w-0 flex-1 flex-col",
                    h3 { class: "truncate text-sm font-medium", "Studio rules" }
                    p { class: "text-muted-foreground text-xs", "Press each box to place your initials." }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: is_done(),
                    aria_expanded: "{is_editing()}",
                    onclick: move |_| is_editing.toggle(),
                    PencilIcon {}
                    "Change"
                }
            }
            if is_editing() {
                div { class: cn(&[ENTER, "flex flex-col gap-2"]),
                    SignaturePad {
                        label: "Initials",
                        hint: "Draw your initials",
                        weight: 2.5,
                        strokes: initials(),
                        on_strokes_change: move |next| initials.set(next),
                    }
                    Button {
                        size: ButtonSize::Sm,
                        class: "self-end",
                        disabled: !has_initials,
                        onclick: move |_| is_editing.set(false),
                        "Use these initials"
                    }
                }
            }
            ol { class: "divide-foreground/8 flex flex-col divide-y",
                for (index, (title, text)) in PLACES.iter().copied().enumerate() {
                    li { key: "{title}", class: "flex items-center gap-4 py-3",
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            span { class: "text-[13px] font-medium", "{title}" }
                            span { class: "text-muted-foreground text-xs leading-5", "{text}" }
                        }
                        button {
                            id: place_id_of(&place_prefix, index),
                            r#type: "button",
                            class: place_class_of(placed()[index]),
                            aria_label: place_label_of(placed()[index], title),
                            aria_pressed: "{placed()[index]}",
                            disabled: is_done() || !has_initials,
                            onclick: {
                                let toggle = toggle.clone();
                                move |_| toggle(index)
                            },
                            if placed()[index] {
                                span { class: cn(&["flex h-full items-center justify-center", ENTER]),
                                    SignatureInk { strokes: initials(), weight: 2.5, class: "h-full w-auto" }
                                }
                            } else {
                                "Initial"
                            }
                        }
                    }
                }
            }
            div { class: "flex items-center gap-3",
                Progress { class: "flex-1", value: count as f64, max: PLACE_COUNT as f64, aria_label: "Places initialled" }
                span { role: "status", class: "text-muted-foreground text-xs tabular-nums", "{count} of {PLACE_COUNT}" }
                if is_done() {
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, onclick: restart,
                        CheckIcon { class: "text-success-foreground" }
                        "Done, start again"
                    }
                } else if is_complete {
                    Button { size: ButtonSize::Sm, onclick: move |_| is_done.set(true), "Finish" }
                } else {
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: go_next,
                        ArrowDownIcon {}
                        "Next place"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CheckIcon;

use crate::components::button::{Button, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::input::Input;
use crate::components::segments::{Segment, Segments};
use crate::components::signature_pad::{SignatureInk, SignaturePad, Stroke};

use self::parts::ink::{CARD, ENTER, is_signed};

const HAND: &str = "hairline-ring ring-border hover:bg-foreground/[0.02] focus-visible:ring-ring/40 flex h-16 cursor-pointer items-center justify-center overflow-hidden rounded-lg px-4 text-3xl outline-none transition-[background-color,box-shadow] duration-150 focus-visible:ring-[3px] aria-pressed:ring-2 aria-pressed:ring-primary";

struct Hand {
    name: &'static str,
    style: &'static str,
}

static HANDS: [Hand; 3] = [
    Hand {
        name: "Round",
        style: "font-family:'Snell Roundhand','Segoe Script','Brush Script MT',cursive",
    },
    Hand {
        name: "Quick",
        style: "font-family:'Bradley Hand','Segoe Print','Comic Sans MS',cursive;font-style:italic",
    },
    Hand {
        name: "Classic",
        style: "font-family:'Savoye LET','Palatino Linotype',Palatino,Georgia,serif;font-style:italic",
    },
];

fn way_segments() -> Vec<Segment> {
    vec![
        Segment::new("type", "Type it"),
        Segment::new("draw", "Draw it"),
    ]
}

fn shown_name_of(name: &str) -> String {
    let typed = name.trim();
    if typed.is_empty() {
        return "Your name".to_string();
    }
    typed.to_string()
}

#[component]
pub fn Signature02() -> Element {
    let mut way = use_signal(|| "type".to_string());
    let mut name = use_signal(|| "Saoirse Byrne".to_string());
    let mut hand = use_signal(|| 0_usize);
    let mut strokes = use_signal(Vec::<Stroke>::new);
    let mut has_agreed = use_signal(|| false);
    let mut is_adopted = use_signal(|| false);
    let is_typed = way() == "type";
    let has_name = !name.read().trim().is_empty();
    let is_ready = match is_typed {
        true => has_name,
        false => is_signed(&strokes.read()),
    };
    let can_adopt = is_ready && has_agreed();
    let shown = shown_name_of(&name.read());
    if is_adopted() {
        return rsx! {
            section { aria_label: "Adopted signature", class: cn(&[CARD, ENTER, "flex w-full min-w-0 max-w-md flex-col gap-4 p-5"]),
                div { role: "status", class: "flex items-center gap-2 text-sm font-medium",
                    CheckIcon { class: "text-success-foreground size-4" }
                    "This is now your signature"
                }
                div { class: "border-foreground/20 flex h-28 items-end justify-center overflow-hidden border-b pb-2",
                    if is_typed {
                        span { class: "truncate text-4xl leading-relaxed", style: HANDS[hand()].style, "{shown}" }
                    } else {
                        SignatureInk { strokes: strokes(), class: "h-full w-auto" }
                    }
                }
                Button { variant: ButtonVariant::Outline, class: "self-end", onclick: move |_| is_adopted.set(false), "Make another" }
            }
        };
    }
    rsx! {
        section { aria_label: "Make a signature", class: cn(&[CARD, "flex w-full min-w-0 max-w-md flex-col gap-4 p-5"]),
            div { class: "flex items-center justify-between gap-3",
                h3 { class: "text-sm font-medium", "Make a signature" }
                Segments {
                    label: "Way to sign",
                    value: way(),
                    segments: way_segments(),
                    on_value_change: move |next| way.set(next),
                }
            }
            if is_typed {
                div { class: cn(&[ENTER, "flex min-h-64 flex-col gap-3"]),
                    Input {
                        aria_label: "Full name",
                        placeholder: "Full name",
                        value: name(),
                        on_value_change: move |next: String| name.set(next),
                    }
                    div { role: "group", aria_label: "Handwriting", class: "flex flex-col gap-2",
                        for (index, choice) in HANDS.iter().enumerate() {
                            button {
                                key: "{choice.name}",
                                r#type: "button",
                                aria_pressed: "{index == hand()}",
                                aria_label: "{choice.name} handwriting",
                                class: HAND,
                                style: choice.style,
                                onclick: move |_| hand.set(index),
                                span { class: "truncate leading-relaxed", "{shown}" }
                            }
                        }
                    }
                }
            } else {
                div { class: cn(&[ENTER, "flex min-h-64 flex-col justify-center"]),
                    SignaturePad { strokes: strokes(), on_strokes_change: move |next| strokes.set(next) }
                }
            }
            label { class: "flex cursor-pointer items-start gap-2.5 text-xs text-pretty",
                Checkbox { class: "mt-px", checked: has_agreed(), on_checked_change: move |next| has_agreed.set(next) }
                "I agree that this signature stands for my handwritten one."
            }
            Button { class: "w-full", disabled: !can_adopt, onclick: move |_| is_adopted.set(true), "Adopt this signature" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

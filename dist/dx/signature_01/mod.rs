use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, DownloadIcon, PencilIcon};

use crate::components::button::{Button, ButtonVariant};
use crate::components::segments::{Segment, Segments};
use crate::components::signature_pad::{SignatureInk, SignaturePad, Stroke, signature_svg};

use self::parts::ink::{CARD, ENTER, is_signed};

const FILE_INK: &str = "#111827";

fn weight_of(id: &str) -> f64 {
    match id {
        "fine" => 5.0,
        "bold" => 13.0,
        _ => 8.0,
    }
}

fn weight_segments() -> Vec<Segment> {
    vec![
        Segment::new("fine", "Fine"),
        Segment::new("medium", "Medium"),
        Segment::new("bold", "Bold"),
    ]
}

fn file_address_of(strokes: &[Stroke]) -> String {
    let svg = signature_svg(strokes, FILE_INK);
    let encoded = svg
        .replace('%', "%25")
        .replace('#', "%23")
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace('"', "'");
    format!("data:image/svg+xml;charset=utf-8,{encoded}")
}

fn problem_of(strokes: &[Stroke]) -> &'static str {
    match strokes.is_empty() {
        true => "Draw your signature first",
        false => "This is only a dot. Draw your full signature",
    }
}

#[component]
pub fn Signature01() -> Element {
    let mut strokes = use_signal(Vec::<Stroke>::new);
    let mut weight = use_signal(|| "medium".to_string());
    let mut is_saved = use_signal(|| false);
    let mut problem = use_signal(|| "");
    let save = move |_| {
        if is_signed(&strokes.peek()) {
            is_saved.set(true);
            return;
        }
        let found = problem_of(&strokes.peek());
        problem.set(found);
    };
    rsx! {
        section { aria_label: "Your signature", class: cn(&[CARD, "flex w-full max-w-md flex-col gap-4 p-4"]),
            if is_saved() {
                div { class: cn(&[ENTER, "flex flex-col gap-4"]),
                    div { role: "status", class: "flex items-center gap-2 text-sm font-medium",
                        span { class: "bg-success/10 text-success-foreground flex size-5 items-center justify-center rounded-full",
                            CheckIcon { class: "size-3" }
                        }
                        "Signature saved"
                    }
                    div { class: "bg-foreground/[0.03] rounded-lg p-4",
                        SignatureInk { strokes: strokes(), weight: weight_of(&weight.read()) }
                    }
                    div { class: "flex flex-wrap justify-end gap-2",
                        Button { variant: ButtonVariant::Ghost, onclick: move |_| is_saved.set(false),
                            PencilIcon {}
                            "Change it"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            href: file_address_of(&strokes.read()),
                            "download": "signature.svg",
                            DownloadIcon {}
                            "Download SVG"
                        }
                    }
                }
            } else {
                div { class: cn(&[ENTER, "flex flex-col gap-4"]),
                    div { class: "flex items-center justify-between gap-3",
                        h3 { class: "text-sm font-medium", "Your signature" }
                        Segments {
                            label: "Pen",
                            value: weight(),
                            segments: weight_segments(),
                            on_value_change: move |next| weight.set(next),
                        }
                    }
                    SignaturePad {
                        strokes: strokes(),
                        weight: weight_of(&weight.read()),
                        invalid: !problem().is_empty(),
                        on_strokes_change: move |next| {
                            strokes.set(next);
                            problem.set("");
                        },
                    }
                    div { class: "flex items-center justify-between gap-3",
                        p { role: "alert", class: "text-destructive-ink text-xs", {problem()} }
                        Button { onclick: save, "Save signature" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

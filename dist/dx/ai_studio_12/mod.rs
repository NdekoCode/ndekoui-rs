use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::EraserIcon;

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonVariant};
use crate::components::label::Label;
use crate::components::switch::Switch;
use crate::components::textarea::Textarea;

use self::parts::panel::{HINT, Meter, PanelCard, WELL};

const WINDOW: usize = 400;

const PRICE_PER_MILLION: f64 = 3.0;

const START_TEXT: &str = "Summarise the maintenance log for bay 12.\nKeep the temperatures, drop the greetings, and flag anything above 80.5 degrees.";

const TOKEN: &str =
    "rounded-[3px] whitespace-pre-wrap transition-[background-color,box-shadow] duration-150";

const PICKED: &str = "ring-foreground/60 ring-1";

const TOKENS: &str = "focus-visible:ring-ring/40 max-h-56 overflow-y-auto rounded-md p-1 text-[13px] leading-7 break-words outline-none focus-visible:ring-2";

const TINTS: [&str; 5] = [
    "background-color:color-mix(in oklab, var(--series-1) 24%, transparent)",
    "background-color:color-mix(in oklab, var(--series-2) 24%, transparent)",
    "background-color:color-mix(in oklab, var(--series-3) 24%, transparent)",
    "background-color:color-mix(in oklab, var(--series-4) 24%, transparent)",
    "background-color:color-mix(in oklab, var(--series-5) 24%, transparent)",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Word,
    Number,
    Mark,
    Space,
}

fn kind_of(letter: char) -> Kind {
    if letter.is_alphabetic() {
        return Kind::Word;
    }
    if letter.is_ascii_digit() {
        return Kind::Number;
    }
    if letter.is_whitespace() {
        return Kind::Space;
    }
    Kind::Mark
}

fn longest_of(kind: Kind) -> usize {
    match kind {
        Kind::Word => 5,
        Kind::Number => 3,
        Kind::Mark | Kind::Space => 1,
    }
}

fn is_lone_space(piece: &str) -> bool {
    piece == " "
}

fn pieces_of(text: &str) -> Vec<String> {
    let mut pieces: Vec<String> = Vec::new();
    let mut length = 0;
    let mut previous = Kind::Mark;
    for letter in text.chars() {
        let kind = kind_of(letter);
        let last_is_space = pieces.last().is_some_and(|piece| is_lone_space(piece));
        let joins_space = last_is_space && kind == Kind::Word;
        let has_room = length < longest_of(kind);
        let continues = kind == previous && has_room && !pieces.is_empty();
        previous = kind;
        if joins_space || continues {
            if let Some(piece) = pieces.last_mut() {
                piece.push(letter);
            }
            length += 1;
            if joins_space {
                length = 1;
            }
            continue;
        }
        pieces.push(letter.to_string());
        length = 1;
    }
    pieces
}

fn id_of(piece: &str) -> u32 {
    let mut value = 7_u32;
    for byte in piece.bytes() {
        value = value.wrapping_mul(31).wrapping_add(u32::from(byte));
    }
    value % 50_000
}

fn style_of(index: usize, is_tinted: bool) -> &'static str {
    if !is_tinted {
        return "";
    }
    TINTS[index % TINTS.len()]
}

fn token_class_of(is_picked: bool) -> String {
    if is_picked {
        return cn(&[TOKEN, PICKED]);
    }
    TOKEN.to_string()
}

fn picked_after(key: &str, picked: Option<usize>, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match (key, picked) {
        ("ArrowRight", None) => Some(0),
        ("ArrowRight", Some(index)) => Some((index + 1).min(last)),
        ("ArrowLeft", Some(index)) => Some(index.saturating_sub(1)),
        ("Home", _) => Some(0),
        ("End", _) => Some(last),
        ("Escape", _) => None,
        _ => picked,
    }
}

fn is_moving(key: &str) -> bool {
    matches!(key, "ArrowRight" | "ArrowLeft" | "Home" | "End")
}

fn shown_piece_of(piece: &str) -> String {
    piece.replace('\n', "line break").replace(' ', "\u{00b7}")
}

fn detail_of(pieces: &[String], picked: Option<usize>) -> String {
    let piece = picked.and_then(|index| pieces.get(index));
    let Some(piece) = piece else {
        return "Point at a token, or use the arrow keys, to read its number.".to_string();
    };
    let shown = shown_piece_of(piece);
    let id = id_of(piece);
    let letters = count_of(piece.chars().count(), "letter", None);
    format!("\"{shown}\" is number {id}, {letters}")
}

fn cost_of(tokens: usize) -> String {
    let cost = tokens as f64 * PRICE_PER_MILLION / 1_000_000.0;
    format!("${cost:.6}")
}

fn fill_of(tokens: usize) -> f64 {
    let share = tokens as f64 / WINDOW as f64;
    share.min(1.0) * 100.0
}

fn window_line_of(tokens: usize) -> String {
    if tokens > WINDOW {
        let extra = count_of(tokens - WINDOW, "token", None);
        return format!("{extra} over the limit of {WINDOW}");
    }
    format!("{} left of {WINDOW}", WINDOW - tokens)
}

fn window_class_of(tokens: usize) -> &'static str {
    if tokens > WINDOW {
        return "text-destructive-ink text-xs tabular-nums";
    }
    "text-muted-foreground text-xs tabular-nums"
}

#[component]
pub fn AiStudio12() -> Element {
    let mut text = use_signal(|| START_TEXT.to_string());
    let mut is_tinted = use_signal(|| true);
    let mut picked = use_signal(|| None::<usize>);
    let pieces = pieces_of(&text.read());
    let tokens = pieces.len();
    let letters = text.read().chars().count();

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "Token counter",
            hint: "How a model cuts your text into pieces.",
            note: "Approximate cut, illustrative numbers and price. Each model has its own.",
            action: rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    disabled: tokens == 0,
                    onclick: move |_| {
                        text.set(String::new());
                        picked.set(None);
                    },
                    EraserIcon {}
                    "Clear text"
                }
            },
            Textarea {
                value: text(),
                class: "min-h-24",
                aria_label: "Text to count",
                placeholder: "Type or paste a text",
                on_value_change: move |next: String| {
                    text.set(next);
                    picked.set(None);
                },
            }
            dl { class: "grid grid-cols-3 gap-3",
                div {
                    dt { class: HINT, "Tokens" }
                    dd { "aria-live": "polite", class: "text-2xl font-semibold tabular-nums", "{tokens}" }
                }
                div {
                    dt { class: HINT, "Letters" }
                    dd { class: "text-2xl font-semibold tabular-nums", "{letters}" }
                }
                div {
                    dt { class: HINT, "Cost to send" }
                    dd { class: "text-2xl font-semibold tabular-nums max-sm:text-lg", {cost_of(tokens)} }
                }
            }
            div { class: "flex flex-col gap-1.5",
                Meter { value: fill_of(tokens), label: "Share of the limit" }
                span { class: window_class_of(tokens), {window_line_of(tokens)} }
            }
            div { class: cn(&[WELL, "flex flex-col gap-3 p-3"]),
                div { class: "flex flex-wrap items-center justify-between gap-2",
                    p { "aria-live": "polite", class: HINT, {detail_of(&pieces, picked())} }
                    Label { class: "font-normal",
                        Switch {
                            checked: is_tinted(),
                            on_checked_change: move |next: bool| is_tinted.set(next),
                        }
                        "Show the cuts"
                    }
                }
                p {
                    class: TOKENS,
                    tabindex: "0",
                    role: "group",
                    aria_label: "Tokens",
                    onmouseleave: move |_| picked.set(None),
                    onkeydown: move |event: KeyboardEvent| {
                        let key = event.key().to_string();
                        if is_moving(&key) {
                            event.prevent_default();
                        }
                        picked.set(picked_after(&key, picked(), tokens));
                    },
                    if tokens == 0 {
                        span { class: "text-muted-foreground", "The pieces appear here as you type." }
                    }
                    for (index, piece) in pieces.iter().enumerate() {
                        span {
                            key: "{index}",
                            class: token_class_of(picked() == Some(index)),
                            style: style_of(index, is_tinted()),
                            onmouseenter: move |_| picked.set(Some(index)),
                            onclick: move |_| picked.set(Some(index)),
                            "{piece}"
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

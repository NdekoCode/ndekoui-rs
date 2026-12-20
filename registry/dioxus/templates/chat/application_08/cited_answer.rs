use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::words::leading_space_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::streamed_text::{
    StreamCaret, ink_class_of, shown_count_of, use_revealed_count,
};

use super::data::{AnswerToken, SOURCES, Source, answer_tokens, source_of};
use super::session::ANSWER_WORD_MS;

const MARK: &str = "keycap-3d focus-visible:ring-ring/25 relative ms-1 inline-flex h-4 min-w-4 cursor-pointer items-center justify-center rounded-[4px] px-1 align-[0.12em] text-[10px] leading-none font-medium tabular-nums transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const MARK_OVERLAY: &str = "bg-primary/15 pointer-events-none absolute inset-0 rounded-[inherit] transition-opacity duration-150";

const SOURCE_ROW: &str = "bg-foreground/[0.04] relative flex min-w-0 items-center gap-2.5 overflow-hidden rounded-lg p-2";

const SOURCE_OVERLAY: &str =
    "bg-primary/10 pointer-events-none absolute inset-0 transition-opacity duration-150";

const SOURCE_TITLE: &str = "truncate text-[13px] font-medium transition-colors duration-150";

fn is_cite_of(token: &AnswerToken, number: usize) -> bool {
    *token == AnswerToken::Cite(number)
}

/// A source shows under the answer once its first mark has streamed in.
fn first_mark_of(tokens: &[AnswerToken], source: &Source) -> usize {
    let found = tokens
        .iter()
        .position(|token| is_cite_of(token, source.number));
    found.unwrap_or(0)
}

fn lit_overlay_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "opacity-100";
    }
    "opacity-0"
}

fn lit_text_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "text-primary-ink";
    }
    "text-muted-foreground"
}

fn toggled_pin(current: Option<usize>, number: usize) -> Option<usize> {
    if current == Some(number) {
        return None;
    }
    Some(number)
}

fn ink_of(is_streaming: bool, is_shown: bool) -> &'static str {
    let ink = ink_class_of(is_streaming, is_shown);
    ink.unwrap_or_default()
}

/// A numbered mark in the answer: pointing at it or focusing it lights
/// its source, and a press pins the light.
#[component]
fn CitationMark(
    source: &'static Source,
    is_shown: bool,
    is_streaming: bool,
    is_lit: bool,
    is_pinned: bool,
    on_hover: EventHandler<Option<usize>>,
    on_pin: EventHandler<usize>,
) -> Element {
    let number = source.number;
    let label = format!("Source {}: {}, {}", number, source.title, source.product);
    let text = lit_text_of(is_lit);
    let ink = ink_of(is_streaming, is_shown);
    let class = cn(&[MARK, text, ink]);
    let overlay_class = cn(&[MARK_OVERLAY, lit_overlay_of(is_lit)]);
    rsx! {
        button {
            r#type: "button",
            aria_pressed: is_pinned.to_string(),
            aria_label: label,
            onpointerenter: move |_| on_hover.call(Some(number)),
            onpointerleave: move |_| on_hover.call(None),
            onfocusin: move |_| on_hover.call(Some(number)),
            onfocusout: move |_| on_hover.call(None),
            onclick: move |_| on_pin.call(number),
            class,
            span { aria_hidden: "true", class: overlay_class }
            span { class: "relative", "{number}" }
        }
    }
}

/// A source under the answer, lit with the marks that cite it.
#[component]
fn SourceRow(source: &'static Source, is_shown: bool, is_streaming: bool, is_lit: bool) -> Element {
    let ink = ink_of(is_streaming, is_shown);
    let class = cn(&[SOURCE_ROW, ink]);
    let overlay_class = cn(&[SOURCE_OVERLAY, lit_overlay_of(is_lit)]);
    let title_class = cn(&[SOURCE_TITLE, lit_text_of(is_lit)]);
    rsx! {
        li { class,
            span { aria_hidden: "true", class: overlay_class }
            BrandTile {
                brand: source.brand,
                size: BrandTileSize::Lg,
                title: source.product,
                class: "relative",
            }
            span { class: "relative flex min-w-0 flex-1 flex-col leading-tight",
                span { class: title_class, "{source.title}" }
                span { class: "text-muted-foreground truncate text-xs", "{source.excerpt}" }
            }
            span { class: "keycap-3d text-muted-foreground relative inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-full px-1 text-[10px] tabular-nums",
                "{source.number}"
            }
        }
    }
}

/// The answer, streamed word by word with its numbered marks, and the
/// sources it cites under it.
#[component]
pub fn CitedAnswer(
    is_streaming: bool,
    is_running: bool,
    demo_lit_source: Option<usize>,
) -> Element {
    let mut hovered = use_signal(|| None::<usize>);
    let mut pinned = use_signal(|| None::<usize>);
    let tokens = answer_tokens();
    let total = tokens.len();
    let count = use_revealed_count(total, is_running, ANSWER_WORD_MS, 1);
    let shown = shown_count_of(is_streaming, count, total);
    let chosen = hovered().or(pinned());
    let lit = chosen.or(demo_lit_source);
    let pinned_now = pinned();
    let hover = move |number: Option<usize>| hovered.set(number);
    let pin = move |number: usize| {
        let next = toggled_pin(*pinned.peek(), number);
        pinned.set(next);
    };
    let first_marks: Vec<usize> = SOURCES
        .iter()
        .map(|source| first_mark_of(&tokens, source))
        .collect();
    let mut words = Vec::new();
    for (index, token) in tokens.into_iter().enumerate() {
        let is_shown = index < shown;
        let word = match token {
            AnswerToken::Cite(number) => rsx! {
                CitationMark {
                    source: source_of(number),
                    is_shown,
                    is_streaming,
                    is_lit: lit == Some(number),
                    is_pinned: pinned_now == Some(number),
                    on_hover: hover,
                    on_pin: pin,
                }
            },
            AnswerToken::Word(text) => {
                let is_last = index + 1 == shown;
                let has_caret = is_running && is_last;
                rsx! {
                    "{leading_space_of(index)}"
                    span { class: ink_class_of(is_streaming, is_shown),
                        "{text}"
                        if has_caret {
                            StreamCaret {}
                        }
                    }
                }
            }
        };
        words.push(word);
    }
    rsx! {
        div { class: "flex flex-col gap-3",
            p { class: "text-sm leading-relaxed", {words.into_iter()} }
            div { class: "flex flex-col gap-1.5",
                p { class: "text-muted-foreground flex items-center gap-2 px-0.5 text-xs",
                    "Sources"
                    Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                }
                ul { aria_label: "Sources", class: "flex flex-col gap-1.5",
                    for (source, first_mark) in SOURCES.iter().zip(first_marks) {
                        SourceRow {
                            key: "{source.number}",
                            source,
                            is_shown: first_mark < shown,
                            is_streaming,
                            is_lit: lit == Some(source.number),
                        }
                    }
                }
            }
        }
    }
}

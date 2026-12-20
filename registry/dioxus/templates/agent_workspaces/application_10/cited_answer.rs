use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::words::leading_space_of;
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::streamed_text::{
    StreamCaret, ink_class_of, shown_count_of, use_revealed_count,
};

use super::data::{AnswerToken, SOURCES, Source, answer_tokens};
use super::session::ANSWER_WORD_MS;

const CITE: &str = "keycap-3d focus-visible:ring-ring/25 relative ms-1 inline-flex h-4 min-w-4 cursor-pointer items-center justify-center rounded-[4px] px-1 align-[0.12em] text-[10px] leading-none font-medium tabular-nums transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const CITE_OVERLAY: &str = "bg-primary/15 pointer-events-none absolute inset-0 rounded-[inherit] transition-opacity duration-150";

const PILL: &str = "bg-foreground/[0.05] relative flex h-7 max-w-full items-center gap-1.5 overflow-hidden rounded-full ps-1 pe-1.5 text-xs";

const PILL_OVERLAY: &str =
    "bg-primary/12 pointer-events-none absolute inset-0 transition-opacity duration-150";

const PILL_TITLE: &str = "relative min-w-0 truncate transition-colors duration-150";

fn source_of(number: usize) -> &'static Source {
    let found = SOURCES.iter().find(|candidate| candidate.number == number);
    found.unwrap_or(&SOURCES[0])
}

fn is_cite_of(token: &AnswerToken, number: usize) -> bool {
    *token == AnswerToken::Cite(number)
}

/// Where the first mark of a source sits in the answer.
fn first_mark_of(tokens: &[AnswerToken], number: usize) -> Option<usize> {
    tokens.iter().position(|token| is_cite_of(token, number))
}

/// A source shows under the answer once its first mark has streamed in.
fn is_mark_shown(first_mark: Option<usize>, shown: usize) -> bool {
    let Some(mark) = first_mark else {
        return true;
    };
    mark < shown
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

/// The source a person points at, else the one they pinned, else the one
/// the demonstration lights.
fn lit_of(hovered: Option<usize>, pinned: Option<usize>, demo_lit: Option<usize>) -> Option<usize> {
    let chosen = hovered.or(pinned);
    chosen.or(demo_lit)
}

/// The numbered mark after a claim: pointing at it lights its source,
/// pressing it keeps the source lit.
#[component]
fn CitationMark(
    number: usize,
    is_shown: bool,
    is_streaming: bool,
    is_lit: bool,
    is_pinned: bool,
    on_hover: EventHandler<Option<usize>>,
    on_pin: EventHandler<usize>,
) -> Element {
    let source = source_of(number);
    let label = format!(
        "Source {}: {}, {}",
        source.number, source.title, source.product
    );
    let ink = ink_class_of(is_streaming, is_shown);
    let classes = cn(&[CITE, lit_text_of(is_lit), ink.unwrap_or_default()]);
    let overlay_class = cn(&[CITE_OVERLAY, lit_overlay_of(is_lit)]);

    rsx! {
        button {
            r#type: "button",
            "aria-pressed": "{is_pinned}",
            "aria-label": label,
            onpointerenter: move |_| on_hover.call(Some(number)),
            onpointerleave: move |_| on_hover.call(None),
            onfocus: move |_| on_hover.call(Some(number)),
            onblur: move |_| on_hover.call(None),
            onclick: move |_| on_pin.call(number),
            class: classes,
            span { "aria-hidden": "true", class: overlay_class }
            span { class: "relative", "{number}" }
        }
    }
}

/// A source under the answer, lit with its marks.
#[component]
fn SourcePill(number: usize, is_shown: bool, is_streaming: bool, is_lit: bool) -> Element {
    let source = source_of(number);
    let ink = ink_class_of(is_streaming, is_shown);
    let classes = cn(&[PILL, ink.unwrap_or_default()]);
    let overlay_class = cn(&[PILL_OVERLAY, lit_overlay_of(is_lit)]);
    let title_class = cn(&[PILL_TITLE, lit_text_of(is_lit)]);

    rsx! {
        li { class: classes,
            span { "aria-hidden": "true", class: overlay_class }
            BrandTile {
                brand: source.brand,
                title: source.product,
                class: "relative rounded-full",
            }
            span { class: title_class, "{source.title}" }
            span { class: "keycap-3d text-muted-foreground relative inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-full px-1 text-[10px] tabular-nums",
                "{number}"
            }
        }
    }
}

/// The answer streams in with its citation marks; pointing at a mark
/// lights its source under the answer. Only the answer draws again while
/// it streams.
#[component]
pub fn CitedAnswer(
    is_streaming: bool,
    is_active: bool,
    #[props(!optional)] demo_lit_source: Option<usize>,
) -> Element {
    let mut hovered = use_signal(|| None::<usize>);
    let mut pinned = use_signal(|| None::<usize>);
    let tokens = use_hook(answer_tokens);
    let total = tokens.len();
    let is_running = is_streaming && is_active;
    let count = use_revealed_count(total, is_running, ANSWER_WORD_MS, 1);
    let shown = shown_count_of(is_streaming, count, total);
    let lit = lit_of(hovered(), pinned(), demo_lit_source);
    let pinned_number = pinned();
    let marks = SOURCES
        .iter()
        .map(|source| first_mark_of(&tokens, source.number));
    let marks: Vec<Option<usize>> = marks.collect();
    let numbered = tokens.into_iter().enumerate();
    let pin =
        move |number: usize| pinned.with_mut(|current| *current = toggled_pin(*current, number));
    let pieces = numbered.map(|(index, token)| match token {
        AnswerToken::Cite(number) => rsx! {
            CitationMark {
                key: "{index}",
                number,
                is_shown: index < shown,
                is_streaming,
                is_lit: lit == Some(number),
                is_pinned: pinned_number == Some(number),
                on_hover: move |number| hovered.set(number),
                on_pin: pin,
            }
        },
        AnswerToken::Word(text) => rsx! {
            Fragment { key: "{index}",
                {leading_space_of(index)}
                span { class: ink_class_of(is_streaming, index < shown),
                    "{text}"
                    if is_streaming && index + 1 == shown {
                        StreamCaret {}
                    }
                }
            }
        },
    });
    let pieces: Vec<Element> = pieces.collect();

    rsx! {
        div { class: "flex flex-col gap-3",
            p { class: "text-sm leading-relaxed", {pieces.into_iter()} }
            ul { "aria-label": "Sources", class: "flex flex-wrap gap-1.5",
                for (source, first_mark) in SOURCES.iter().zip(marks) {
                    SourcePill {
                        key: "{source.number}",
                        number: source.number,
                        is_shown: is_mark_shown(first_mark, shown),
                        is_streaming,
                        is_lit: lit == Some(source.number),
                    }
                }
            }
        }
    }
}

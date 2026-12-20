use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    #[prop(into)] is_shown: Signal<bool>,
    #[prop(into)] is_streaming: Signal<bool>,
    #[prop(into)] is_lit: Signal<bool>,
    #[prop(into)] is_pinned: Signal<bool>,
    on_hover: Callback<Option<usize>>,
    on_pin: Callback<usize>,
) -> impl IntoView {
    let number = source.number;
    let label = format!("Source {}: {}, {}", number, source.title, source.product);
    let class = move || {
        let text = lit_text_of(is_lit.get());
        let ink = ink_of(is_streaming.get(), is_shown.get());
        cn(&[MARK, text, ink])
    };
    let overlay_class = move || cn(&[MARK_OVERLAY, lit_overlay_of(is_lit.get())]);
    view! {
        <button
            type="button"
            aria-pressed=move || is_pinned.get().to_string()
            aria-label=label
            on:pointerenter=move |_| on_hover.run(Some(number))
            on:pointerleave=move |_| on_hover.run(None)
            on:focusin=move |_| on_hover.run(Some(number))
            on:focusout=move |_| on_hover.run(None)
            on:click=move |_| on_pin.run(number)
            class=class
        >
            <span aria-hidden="true" class=overlay_class></span>
            <span class="relative">{number}</span>
        </button>
    }
}

/// A source under the answer, lit with the marks that cite it.
#[component]
fn SourceRow(
    source: &'static Source,
    #[prop(into)] is_shown: Signal<bool>,
    #[prop(into)] is_streaming: Signal<bool>,
    #[prop(into)] is_lit: Signal<bool>,
) -> impl IntoView {
    let class = move || {
        let ink = ink_of(is_streaming.get(), is_shown.get());
        cn(&[SOURCE_ROW, ink])
    };
    let overlay_class = move || cn(&[SOURCE_OVERLAY, lit_overlay_of(is_lit.get())]);
    let title_class = move || cn(&[SOURCE_TITLE, lit_text_of(is_lit.get())]);
    view! {
        <li class=class>
            <span aria-hidden="true" class=overlay_class></span>
            <BrandTile
                brand=source.brand
                size=BrandTileSize::Lg
                title=source.product
                class="relative"
            />
            <span class="relative flex min-w-0 flex-1 flex-col leading-tight">
                <span class=title_class>{source.title}</span>
                <span class="text-muted-foreground truncate text-xs">{source.excerpt}</span>
            </span>
            <span class="keycap-3d text-muted-foreground relative inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-full px-1 text-[10px] tabular-nums">
                {source.number}
            </span>
        </li>
    }
}

/// The answer, streamed word by word with its numbered marks, and the
/// sources it cites under it.
#[component]
pub fn CitedAnswer(
    #[prop(into)] is_streaming: Signal<bool>,
    #[prop(into)] is_running: Signal<bool>,
    #[prop(into)] demo_lit_source: Signal<Option<usize>>,
) -> impl IntoView {
    let hovered = RwSignal::new(None::<usize>);
    let pinned = RwSignal::new(None::<usize>);
    let tokens = answer_tokens();
    let total = tokens.len();
    let count = use_revealed_count(
        Signal::stored(total),
        is_running,
        Signal::stored(ANSWER_WORD_MS),
        1,
    );
    let shown = Signal::derive(move || shown_count_of(is_streaming.get(), count.get(), total));
    let lit = Signal::derive(move || {
        let chosen = hovered.get().or(pinned.get());
        chosen.or(demo_lit_source.get())
    });
    let hover = Callback::new(move |number: Option<usize>| hovered.set(number));
    let pin = Callback::new(move |number: usize| {
        pinned.update(|current| *current = toggled_pin(*current, number));
    });
    let source_rows = SOURCES
        .iter()
        .map(|source| {
            let first_mark = first_mark_of(&tokens, source);
            let number = source.number;
            view! {
                <SourceRow
                    source=source
                    is_shown=Signal::derive(move || first_mark < shown.get())
                    is_streaming=is_streaming
                    is_lit=Signal::derive(move || lit.get() == Some(number))
                />
            }
        })
        .collect_view();
    let words = tokens
        .into_iter()
        .enumerate()
        .map(|(index, token)| {
            let is_shown = Signal::derive(move || index < shown.get());
            match token {
                AnswerToken::Cite(number) => view! {
                    <CitationMark
                        source=source_of(number)
                        is_shown=is_shown
                        is_streaming=is_streaming
                        is_lit=Signal::derive(move || lit.get() == Some(number))
                        is_pinned=Signal::derive(move || pinned.get() == Some(number))
                        on_hover=hover
                        on_pin=pin
                    />
                }
                .into_any(),
                AnswerToken::Word(text) => {
                    let ink = move || ink_class_of(is_streaming.get(), is_shown.get());
                    let has_caret = move || {
                        let is_last = index + 1 == shown.get();
                        is_running.get() && is_last
                    };
                    // A word outside a stream has no class at all, as in
                    // React, where `class` would still write an empty one.
                    view! {
                        {leading_space_of(index)}
                        <span {..custom_attribute("class", ink)}>
                            {text}
                            <Show when=has_caret>
                                <StreamCaret />
                            </Show>
                        </span>
                    }
                    .into_any()
                }
            }
        })
        .collect_view();
    view! {
        <div class="flex flex-col gap-3">
            <p class="text-sm leading-relaxed">{words}</p>
            <div class="flex flex-col gap-1.5">
                <p class="text-muted-foreground flex items-center gap-2 px-0.5 text-xs">
                    "Sources" <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                </p>
                <ul aria-label="Sources" class="flex flex-col gap-1.5">
                    {source_rows}
                </ul>
            </div>
        </div>
    }
}

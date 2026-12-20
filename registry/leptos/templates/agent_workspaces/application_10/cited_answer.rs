use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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

/// The space before the word at `index`, as a text only when there is one:
/// Leptos writes an empty text as a space on the server.
fn space_before(index: usize) -> Option<&'static str> {
    let space = leading_space_of(index);
    if space.is_empty() {
        return None;
    }
    Some(space)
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
    index: usize,
    shown: Signal<usize>,
    is_streaming: Signal<bool>,
    lit: Signal<Option<usize>>,
    hovered: RwSignal<Option<usize>>,
    pinned: RwSignal<Option<usize>>,
) -> impl IntoView {
    let source = source_of(number);
    let label = format!(
        "Source {}: {}, {}",
        source.number, source.title, source.product
    );
    let is_lit = move || lit.get() == Some(number);
    let is_pressed = move || {
        let is_pinned = pinned.get() == Some(number);
        is_pinned.to_string()
    };
    let classes = move || {
        let is_shown = index < shown.get();
        let ink = ink_class_of(is_streaming.get(), is_shown);
        cn(&[CITE, lit_text_of(is_lit()), ink.unwrap_or_default()])
    };
    let overlay_class = move || cn(&[CITE_OVERLAY, lit_overlay_of(is_lit())]);
    let light = move || hovered.set(Some(number));
    let dim = move || hovered.set(None);
    let pin = move |_| pinned.update(|current| *current = toggled_pin(*current, number));

    view! {
        <button
            type="button"
            aria-pressed=is_pressed
            aria-label=label
            on:pointerenter=move |_| light()
            on:pointerleave=move |_| dim()
            on:focus=move |_| light()
            on:blur=move |_| dim()
            on:click=pin
            class=classes
        >
            <span aria-hidden="true" class=overlay_class></span>
            <span class="relative">{number}</span>
        </button>
    }
}

/// One word of the answer, with the caret after it when it is the last
/// one that arrived. Outside a stream it has no class at all, as in React.
fn word_of(
    index: usize,
    text: String,
    shown: Signal<usize>,
    is_streaming: Signal<bool>,
) -> impl IntoView {
    let ink = move || {
        let is_shown = index < shown.get();
        ink_class_of(is_streaming.get(), is_shown)
    };
    let has_caret = move || {
        let is_last_shown = index + 1 == shown.get();
        is_streaming.get() && is_last_shown
    };
    view! {
        {space_before(index)}
        <span {..custom_attribute("class", ink)}>
            {text} <Show when=has_caret>
                <StreamCaret />
            </Show>
        </span>
    }
}

/// A source under the answer, lit with its marks.
#[component]
fn SourcePill(
    source: &'static Source,
    first_mark: Option<usize>,
    shown: Signal<usize>,
    is_streaming: Signal<bool>,
    lit: Signal<Option<usize>>,
) -> impl IntoView {
    let number = source.number;
    let is_lit = move || lit.get() == Some(number);
    let classes = move || {
        let is_shown = is_mark_shown(first_mark, shown.get());
        let ink = ink_class_of(is_streaming.get(), is_shown);
        cn(&[PILL, ink.unwrap_or_default()])
    };
    let overlay_class = move || cn(&[PILL_OVERLAY, lit_overlay_of(is_lit())]);
    let title_class = move || cn(&[PILL_TITLE, lit_text_of(is_lit())]);

    view! {
        <li class=classes>
            <span aria-hidden="true" class=overlay_class></span>
            <BrandTile brand=source.brand title=source.product class="relative rounded-full" />
            <span class=title_class>{source.title}</span>
            <span class="keycap-3d text-muted-foreground relative inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-full px-1 text-[10px] tabular-nums">
                {number}
            </span>
        </li>
    }
}

/// The answer streams in with its citation marks; pointing at a mark
/// lights its source under the answer. Only the answer draws again while
/// it streams.
#[component]
pub fn CitedAnswer(
    #[prop(into)] is_streaming: Signal<bool>,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] demo_lit_source: Signal<Option<usize>>,
) -> impl IntoView {
    let hovered = RwSignal::new(None::<usize>);
    let pinned = RwSignal::new(None::<usize>);
    let tokens = answer_tokens();
    let total = tokens.len();
    let is_running = Signal::derive(move || is_streaming.get() && is_active.get());
    let count = use_revealed_count(
        Signal::stored(total),
        is_running,
        Signal::stored(ANSWER_WORD_MS),
        1,
    );
    let shown = Signal::derive(move || shown_count_of(is_streaming.get(), count.get(), total));
    let lit = Signal::derive(move || lit_of(hovered.get(), pinned.get(), demo_lit_source.get()));
    let pills = SOURCES.iter().map(|source| {
        let first_mark = first_mark_of(&tokens, source.number);
        view! {
            <SourcePill
                source=source
                first_mark=first_mark
                shown=shown
                is_streaming=is_streaming
                lit=lit
            />
        }
    });
    let pills = pills.collect_view();
    let numbered = tokens.into_iter().enumerate();
    let words = numbered.map(|(index, token)| match token {
        AnswerToken::Cite(number) => view! {
            <CitationMark
                number=number
                index=index
                shown=shown
                is_streaming=is_streaming
                lit=lit
                hovered=hovered
                pinned=pinned
            />
        }
        .into_any(),
        AnswerToken::Word(text) => word_of(index, text, shown, is_streaming).into_any(),
    });
    let words = words.collect_view();

    view! {
        <div class="flex flex-col gap-3">
            <p class="text-sm leading-relaxed">{words}</p>
            <ul aria-label="Sources" class="flex flex-wrap gap-1.5">
                {pills}
            </ul>
        </div>
    }
}

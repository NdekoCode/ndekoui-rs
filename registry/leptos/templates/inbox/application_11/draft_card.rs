use leptos::attr::custom::custom_attribute;
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::BookOpenIcon;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::words::{count_of, leading_space_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::streamed_text::{
    StreamCaret, ink_class_of, shown_count_of, use_revealed_count,
};

use super::data::{ARTICLES, Article, DraftToken, WRITER, draft_tokens};
use super::session::DRAFT_WORD_MS;

const MARK: &str = "keycap-3d text-muted-foreground inline-flex h-4 min-w-4 items-center justify-center rounded-[4px] px-1 text-[10px] leading-none font-medium tabular-nums";

const SOURCE_CHIP: &str = "bg-card dark:bg-foreground/[0.06] flex h-7 max-w-full items-center gap-1.5 rounded-full ps-1.5 pe-2.5 text-xs transition-[opacity,scale] duration-300 ease-(--ease-out-strong)";

/// Each source lands a little after the one before it.
const LANDING_DELAY: [&str; 3] = ["delay-0", "delay-100", "delay-200"];

fn status_of(is_streaming: bool) -> String {
    if is_streaming {
        return "Writing".to_string();
    }
    count_of(ARTICLES.len(), "source", None)
}

/// A source waits out of sight while the draft streams, then settles from a
/// slightly larger size.
fn landing_of(has_landed: bool) -> &'static str {
    if has_landed {
        return "scale-100 opacity-100";
    }
    "invisible scale-[1.04] opacity-0"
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

fn cite_view(
    index: usize,
    article: u32,
    shown: Signal<usize>,
    is_streaming: Signal<bool>,
) -> AnyView {
    let mark_class = move || {
        let is_shown = index < shown.get();
        let ink = ink_class_of(is_streaming.get(), is_shown);
        cn(&[MARK, "ms-1 align-[0.12em]", ink.unwrap_or_default()])
    };
    view! {
        <span class=mark_class>
            <span class="sr-only">"Source "</span>
            {article}
        </span>
    }
    .into_any()
}

fn word_view(
    index: usize,
    text: String,
    shown: Signal<usize>,
    is_streaming: Signal<bool>,
) -> AnyView {
    let ink = move || {
        let is_shown = index < shown.get();
        ink_class_of(is_streaming.get(), is_shown)
    };
    let has_caret = move || {
        let is_last_shown = index + 1 == shown.get();
        is_streaming.get() && is_last_shown
    };
    // A word outside a stream has no class at all, as in ndekoui, where
    // Leptos's `class` would still write an empty one.
    view! {
        {space_before(index)}
        <span {..custom_attribute("class", ink)}>
            {text}
            <Show when=has_caret>
                <StreamCaret />
            </Show>
        </span>
    }
    .into_any()
}

fn token_view(
    index: usize,
    token: DraftToken,
    shown: Signal<usize>,
    is_streaming: Signal<bool>,
) -> AnyView {
    match token {
        DraftToken::Cite(article) => cite_view(index, article, shown, is_streaming),
        DraftToken::Word(text) => word_view(index, text, shown, is_streaming),
    }
}

#[component]
fn SourceChip(
    article: &'static Article,
    order: usize,
    #[prop(into)] has_landed: Signal<bool>,
) -> impl IntoView {
    let chip_class = move || {
        let landing = landing_of(has_landed.get());
        cn(&[SOURCE_CHIP, LANDING_DELAY[order], landing])
    };
    let number_class = cn(&[MARK, "rounded-full"]);

    view! {
        <li class=chip_class>
            <span class=number_class>{article.number}</span>
            <BookOpenIcon class="text-muted-foreground size-3.5 shrink-0" />
            <span class="min-w-0 truncate">{article.title}</span>
        </li>
    }
}

/// Only the draft draws again while it streams.
#[component]
pub fn DraftCard(
    #[prop(into)] is_streaming: Signal<bool>,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] is_insert_pressed: Signal<bool>,
    on_insert: Callback<()>,
    on_edit: Callback<()>,
    on_discard: Callback<()>,
) -> impl IntoView {
    let tokens = draft_tokens();
    let total = tokens.len();
    let is_running = Signal::derive(move || is_streaming.get() && is_active.get());
    let step_ms = Signal::stored(DRAFT_WORD_MS);
    let count = use_revealed_count(Signal::stored(total), is_running, step_ms, 1);
    let shown = Signal::derive(move || shown_count_of(is_streaming.get(), count.get(), total));
    let status = Signal::derive(move || status_of(is_streaming.get()));
    let has_landed = Signal::derive(move || !is_streaming.get());
    let numbered = tokens.into_iter().enumerate();
    let draft = numbered.map(|(index, token)| token_view(index, token, shown, is_streaming));
    let draft = draft.collect_view();
    let chips = ARTICLES.iter().enumerate();
    let chips = chips.map(|(order, article)| {
        view! { <SourceChip article=article order=order has_landed=has_landed /> }
    });
    let chips = chips.collect_view();
    let insert_class = Signal::derive(move || {
        let class = pressed_solid_of(is_insert_pressed.get());
        class.to_string()
    });

    view! {
        <section
            aria-label="Draft from the copilot"
            class="bg-foreground/[0.04] flex flex-col gap-2.5 rounded-lg p-3"
        >
            <header class="flex items-center gap-2">
                <MeshTile seed=WRITER.name color=series_color_of(WRITER.series) />
                <h2 class="min-w-0 flex-1 truncate text-[13px] font-medium">
                    "Draft from the copilot"
                </h2>
                <Swap swap_key=status class="text-muted-foreground text-xs">
                    {status.get_untracked()}
                </Swap>
            </header>
            <p class="text-[13px] leading-relaxed">{draft}</p>
            <ul aria-label="Sources of the draft" class="flex flex-wrap gap-1.5">
                {chips}
            </ul>
            <div class="flex flex-wrap items-center gap-2">
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    attr:aria-label="Insert the draft"
                    disabled=is_streaming
                    on_click=move |_: ev::MouseEvent| on_insert.run(())
                    class=insert_class
                >
                    "Insert"
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    attr:aria-label="Edit the draft"
                    disabled=is_streaming
                    on_click=move |_: ev::MouseEvent| on_edit.run(())
                >
                    "Edit"
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Ghost
                    attr:aria-label="Discard the draft"
                    disabled=is_streaming
                    on_click=move |_: ev::MouseEvent| on_discard.run(())
                    class="text-muted-foreground"
                >
                    "Discard"
                </Button>
            </div>
        </section>
    }
}

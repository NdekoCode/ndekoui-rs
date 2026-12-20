use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowRightIcon, IconProps};
use ndekoui_leptos::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};

use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::recipes::{ControlSize, FOCUS_RING};
use crate::components::ui::animated_size::AnimatedSize;

use super::data::{CATEGORIES, Category, PRODUCT, SAMPLE_NOTE, SUGGESTIONS};
use super::pages::{PageId, page_of};
use super::search::{SearchResult, words_of};
use super::search_field::SearchField;
use super::search_results::SearchResults;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] hover:bg-foreground/[0.02] group flex h-full flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-colors duration-150";

const SUGGESTION: &str = "bg-foreground/[0.05] hover:bg-foreground/[0.08] cursor-pointer rounded-full px-3 py-1 text-xs transition-colors duration-150 active:scale-[0.97]";

fn category_card_of(category: &'static Category, on_open_page: Callback<PageId>) -> impl IntoView {
    let page = page_of(category.page_id);
    let href = format!("#{}", category.page_id.id());
    let class = cn(&[CARD, FOCUS_RING]);
    let props = IconProps::builder().class("size-4").build();
    let icon = category.icon;
    let glyph = icon(props);
    let open = move |event: MouseEvent| {
        event.prevent_default();
        on_open_page.run(category.page_id);
    };
    view! {
        <li>
            <a href=href on:click=open class=class>
                <span class="flex items-center gap-2.5">
                    <span class="keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md">
                        {glyph}
                    </span>
                    <span class="text-sm font-medium">{category.title}</span>
                </span>
                <span class="text-muted-foreground text-[13px] leading-5 text-pretty">
                    {category.text}
                </span>
                <span class="text-primary-ink mt-auto flex items-center gap-1.5 text-xs font-medium">
                    {page.title}
                    <ArrowRightIcon class="size-3.5 transition-transform duration-150 group-hover:translate-x-0.5" />
                </span>
            </a>
        </li>
    }
}

fn suggestion_of(suggestion: &'static str, on_pick: Callback<String>) -> impl IntoView {
    let class = cn(&[SUGGESTION, FOCUS_RING]);
    let pick = move |_: MouseEvent| on_pick.run(suggestion.to_string());
    view! {
        <button type="button" on:click=pick class=class>
            {suggestion}
        </button>
    }
}

/// Searches to start from, a press away.
#[component]
fn Suggestions(on_pick: Callback<String>) -> impl IntoView {
    let buttons = SUGGESTIONS
        .iter()
        .map(|&suggestion| suggestion_of(suggestion, on_pick));
    let buttons = buttons.collect_view();
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <span class="text-muted-foreground text-xs">"Try"</span>
            {buttons}
        </div>
    }
}

/// The query the results show: the typed one while it searches, else the last one that did, so
/// leaving results fade out as they were, as React keeps a leaving child's last props.
fn kept_query_of(typed: String, previous: Option<&String>) -> String {
    let words = words_of(&typed);
    let is_searching = !words.is_empty();
    if is_searching {
        return typed;
    }
    let Some(previous) = previous else {
        return typed;
    };
    previous.clone()
}

fn swapped_of(
    is_searching: bool,
    query: Signal<String>,
    pressed: Signal<Option<&'static str>>,
    on_search: Callback<String>,
    on_open_result: Callback<SearchResult>,
) -> AnyView {
    if is_searching {
        let clear = Callback::new(move |()| on_search.run(String::new()));
        let kept = Memo::new(move |previous: Option<&String>| {
            let typed = query.get();
            kept_query_of(typed, previous)
        });
        return view! {
            <SearchResults query=kept pressed=pressed on_open=on_open_result on_clear=clear />
        }
        .into_any();
    }
    view! { <Suggestions on_pick=on_search /> }.into_any()
}

/// The suggestions, or the results once a word is typed: one fades out before the other fades in.
#[component]
fn SearchSwap(
    is_searching: bool,
    presence: PresenceRow,
    query: Signal<String>,
    pressed: Signal<Option<&'static str>>,
    on_search: Callback<String>,
    on_open_result: Callback<SearchResult>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let content = swapped_of(is_searching, query, pressed, on_search, on_open_result);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {content}
        </div>
    }
}

/// The docs home: a search over every page, searches to start from, and a card for each part of
/// the docs.
#[component]
pub fn HomePage(
    search_id: String,
    #[prop(into)] query: Signal<String>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_search: Callback<String>,
    on_enter: Callback<()>,
    on_open_result: Callback<SearchResult>,
    on_open_page: Callback<PageId>,
) -> impl IntoView {
    let is_searching = Memo::new(move |_| {
        let words = query.with(|query| words_of(query));
        !words.is_empty()
    });
    let shown = Signal::derive(move || vec![is_searching.get()]);
    let swap = use_presence_list(shown, |row: &bool| *row, PresenceMode::Wait);
    let cards = CATEGORIES
        .iter()
        .map(|category| category_card_of(category, on_open_page));
    let cards = cards.collect_view();
    view! {
        <div class="mx-auto flex w-full max-w-4xl flex-col gap-10 px-4 py-12 @2xl:px-8 @2xl:py-16">
            <div class="flex flex-col items-center gap-3 text-center">
                <h1 class="text-3xl font-semibold text-balance @2xl:text-4xl">{PRODUCT.title}</h1>
                <p class="text-muted-foreground max-w-md text-base text-pretty">{PRODUCT.lead}</p>
            </div>
            <div class="mx-auto flex w-full max-w-xl flex-col gap-3">
                <SearchField
                    id=search_id
                    value=query
                    label="Search the docs"
                    placeholder="Search every page"
                    size=ControlSize::Lg
                    on_change=on_search
                    on_enter=on_enter
                />
                <AnimatedSize>
                    <For each=move || swap.rows() key=|row| row.key let:row>
                        <SearchSwap
                            is_searching=row.item
                            presence=row.presence
                            query=query
                            pressed=pressed
                            on_search=on_search
                            on_open_result=on_open_result
                        />
                    </For>
                </AnimatedSize>
            </div>
            <ul class="grid gap-3 @2xl:grid-cols-3">{cards}</ul>
            <p class="text-muted-foreground text-center text-xs">{SAMPLE_NOTE}</p>
        </div>
    }
}

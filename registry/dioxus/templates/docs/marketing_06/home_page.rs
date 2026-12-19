use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowRightIcon, IconProps};
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};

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

fn category_card_of(category: &'static Category, on_open_page: EventHandler<PageId>) -> Element {
    let page = page_of(category.page_id);
    let href = format!("#{}", category.page_id.id());
    let class = cn(&[CARD, FOCUS_RING]);
    let props = IconProps {
        class: Some("size-4".to_string()),
        ..IconProps::default()
    };
    let icon = category.icon;
    let open = move |event: MouseEvent| {
        event.prevent_default();
        on_open_page.call(category.page_id);
    };
    rsx! {
        li { key: "{category.title}",
            a { href, onclick: open, class,
                span { class: "flex items-center gap-2.5",
                    span { class: "keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md",
                        {icon(props)}
                    }
                    span { class: "text-sm font-medium", "{category.title}" }
                }
                span { class: "text-muted-foreground text-[13px] leading-5 text-pretty",
                    "{category.text}"
                }
                span { class: "text-primary-ink mt-auto flex items-center gap-1.5 text-xs font-medium",
                    "{page.title}"
                    ArrowRightIcon { class: "size-3.5 transition-transform duration-150 group-hover:translate-x-0.5" }
                }
            }
        }
    }
}

fn suggestion_of(suggestion: &'static str, on_pick: EventHandler<String>) -> Element {
    let class = cn(&[SUGGESTION, FOCUS_RING]);
    let pick = move |_: MouseEvent| on_pick.call(suggestion.to_string());
    rsx! {
        button {
            key: "{suggestion}",
            r#type: "button",
            onclick: pick,
            class,
            "{suggestion}"
        }
    }
}

/// Searches to start from, a press away.
#[component]
fn Suggestions(on_pick: EventHandler<String>) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            span { class: "text-muted-foreground text-xs", "Try" }
            for &suggestion in SUGGESTIONS.iter() {
                {suggestion_of(suggestion, on_pick)}
            }
        }
    }
}

/// The suggestions, or the results once a word is typed: one fades out before the other fades in.
#[component]
fn SearchSwap(
    is_searching: bool,
    presence: PresenceRow,
    query: String,
    pressed: Option<&'static str>,
    on_search: EventHandler<String>,
    on_open_result: EventHandler<SearchResult>,
) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_searching {
                SearchResults {
                    query,
                    pressed,
                    on_open: on_open_result,
                    on_clear: move |()| on_search.call(String::new()),
                }
            }
            if !is_searching {
                Suggestions { on_pick: on_search }
            }
        }
    }
}

/// The docs home: a search over every page, searches to start from, and a card for each part of
/// the docs.
#[component]
pub fn HomePage(
    search_id: String,
    query: String,
    pressed: Option<&'static str>,
    on_search: EventHandler<String>,
    on_enter: EventHandler<()>,
    on_open_result: EventHandler<SearchResult>,
    on_open_page: EventHandler<PageId>,
) -> Element {
    let words = words_of(&query);
    let is_searching = !words.is_empty();
    // The row carries the query, so leaving results keep the last one, as React keeps a leaving
    // child's last props.
    let shown = (is_searching, query.clone());
    let swap = use_presence_list(&[shown], |row: &(bool, String)| row.0, PresenceMode::Wait);
    let rows = swap.rows();
    rsx! {
        div { class: "mx-auto flex w-full max-w-4xl flex-col gap-10 px-4 py-12 @2xl:px-8 @2xl:py-16",
            div { class: "flex flex-col items-center gap-3 text-center",
                h1 { class: "text-3xl font-semibold text-balance @2xl:text-4xl", "{PRODUCT.title}" }
                p { class: "text-muted-foreground max-w-md text-base text-pretty",
                    "{PRODUCT.lead}"
                }
            }
            div { class: "mx-auto flex w-full max-w-xl flex-col gap-3",
                SearchField {
                    id: search_id,
                    value: query.clone(),
                    label: "Search the docs",
                    placeholder: "Search every page",
                    size: ControlSize::Lg,
                    on_change: on_search,
                    on_enter,
                }
                AnimatedSize {
                    for row in rows {
                        SearchSwap {
                            key: "{row.key}",
                            is_searching: row.item.0,
                            presence: row.presence,
                            query: row.item.1.clone(),
                            pressed,
                            on_search,
                            on_open_result,
                        }
                    }
                }
            }
            ul { class: "grid gap-3 @2xl:grid-cols-3",
                for category in CATEGORIES.iter() {
                    {category_card_of(category, on_open_page)}
                }
            }
            p { class: "text-muted-foreground text-center text-xs", "{SAMPLE_NOTE}" }
        }
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::recipes::FOCUS_RING;

use super::pages::{DocPage, PAGES, PageId};
use super::search::{SearchResult, words_of};
use super::search_field::SearchField;
use super::search_results::SearchResults;

const LINK: &str = "text-muted-foreground hover:bg-foreground/[0.04] hover:text-foreground block rounded-md px-2 py-1.5 text-[13px] transition-colors duration-100";

const CURRENT_LINK: &str = "bg-foreground/[0.06] text-foreground";

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

fn current_look_of(is_current: bool) -> &'static str {
    if is_current {
        return CURRENT_LINK;
    }
    ""
}

fn page_link_of(
    page: &'static DocPage,
    page_id: PageId,
    on_open_page: EventHandler<PageId>,
) -> Element {
    let is_current = page.id == page_id;
    let current_look = current_look_of(is_current);
    let class = cn(&[LINK, current_look, FOCUS_RING]);
    let href = format!("#{}", page.id.id());
    let open = move |event: MouseEvent| {
        event.prevent_default();
        on_open_page.call(page.id);
    };
    rsx! {
        section { key: "{href}", class: "flex flex-col gap-1",
            h3 { class: "text-muted-foreground px-2 text-xs font-medium", "{page.category}" }
            a {
                href: href.clone(),
                aria_current: current_of(is_current),
                onclick: open,
                class,
                "{page.title}"
            }
        }
    }
}

/// The pages of the docs by category, with a search over every page and section that takes their
/// place while words are typed.
#[component]
pub fn DocsNav(
    search_id: String,
    query: String,
    page_id: PageId,
    pressed: Option<&'static str>,
    on_search: EventHandler<String>,
    on_enter: EventHandler<()>,
    on_open_result: EventHandler<SearchResult>,
    on_open_page: EventHandler<PageId>,
) -> Element {
    let words = words_of(&query);
    let is_searching = !words.is_empty();
    rsx! {
        nav { aria_label: "Documentation", class: "flex flex-col gap-5",
            SearchField {
                id: search_id,
                value: query.clone(),
                label: "Search the docs",
                placeholder: "Search the docs",
                on_change: on_search,
                on_enter,
            }
            if is_searching {
                SearchResults {
                    query: query.clone(),
                    pressed,
                    on_open: on_open_result,
                    on_clear: move |()| on_search.call(String::new()),
                }
            }
            if !is_searching {
                for page in PAGES.iter() {
                    {page_link_of(page, page_id, on_open_page)}
                }
            }
        }
    }
}

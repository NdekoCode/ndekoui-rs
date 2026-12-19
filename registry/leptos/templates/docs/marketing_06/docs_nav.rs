use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    page_id: Signal<Option<PageId>>,
    on_open_page: Callback<PageId>,
) -> impl IntoView {
    let is_current = Signal::derive(move || page_id.get() == Some(page.id));
    let class = move || {
        let current_look = current_look_of(is_current.get());
        cn(&[LINK, current_look, FOCUS_RING])
    };
    let href = format!("#{}", page.id.id());
    let open = move |event: MouseEvent| {
        event.prevent_default();
        on_open_page.run(page.id);
    };
    view! {
        <section class="flex flex-col gap-1">
            <h3 class="text-muted-foreground px-2 text-xs font-medium">{page.category}</h3>
            <a
                href=href
                aria-current=move || current_of(is_current.get())
                on:click=open
                class=class
            >
                {page.title}
            </a>
        </section>
    }
}

/// The pages of the docs by category, with a search over every page and section that takes their
/// place while words are typed.
#[component]
pub fn DocsNav(
    search_id: String,
    #[prop(into)] query: Signal<String>,
    /// The page on screen, none while the docs home is.
    #[prop(into)]
    page_id: Signal<Option<PageId>>,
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
    let clear = Callback::new(move |()| on_search.run(String::new()));
    let page_links = move || {
        let links = PAGES
            .iter()
            .map(|page| page_link_of(page, page_id, on_open_page));
        links.collect_view()
    };
    view! {
        <nav aria-label="Documentation" class="flex flex-col gap-5">
            <SearchField
                id=search_id
                value=query
                label="Search the docs"
                placeholder="Search the docs"
                on_change=on_search
                on_enter=on_enter
            />
            <Show when=move || is_searching.get() fallback=page_links>
                <SearchResults query=query pressed=pressed on_open=on_open_result on_clear=clear />
            </Show>
        </nav>
    }
}

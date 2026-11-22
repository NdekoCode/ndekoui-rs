//! The pagination's demo, as `app/kit/_demos/navigation-live.tsx` draws it
//! in ndekoui.

use leptos::ev;
use leptos::prelude::*;

use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
    PaginationNext, PaginationPrevious,
};

const FIRST_PAGE: i64 = 1;
const INITIAL_PAGE: i64 = 4;
const TOTAL_PAGES: i64 = 12;
const PAGES_TO_DISPLAY: i64 = 5;

/// `page`, kept between the first and the last page.
fn clamp_page(page: i64) -> i64 {
    let at_least_first = page.max(FIRST_PAGE);
    at_least_first.min(TOTAL_PAGES)
}

fn href_of(page: i64) -> String {
    format!("#/page/{page}")
}

/// Twelve pages, five shown at once around the current one.
#[component]
pub fn PaginationDemo() -> impl IntoView {
    let current_page = RwSignal::new(INITIAL_PAGE);
    let window = use_pagination(current_page, TOTAL_PAGES, PAGES_TO_DISPLAY);
    let previous_href = Signal::derive(move || {
        let previous_page = current_page.get() - 1;
        href_of(previous_page)
    });
    let next_href = Signal::derive(move || {
        let next_page = current_page.get() + 1;
        href_of(next_page)
    });
    let is_first_page = Signal::derive(move || current_page.get() == FIRST_PAGE);
    let is_last_page = Signal::derive(move || current_page.get() == TOTAL_PAGES);

    let go_to_page = move |event: ev::MouseEvent, page: i64| {
        event.prevent_default();
        let target = clamp_page(page);
        current_page.set(target);
    };
    let go_to_previous = Callback::new(move |event: ev::MouseEvent| {
        let page = current_page.get_untracked() - 1;
        go_to_page(event, page);
    });
    let go_to_next = Callback::new(move |event: ev::MouseEvent| {
        let page = current_page.get_untracked() + 1;
        go_to_page(event, page);
    });
    let show_left_ellipsis = move || window.get().show_left_ellipsis;
    let show_right_ellipsis = move || window.get().show_right_ellipsis;
    let pages = move || window.get().pages;

    view! {
        <Pagination>
            <PaginationContent class="flex-wrap justify-center">
                <PaginationItem>
                    <PaginationPrevious
                        href=previous_href
                        is_disabled=is_first_page
                        on_click=go_to_previous
                    />
                </PaginationItem>
                <Show when=show_left_ellipsis>
                    <PaginationItem>
                        <PaginationEllipsis />
                    </PaginationItem>
                </Show>
                <For each=pages key=|page| *page let:page>
                    <PaginationItem>
                        <PaginationLink
                            href=href_of(page)
                            is_active=Signal::derive(move || current_page.get() == page)
                            on_click=Callback::new(move |event| go_to_page(event, page))
                        >
                            {page}
                        </PaginationLink>
                    </PaginationItem>
                </For>
                <Show when=show_right_ellipsis>
                    <PaginationItem>
                        <PaginationEllipsis />
                    </PaginationItem>
                </Show>
                <PaginationItem>
                    <PaginationNext
                        href=next_href
                        is_disabled=is_last_page
                        on_click=go_to_next
                    />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

pub fn render() -> AnyView {
    view! { <PaginationDemo /> }.into_any()
}

use leptos::prelude::*;

use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationNext, PaginationPrevious,
};

const FIRST_PAGE: i32 = 1;

const TOTAL_PAGES: i32 = 10;

fn clamp_page(page: i32) -> i32 {
    let at_least_first = FIRST_PAGE.max(page);
    TOTAL_PAGES.min(at_least_first)
}

fn href_of(page: i32) -> String {
    format!("#/page/{page}")
}

/// Two ghost pills at both ends that step through the pages.
#[component]
pub fn Pagination01() -> impl IntoView {
    let current_page = RwSignal::new(FIRST_PAGE);
    let previous_page = move || current_page.get() - 1;
    let next_page = move || current_page.get() + 1;
    let is_first_page = move || current_page.get() == FIRST_PAGE;
    let is_last_page = move || current_page.get() == TOTAL_PAGES;
    let href = Signal::derive(move || href_of(previous_page()));
    let is_disabled = Signal::derive(is_first_page);
    let href_2 = Signal::derive(move || href_of(next_page()));
    let is_disabled_2 = Signal::derive(is_last_page);
    let go_to_page = move |event: leptos::ev::MouseEvent, page: i32| {
        event.prevent_default();
        let target = clamp_page(page);
        current_page.set(target);
    };
    view! {
        <Pagination>
            <PaginationContent class="w-full justify-between gap-3">
                <PaginationItem>
                    <PaginationPrevious
                        href=href
                        is_disabled=is_disabled
                        on_click=move |event: leptos::ev::MouseEvent| go_to_page(event, previous_page())
                        class="rounded-full"
                    />
                </PaginationItem>
                <PaginationItem>
                    <PaginationNext
                        href=href_2
                        is_disabled=is_disabled_2
                        on_click=move |event: leptos::ev::MouseEvent| go_to_page(event, next_page())
                        class="rounded-full"
                    />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

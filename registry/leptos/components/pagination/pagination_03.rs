use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationLink,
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

/// The current page and the total sit between two arrows at both ends.
#[component]
pub fn Pagination03() -> impl IntoView {
    let page = RwSignal::new(FIRST_PAGE);
    let previous_page = move || page.get() - 1;
    let next_page = move || page.get() + 1;
    let is_first_page = move || page.get() == FIRST_PAGE;
    let is_last_page = move || page.get() == TOTAL_PAGES;
    let href = Signal::derive(move || href_of(previous_page()));
    let is_disabled = Signal::derive(is_first_page);
    let page_value = Signal::derive(move || f64::from(page.get()));
    let href_2 = Signal::derive(move || href_of(next_page()));
    let is_disabled_2 = Signal::derive(is_last_page);
    let go_to_page = move |event: leptos::ev::MouseEvent, target: i32| {
        event.prevent_default();
        let next_current = clamp_page(target);
        page.set(next_current);
    };
    view! {
        <Pagination>
            <PaginationContent class="w-full justify-between">
                <PaginationItem>
                    <PaginationLink
                        href=href
                        aria_label="Go to previous page"
                        is_disabled=is_disabled
                        on_click=move |event: leptos::ev::MouseEvent| go_to_page(event, previous_page())
                        class="rounded-full"
                    >
                        <ChevronLeftIcon />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <p class="text-muted-foreground text-[13px] tabular-nums" aria-live="polite">
                        <span class="sr-only">
                            "Page "
                            {move || page.get()}
                            " of "
                            {TOTAL_PAGES}
                        </span>
                        <span class="inline-flex items-baseline" aria-hidden="true">
                            "Page "
                            <MotionNumber value=page_value class="text-foreground" />
                            " of "
                            <span class="text-foreground">{TOTAL_PAGES}</span>
                        </span>
                    </p>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink
                        href=href_2
                        aria_label="Go to next page"
                        is_disabled=is_disabled_2
                        on_click=move |event: leptos::ev::MouseEvent| go_to_page(event, next_page())
                        class="rounded-full"
                    >
                        <ChevronRightIcon />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

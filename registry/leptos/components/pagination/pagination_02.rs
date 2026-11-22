use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowLeftIcon, ArrowRightIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};

const FIRST_PAGE: i32 = 1;

const TOTAL_PAGES: i32 = 10;

/// Ghost pills whose arrow leans towards the page they open.
#[component]
pub fn Pagination02() -> impl IntoView {
    let current_page = RwSignal::new(FIRST_PAGE);
    let is_first_page = move || current_page.get() == FIRST_PAGE;
    let is_last_page = move || current_page.get() == TOTAL_PAGES;
    let disabled = Signal::derive(is_first_page);
    let disabled_2 = Signal::derive(is_last_page);
    let go_to_previous_page = move |_| {
        current_page.update(|current| {
            let previous_page = *current - 1;
            *current = FIRST_PAGE.max(previous_page);
        });
    };
    let go_to_next_page = move |_| {
        current_page.update(|current| {
            let next_page = *current + 1;
            *current = TOTAL_PAGES.min(next_page);
        });
    };
    view! {
        <Pagination>
            <PaginationContent class="w-full justify-between gap-3">
                <PaginationItem>
                    <Button
                        variant=ButtonVariant::Ghost
                        class="rounded-full ps-2.5"
                        disabled=disabled
                        on_click=go_to_previous_page
                    >
                        <ArrowLeftIcon
                            class="opacity-60 transition-transform duration-150 group-hover/button:-translate-x-0.5"
                        />
                        "Previous"
                    </Button>
                </PaginationItem>
                <PaginationItem>
                    <Button
                        variant=ButtonVariant::Ghost
                        class="rounded-full pe-2.5"
                        disabled=disabled_2
                        on_click=go_to_next_page
                    >
                        "Next"
                        <ArrowRightIcon
                            class="opacity-60 transition-transform duration-150 group-hover/button:translate-x-0.5"
                        />
                    </Button>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

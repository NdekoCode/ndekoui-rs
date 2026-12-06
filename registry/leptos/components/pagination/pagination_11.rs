use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon};

use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationLink,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const FIRST_PAGE: i32 = 1;

const TOTAL_PAGES: i32 = 10;

struct PageOption {
    value: i32,
    label: &'static str,
}

const PAGE_OPTIONS: [PageOption; 10] = [
    PageOption {
        value: 1,
        label: "Page 1",
    },
    PageOption {
        value: 2,
        label: "Page 2",
    },
    PageOption {
        value: 3,
        label: "Page 3",
    },
    PageOption {
        value: 4,
        label: "Page 4",
    },
    PageOption {
        value: 5,
        label: "Page 5",
    },
    PageOption {
        value: 6,
        label: "Page 6",
    },
    PageOption {
        value: 7,
        label: "Page 7",
    },
    PageOption {
        value: 8,
        label: "Page 8",
    },
    PageOption {
        value: 9,
        label: "Page 9",
    },
    PageOption {
        value: 10,
        label: "Page 10",
    },
];

fn clamp_page(page: i32) -> i32 {
    let at_least_first = FIRST_PAGE.max(page);
    TOTAL_PAGES.min(at_least_first)
}

fn href_of(page: i32) -> String {
    format!("#/page/{page}")
}

/// The label the trigger shows for one row's value.
fn page_option_item_label(row: &PageOption) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

/// The labels the trigger shows for the values of `PAGE_OPTIONS`.
fn page_options_item_labels() -> Vec<ItemLabel> {
    PAGE_OPTIONS.iter().map(page_option_item_label).collect()
}

fn option_of(option: &'static PageOption) -> impl IntoView + use<> {
    let value = option.value.to_string();
    let text = option.label;
    view! { <SelectItem value=value class="tabular-nums">{text}</SelectItem> }
}

/// A select of every page between the arrows.
#[component]
pub fn Pagination11() -> impl IntoView {
    let current_page = RwSignal::new(FIRST_PAGE);
    let previous_page = move || current_page.get() - 1;
    let next_page = move || current_page.get() + 1;
    let is_first_page = move || current_page.get() == FIRST_PAGE;
    let is_last_page = move || current_page.get() == TOTAL_PAGES;
    let page_options = move || {
        let page_options = PAGE_OPTIONS.iter().map(option_of);
        page_options.collect_view()
    };
    let href = href_of(FIRST_PAGE);
    let is_disabled = Signal::derive(is_first_page);
    let href_2 = Signal::derive(move || href_of(previous_page()));
    let is_disabled_2 = Signal::derive(is_first_page);
    let items = page_options_item_labels();
    let value = Signal::derive(move || Some(current_page.get().to_string()));
    let href_3 = Signal::derive(move || href_of(next_page()));
    let is_disabled_3 = Signal::derive(is_last_page);
    let href_4 = href_of(TOTAL_PAGES);
    let is_disabled_4 = Signal::derive(is_last_page);
    let show_page = move |page: i32| {
        let target = clamp_page(page);
        current_page.set(target);
    };
    let go_to_page = move |event: leptos::ev::MouseEvent, page: i32| {
        event.prevent_default();
        show_page(page);
    };
    let select_page = move |page: i32| show_page(page);
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationLink
                        href=href
                        aria_label="Go to first page"
                        is_disabled=is_disabled
                        on_click=move |event: leptos::ev::MouseEvent| go_to_page(event, FIRST_PAGE)
                        class="rounded-full"
                    >
                        <ChevronFirstIcon />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink
                        href=href_2
                        aria_label="Go to previous page"
                        is_disabled=is_disabled_2
                        on_click=move |event: leptos::ev::MouseEvent| go_to_page(event, previous_page())
                        class="rounded-full"
                    >
                        <ChevronLeftIcon />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <Select
                        items=items
                        value=value
                        on_value_change={move |value: Option<String>| { let Some(value) = value else { return; }; if let Ok(page) = value.parse::<i32>() { select_page(page) } }}
                    >
                        <SelectTrigger
                            attr:aria-label="Select page"
                            class="w-fit whitespace-nowrap tabular-nums"
                        >
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>{page_options}</SelectContent>
                    </Select>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink
                        href=href_3
                        aria_label="Go to next page"
                        is_disabled=is_disabled_3
                        on_click=move |event: leptos::ev::MouseEvent| go_to_page(event, next_page())
                        class="rounded-full"
                    >
                        <ChevronRightIcon />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink
                        href=href_4
                        aria_label="Go to last page"
                        is_disabled=is_disabled_4
                        on_click=move |event: leptos::ev::MouseEvent| go_to_page(event, TOTAL_PAGES)
                        class="rounded-full"
                    >
                        <ChevronLastIcon />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

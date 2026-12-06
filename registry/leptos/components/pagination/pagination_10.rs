use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_leptos::use_id;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::label::Label;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationLink,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const FIRST_PAGE: i32 = 1;

const TOTAL_ROWS: i32 = 100;

struct RowsPerPageEntry {
    value: i32,
    label: &'static str,
}

const ROWS_PER_PAGE: [RowsPerPageEntry; 4] = [
    RowsPerPageEntry {
        value: 10,
        label: "10",
    },
    RowsPerPageEntry {
        value: 25,
        label: "25",
    },
    RowsPerPageEntry {
        value: 50,
        label: "50",
    },
    RowsPerPageEntry {
        value: 100,
        label: "100",
    },
];

fn href_of(page: i32) -> String {
    format!("#/page/{page}")
}

fn range_of(page: i32, rows_per_page: i32) -> Range {
    let pages_before = page - 1;
    let rows_before = pages_before * rows_per_page;
    let first_row = rows_before + 1;
    let last_row_of_page = page * rows_per_page;
    let last_row = TOTAL_ROWS.min(last_row_of_page);
    Range {
        first_row,
        last_row,
    }
}

#[derive(Clone, Copy)]
struct Range {
    first_row: i32,
    last_row: i32,
}

/// The label the trigger shows for one row's value.
fn rows_per_page_entry_item_label(row: &RowsPerPageEntry) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

/// The labels the trigger shows for the values of `ROWS_PER_PAGE`.
fn rows_per_page_item_labels() -> Vec<ItemLabel> {
    ROWS_PER_PAGE
        .iter()
        .map(rows_per_page_entry_item_label)
        .collect()
}

fn option_of(option: &'static RowsPerPageEntry) -> impl IntoView + use<> {
    let value = option.value.to_string();
    let text = option.label;
    view! { <SelectItem value=value>{text}</SelectItem> }
}

/// Rows per page, the visible row range and arrows to the first and last page.
#[component]
pub fn Pagination10() -> impl IntoView {
    let rows_per_page = RwSignal::new(25);
    let page = RwSignal::new(FIRST_PAGE);
    let id = use_id();
    let total_pages = move || (f64::from(TOTAL_ROWS) / f64::from(rows_per_page.get())).ceil();
    let range = move || range_of(page.get(), rows_per_page.get());
    let range_label = move || format!("{}-{}", range().first_row, range().last_row);
    let previous_page = move || page.get() - 1;
    let next_page = move || page.get() + 1;
    let is_first_page = move || page.get() == FIRST_PAGE;
    let is_last_page = move || f64::from(page.get()) == total_pages();
    let rows_per_page_2 = move || {
        let rows_per_page_2 = ROWS_PER_PAGE.iter().map(option_of);
        rows_per_page_2.collect_view()
    };
    let items = rows_per_page_item_labels();
    let value = Signal::derive(move || Some(rows_per_page.get().to_string()));
    let number_value = Signal::derive(move || f64::from(range().first_row));
    let number_value_2 = Signal::derive(move || f64::from(range().last_row));
    let href = href_of(FIRST_PAGE);
    let is_disabled = Signal::derive(is_first_page);
    let href_2 = Signal::derive(move || href_of(previous_page()));
    let is_disabled_2 = Signal::derive(is_first_page);
    let href_3 = Signal::derive(move || href_of(next_page()));
    let is_disabled_3 = Signal::derive(is_last_page);
    let href_4 = Signal::derive(move || href_of(total_pages() as i32));
    let is_disabled_4 = Signal::derive(is_last_page);
    let show_page = move |target: i32| {
        let at_least_first = FIRST_PAGE.max(target);
        let next_current = (total_pages() as i32).min(at_least_first);
        page.set(next_current);
    };
    let go_to_page = move |event: leptos::ev::MouseEvent, target: i32| {
        event.prevent_default();
        show_page(target);
    };
    let change_rows_per_page = move |rows: i32| {
        rows_per_page.set(rows);
        show_page(FIRST_PAGE);
    };
    view! {
        <div class="flex flex-wrap items-center justify-between gap-x-8 gap-y-3">
            <div class="flex items-center gap-3">
                <Label attr:r#for=id.clone() class="whitespace-nowrap">"Rows per page"</Label>
                <Select
                    items=items
                    value=value
                    on_value_change={move |value: Option<String>| { let Some(value) = value else { return; }; if let Ok(rows) = value.parse::<i32>() { change_rows_per_page(rows) } }}
                >
                    <SelectTrigger id=id.clone() class="w-fit whitespace-nowrap">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>{rows_per_page_2}</SelectContent>
                </Select>
            </div>
            <p
                class="text-muted-foreground flex grow justify-end text-[13px] whitespace-nowrap tabular-nums"
                aria-live="polite"
            >
                <span class="sr-only">"Rows " {range_label} " of " {TOTAL_ROWS}</span>
                <span class="inline-flex items-baseline" aria-hidden="true">
                    <span class="text-foreground inline-flex items-baseline">
                        <MotionNumber value=number_value />
                        "-"
                        <MotionNumber value=number_value_2 />
                    </span>
                    " of "
                    <span class="text-foreground">{TOTAL_ROWS}</span>
                </span>
            </p>
            <Pagination class="mx-0 w-auto">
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
                            on_click=move |event: leptos::ev::MouseEvent| go_to_page(event, total_pages() as i32)
                            class="rounded-full"
                        >
                            <ChevronLastIcon />
                        </PaginationLink>
                    </PaginationItem>
                </PaginationContent>
            </Pagination>
        </div>
    }
}

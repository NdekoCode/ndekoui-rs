use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronFirstIcon, ChevronLastIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_leptos::use_id;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::parts::account_table::AccountsTable;
use super::parts::accounts::{
    AccountColumn, INITIAL_SORTING, all_accounts, next_sorting, page_count_of, page_of, range_of,
    resized_page_index, sorted_accounts,
};

const FIRST_PAGE_SIZE: usize = 5;

struct PageSize {
    value: usize,
    label: &'static str,
}

const PAGE_SIZES: [PageSize; 4] = [
    PageSize {
        value: 5,
        label: "5",
    },
    PageSize {
        value: 10,
        label: "10",
    },
    PageSize {
        value: 25,
        label: "25",
    },
    PageSize {
        value: 50,
        label: "50",
    },
];

/// The label the trigger shows for one row's value.
fn page_size_item_label(row: &PageSize) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

/// The labels the trigger shows for the values of `PAGE_SIZES`.
fn page_sizes_item_labels() -> Vec<ItemLabel> {
    PAGE_SIZES.iter().map(page_size_item_label).collect()
}

fn page_size_of(size: &'static PageSize) -> impl IntoView {
    let value = size.value.to_string();
    let text = size.label;
    view! { <SelectItem value=value>{text}</SelectItem> }
}

/// Accounts read a page at a time: sortable columns, a rows per page
/// select, the rows on show and arrows to the first, previous, next and
/// last page.
#[component]
pub fn Table18() -> impl IntoView {
    let page_size_id = use_id();
    let sorting = RwSignal::new(INITIAL_SORTING);
    let page_index = RwSignal::new(0_usize);
    let page_size = RwSignal::new(FIRST_PAGE_SIZE);
    let selected: RwSignal<Vec<&'static str>> = RwSignal::new(Vec::new());
    let accounts = all_accounts();
    let row_count = accounts.len();
    let sorted = Memo::new(move |_| sorted_accounts(&accounts, sorting.get()));
    let page = Memo::new(move |_| {
        let index = page_index.get();
        let size = page_size.get();
        sorted.with(|rows| page_of(rows, index, size))
    });
    let page_count = move || page_count_of(row_count, page_size.get());
    let range = move || range_of(page_index.get(), page_size.get(), row_count);
    let cannot_go_back = Signal::derive(move || page_index.get() == 0);
    let cannot_go_forward = Signal::derive(move || {
        let next_index = page_index.get() + 1;
        next_index >= page_count()
    });
    let range_label = move || {
        let shown = range();
        format!(
            "Showing rows {} to {} of {row_count}",
            shown.first_row, shown.last_row
        )
    };
    let first_value = Signal::derive(move || range().first_row as f64);
    let last_value = Signal::derive(move || range().last_row as f64);
    // A new sorting goes back to the first page.
    let sort = move |column: AccountColumn| {
        sorting.update(|current| *current = next_sorting(*current, column));
        page_index.set(0);
    };
    // A new page size keeps the top row of the page in view.
    let change_page_size = move |value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        let Ok(size) = value.parse::<usize>() else {
            return;
        };
        let size = size.max(1);
        let index = page_index.get_untracked();
        let old_size = page_size.get_untracked();
        page_index.set(resized_page_index(index, old_size, size));
        page_size.set(size);
    };
    let go_to_first = move |_| page_index.set(0);
    let go_back = move |_| page_index.update(|index| *index = index.saturating_sub(1));
    let go_forward = move |_| page_index.update(|index| *index += 1);
    let go_to_last = move |_| {
        let last_index = page_count().saturating_sub(1);
        page_index.set(last_index);
    };
    let page_sizes = move || {
        let page_sizes = PAGE_SIZES.iter().map(page_size_of);
        page_sizes.collect_view()
    };
    let items = page_sizes_item_labels();
    let size_value = Signal::derive(move || Some(page_size.get().to_string()));
    view! {
        <div class="flex w-full flex-col gap-4">
            <AccountsTable sorting=sorting on_sort=sort page=page selected=selected />
            <div class="flex flex-wrap items-center justify-between gap-x-8 gap-y-3">
                <div class="flex items-center gap-3">
                    <Label attr:r#for=page_size_id.clone() class="max-sm:sr-only">
                        "Rows per page"
                    </Label>
                    <Select items=items value=size_value on_value_change=change_page_size>
                        <SelectTrigger id=page_size_id class="w-fit tabular-nums">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>{page_sizes}</SelectContent>
                    </Select>
                </div>
                <p
                    aria-live="polite"
                    class="text-muted-foreground flex grow justify-end text-[13px] whitespace-nowrap tabular-nums"
                >
                    <span class="sr-only">{range_label}</span>
                    <span aria-hidden="true" class="inline-flex items-baseline">
                        <span class="text-foreground inline-flex items-baseline">
                            <MotionNumber value=first_value />
                            "–"
                            <MotionNumber value=last_value />
                        </span>
                        "\u{a0}of\u{a0}"
                        <span class="text-foreground">{row_count}</span>
                    </span>
                </p>
                <Pagination class="mx-0 w-auto">
                    <PaginationContent>
                        <PaginationItem>
                            <Button
                                size=ButtonSize::Icon
                                variant=ButtonVariant::Outline
                                on_click=go_to_first
                                disabled=cannot_go_back
                                attr:aria-label="Go to first page"
                            >
                                <ChevronFirstIcon />
                            </Button>
                        </PaginationItem>
                        <PaginationItem>
                            <Button
                                size=ButtonSize::Icon
                                variant=ButtonVariant::Outline
                                on_click=go_back
                                disabled=cannot_go_back
                                attr:aria-label="Go to previous page"
                            >
                                <ChevronLeftIcon />
                            </Button>
                        </PaginationItem>
                        <PaginationItem>
                            <Button
                                size=ButtonSize::Icon
                                variant=ButtonVariant::Outline
                                on_click=go_forward
                                disabled=cannot_go_forward
                                attr:aria-label="Go to next page"
                            >
                                <ChevronRightIcon />
                            </Button>
                        </PaginationItem>
                        <PaginationItem>
                            <Button
                                size=ButtonSize::Icon
                                variant=ButtonVariant::Outline
                                on_click=go_to_last
                                disabled=cannot_go_forward
                                attr:aria-label="Go to last page"
                            >
                                <ChevronLastIcon />
                            </Button>
                        </PaginationItem>
                    </PaginationContent>
                </Pagination>
            </div>
        </div>
    }
}

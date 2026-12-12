use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::parts::account_table::AccountsTable;
use super::parts::accounts::{
    AccountColumn, INITIAL_SORTING, all_accounts, next_sorting, page_count_of, page_of,
    resized_page_index, sorted_accounts,
};

const FIRST_PAGE_SIZE: usize = 5;

const PAGES_TO_DISPLAY: i64 = 5;

struct PageSize {
    value: usize,
    label: &'static str,
}

const PAGE_SIZES: [PageSize; 4] = [
    PageSize {
        value: 5,
        label: "5 / page",
    },
    PageSize {
        value: 10,
        label: "10 / page",
    },
    PageSize {
        value: 25,
        label: "25 / page",
    },
    PageSize {
        value: 50,
        label: "50 / page",
    },
];

const TRAVEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const CURRENT_PILL: &str = "bg-card hairline-ring ring-foreground/12 dark:bg-foreground/[0.04] dark:ring-foreground/15 absolute inset-0 rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

const PAGE_BUTTON: &str = "rounded-full tabular-nums aria-[current=page]:hover:bg-transparent";

fn travel_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    TRAVEL_TRANSITION
}

fn aria_current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

/// The page index of page number `page`, counted from 1.
fn index_of(page: i64) -> usize {
    let index = page - 1;
    usize::try_from(index).unwrap_or(0)
}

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

/// The pill behind the current page, travelling to the next current page
/// as a `layoutId` does.
#[component]
fn CurrentPill(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() class=CURRENT_PILL></span> }
}

/// Accounts read a page at a time: sortable columns, numbered pages under
/// a travelling pill, a rolling page count and a rows per page select.
#[component]
pub fn Table19() -> impl IntoView {
    let current_pill = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel_transition =
        Signal::derive(move || travel_transition_of(should_reduce_motion.get()));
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
    let current_page = Signal::derive(move || {
        let index = page_index.get() as i64;
        index + 1
    });
    let total_pages = Signal::derive(move || page_count() as i64);
    let window = use_pagination(current_page, total_pages, PAGES_TO_DISPLAY);
    let cannot_go_back = Signal::derive(move || page_index.get() == 0);
    let cannot_go_forward = Signal::derive(move || {
        let next_index = page_index.get() + 1;
        next_index >= page_count()
    });
    let page_label = move || {
        let current = current_page.get();
        let total = total_pages.get();
        format!("Page {current} of {total}")
    };
    let page_value = Signal::derive(move || current_page.get() as f64);
    let total_value = Signal::derive(move || total_pages.get() as f64);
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
    let go_back = move |_| page_index.update(|index| *index = index.saturating_sub(1));
    let go_forward = move |_| page_index.update(|index| *index += 1);
    let pages = move || window.get().pages;
    let page_item = move |page_number: i64| {
        let is_current = move || current_page.get() == page_number;
        let aria_current = move || aria_current_of(is_current());
        let pill = move || {
            is_current().then(|| {
                view! { <CurrentPill travel=current_pill transition=travel_transition /> }
            })
        };
        let show_page = move |_| page_index.set(index_of(page_number));
        view! {
            <PaginationItem>
                <Button
                    size=ButtonSize::Icon
                    variant=ButtonVariant::Ghost
                    on_click=show_page
                    attr:aria-current=aria_current
                    class=PAGE_BUTTON
                >
                    {pill}
                    <span class="relative">{page_number}</span>
                </Button>
            </PaginationItem>
        }
    };
    let left_ellipsis = move || {
        let shows = window.with(|window| window.show_left_ellipsis);
        shows.then(|| view! { <PaginationItem><PaginationEllipsis /></PaginationItem> })
    };
    let right_ellipsis = move || {
        let shows = window.with(|window| window.show_right_ellipsis);
        shows.then(|| view! { <PaginationItem><PaginationEllipsis /></PaginationItem> })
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
            <div class="flex items-center justify-between gap-3 max-sm:flex-col">
                <p
                    aria-live="polite"
                    class="text-muted-foreground flex-1 text-[13px] whitespace-nowrap tabular-nums"
                >
                    <span class="sr-only">{page_label}</span>
                    <span aria-hidden="true" class="inline-flex items-baseline">
                        "Page\u{a0}"
                        <MotionNumber value=page_value class="text-foreground" />
                        "\u{a0}of\u{a0}"
                        <MotionNumber value=total_value class="text-foreground" />
                    </span>
                </p>
                <Pagination class="grow">
                    <PaginationContent>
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
                        {left_ellipsis}
                        <For each=pages key=|page_number| *page_number children=page_item />
                        {right_ellipsis}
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
                    </PaginationContent>
                </Pagination>
                <div class="flex flex-1 justify-end">
                    <Select items=items value=size_value on_value_change=change_page_size>
                        <SelectTrigger
                            attr:aria-label="Rows per page"
                            class="w-fit whitespace-nowrap tabular-nums"
                        >
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>{page_sizes}</SelectContent>
                    </Select>
                </div>
            </div>
        </div>
    }
}

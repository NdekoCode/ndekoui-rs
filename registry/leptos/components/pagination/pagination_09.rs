use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const FIRST_PAGE: i64 = 1;

const TOTAL_RESULTS: i64 = 100;

const PAGES_TO_DISPLAY: i64 = 5;

const FIRST_PAGE_SIZE: i64 = 10;

struct PageSize {
    value: i64,
    label: &'static str,
}

const PAGE_SIZES: [PageSize; 4] = [
    PageSize {
        value: 10,
        label: "10 / page",
    },
    PageSize {
        value: 20,
        label: "20 / page",
    },
    PageSize {
        value: 50,
        label: "50 / page",
    },
    PageSize {
        value: 100,
        label: "100 / page",
    },
];

const TRAVEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const CURRENT_PILL: &str = "bg-card hairline-ring ring-foreground/12 dark:bg-foreground/[0.04] dark:ring-foreground/15 absolute inset-0 rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

const LINK: &str = "rounded-full";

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

fn href_of(page: i64) -> String {
    format!("#/page/{page}")
}

/// How many pages the results fill at `page_size` a page, the last one
/// maybe partly.
fn total_pages_of(page_size: i64) -> i64 {
    let whole_pages = TOTAL_RESULTS / page_size;
    let has_rest = TOTAL_RESULTS % page_size > 0;
    if has_rest {
        return whole_pages + 1;
    }
    whole_pages
}

/// The label the trigger shows for one row's value.
fn page_size_item_label(row: &PageSize) -> ItemLabel {
    ItemLabel::new(row.value.to_string(), row.label)
}

/// The labels the trigger shows for the values of `PAGE_SIZES`.
fn page_sizes_item_labels() -> Vec<ItemLabel> {
    PAGE_SIZES.iter().map(page_size_item_label).collect()
}

fn page_size_of(size: &'static PageSize) -> impl IntoView + use<> {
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

/// Page links between a rolling page count and a page size select; a new
/// page size goes back to the first page.
#[component]
pub fn Pagination09() -> impl IntoView {
    let page_size = RwSignal::new(FIRST_PAGE_SIZE);
    let page = RwSignal::new(FIRST_PAGE);
    let current_pill = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel_transition =
        Signal::derive(move || travel_transition_of(should_reduce_motion.get()));
    let total_pages = Signal::derive(move || total_pages_of(page_size.get()));
    let window = use_pagination(page, total_pages, PAGES_TO_DISPLAY);
    let previous_page = move || page.get() - 1;
    let next_page = move || page.get() + 1;
    let previous_href = Signal::derive(move || href_of(previous_page()));
    let next_href = Signal::derive(move || href_of(next_page()));
    let is_first_page = Signal::derive(move || page.get() == FIRST_PAGE);
    let is_last_page = Signal::derive(move || page.get() == total_pages.get());
    let page_label = move || {
        let current = page.get();
        let total = total_pages.get();
        format!("Page {current} of {total}")
    };
    let page_value = Signal::derive(move || page.get() as f64);
    let total_value = Signal::derive(move || total_pages.get() as f64);
    let show_page = move |target: i64| {
        let at_least_first = target.max(FIRST_PAGE);
        let last_page = total_pages.get_untracked();
        let next_current = at_least_first.min(last_page);
        page.set(next_current);
    };
    let go_to_page = move |event: ev::MouseEvent, target: i64| {
        event.prevent_default();
        show_page(target);
    };
    let go_to_previous = move |event: ev::MouseEvent| go_to_page(event, previous_page());
    let go_to_next = move |event: ev::MouseEvent| go_to_page(event, next_page());
    let change_page_size = move |value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        let Ok(size) = value.parse::<i64>() else {
            return;
        };
        page_size.set(size);
        show_page(FIRST_PAGE);
    };
    let pages = move || window.get().pages;
    let page_item = move |page_number: i64| {
        let is_current = move || page.get() == page_number;
        let aria_current = move || aria_current_of(is_current());
        let pill = move || {
            let pill = view! { <CurrentPill travel=current_pill transition=travel_transition /> };
            is_current().then_some(pill)
        };
        let href = href_of(page_number);
        let select_page = move |event: ev::MouseEvent| go_to_page(event, page_number);
        view! {
            <PaginationItem>
                <PaginationLink
                    href=href
                    attr:aria-current=aria_current
                    on_click=select_page
                    class=LINK
                >
                    {pill}
                    <span class="relative">{page_number}</span>
                </PaginationLink>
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
        <div class="flex flex-wrap items-center justify-between gap-3">
            <p
                class="text-muted-foreground flex-1 text-[13px] whitespace-nowrap tabular-nums"
                aria-live="polite"
            >
                <span class="sr-only">{page_label}</span>
                <span class="inline-flex items-baseline" aria-hidden="true">
                    "Page\u{a0}"
                    <MotionNumber value=page_value class="text-foreground" />
                    "\u{a0}of\u{a0}"
                    <MotionNumber value=total_value class="text-foreground" />
                </span>
            </p>
            <div class="grow max-sm:order-first max-sm:basis-full">
                <Pagination>
                    <PaginationContent>
                        <PaginationItem>
                            <PaginationLink
                                href=previous_href
                                aria_label="Go to previous page"
                                is_disabled=is_first_page
                                on_click=go_to_previous
                                class=LINK
                            >
                                <ChevronLeftIcon />
                            </PaginationLink>
                        </PaginationItem>
                        {left_ellipsis}
                        <For each=pages key=|page_number| *page_number children=page_item />
                        {right_ellipsis}
                        <PaginationItem>
                            <PaginationLink
                                href=next_href
                                aria_label="Go to next page"
                                is_disabled=is_last_page
                                on_click=go_to_next
                                class=LINK
                            >
                                <ChevronRightIcon />
                            </PaginationLink>
                        </PaginationItem>
                    </PaginationContent>
                </Pagination>
            </div>
            <div class="flex flex-1 justify-end">
                <Select items=items value=size_value on_value_change=change_page_size>
                    <SelectTrigger
                        attr:aria-label="Results per page"
                        class="w-fit whitespace-nowrap"
                    >
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>{page_sizes}</SelectContent>
                </Select>
            </div>
        </div>
    }
}

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon, EllipsisIcon};
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};

const FIRST_PAGE: i64 = 1;

const TOTAL_PAGES: i64 = 10;

const PAGES_TO_DISPLAY: i64 = 5;

const TRAVEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const SEGMENT: &str = "rounded-none tabular-nums focus-visible:z-10";

const CURRENT_FILL: &str = "bg-foreground/[0.06] dark:bg-foreground/10 absolute inset-0";

const EDGE_SEGMENT: &str = "data-disabled:text-foreground/30 data-disabled:opacity-100";

const ELLIPSIS_LOOK: &str = "text-muted-foreground pointer-events-none rounded-none";

fn ellipsis_segment_classes() -> String {
    let variants = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    cn(&[&variants, ELLIPSIS_LOOK])
}

/// A segment at one end of the bar, rounded on `side`.
fn edge_classes(side: &str) -> String {
    cn(&[SEGMENT, EDGE_SEGMENT, side])
}

#[component]
fn EllipsisSegment() -> impl IntoView {
    view! {
        <PaginationItem>
            <span aria-hidden="true" class=ellipsis_segment_classes()>
                <EllipsisIcon />
            </span>
        </PaginationItem>
    }
}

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

fn clamp_page(page: i64) -> i64 {
    let at_least_first = page.max(FIRST_PAGE);
    at_least_first.min(TOTAL_PAGES)
}

fn href_of(page: i64) -> String {
    format!("#/page/{page}")
}

/// The fill behind the current page, travelling to the next current page
/// as a `layoutId` does.
#[component]
fn CurrentFill(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() class=CURRENT_FILL></span> }
}

/// Page links joined into one outlined bar, the current page's fill
/// sliding from page to page.
#[component]
pub fn Pagination08() -> impl IntoView {
    let current_fill = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel_transition =
        Signal::derive(move || travel_transition_of(should_reduce_motion.get()));
    let current_page = RwSignal::new(FIRST_PAGE);
    let window = use_pagination(current_page, TOTAL_PAGES, PAGES_TO_DISPLAY);
    let previous_page = move || current_page.get() - 1;
    let next_page = move || current_page.get() + 1;
    let previous_href = Signal::derive(move || href_of(previous_page()));
    let next_href = Signal::derive(move || href_of(next_page()));
    let is_first_page = Signal::derive(move || current_page.get() == FIRST_PAGE);
    let is_last_page = Signal::derive(move || current_page.get() == TOTAL_PAGES);
    let go_to_page = move |event: ev::MouseEvent, page: i64| {
        event.prevent_default();
        let target = clamp_page(page);
        current_page.set(target);
    };
    let go_to_previous = move |event: ev::MouseEvent| go_to_page(event, previous_page());
    let go_to_next = move |event: ev::MouseEvent| go_to_page(event, next_page());
    let pages = move || window.get().pages;
    let page_item = move |page: i64| {
        let is_current = move || current_page.get() == page;
        let aria_current = move || aria_current_of(is_current());
        let pill = move || {
            let pill = view! { <CurrentFill travel=current_fill transition=travel_transition /> };
            is_current().then_some(pill)
        };
        let href = href_of(page);
        let select_page = move |event: ev::MouseEvent| go_to_page(event, page);
        view! {
            <PaginationItem>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Icon
                    href=href
                    attr:aria-current=aria_current
                    on_click=select_page
                    class=SEGMENT
                >
                    {pill}
                    <span class="relative">{page}</span>
                </Button>
            </PaginationItem>
        }
    };
    let left_ellipsis = move || {
        let shows = window.with(|window| window.show_left_ellipsis);
        shows.then(|| view! { <EllipsisSegment /> })
    };
    let right_ellipsis = move || {
        let shows = window.with(|window| window.show_right_ellipsis);
        shows.then(|| view! { <EllipsisSegment /> })
    };
    view! {
        <Pagination>
            <PaginationContent class="gap-0 -space-x-px">
                <PaginationItem>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        disabled=is_first_page
                        href=previous_href
                        attr:aria-label="Go to previous page"
                        on_click=go_to_previous
                        class=edge_classes("rounded-s-full")
                    >
                        <ChevronLeftIcon />
                    </Button>
                </PaginationItem>
                {left_ellipsis}
                <For each=pages key=|page| *page children=page_item />
                {right_ellipsis}
                <PaginationItem>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        disabled=is_last_page
                        href=next_href
                        attr:aria-label="Go to next page"
                        on_click=go_to_next
                        class=edge_classes("rounded-e-full")
                    >
                        <ChevronRightIcon />
                    </Button>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

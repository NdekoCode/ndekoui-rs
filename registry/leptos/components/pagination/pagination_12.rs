use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
};

const FIRST_PAGE: i64 = 1;

const TOTAL_PAGES: i64 = 10;

const PAGES_TO_DISPLAY: i64 = 5;

const TRAVEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const CURRENT_PILL: &str = "bg-card hairline-ring ring-foreground/12 dark:bg-foreground/[0.04] dark:ring-foreground/15 absolute inset-0 rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

const LINK: &str = "rounded-full max-sm:size-8";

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

/// The whole number `text` starts with, as `Number.parseInt(text, 10)`
/// reads it: `12` for `12abc`, nothing for `abc`.
fn leading_integer_of(text: &str) -> Option<i64> {
    let trimmed = text.trim_start();
    let unsigned = trimmed.trim_start_matches(['+', '-']);
    let sign_length = trimmed.len() - unsigned.len();
    let digit_count = unsigned.chars().take_while(char::is_ascii_digit).count();
    let end = sign_length + digit_count;
    trimmed[..end].parse().ok()
}

/// The pill behind the current page, travelling to the next current page
/// as a `layoutId` does.
#[component]
fn CurrentPill(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() class=CURRENT_PILL></span> }
}

/// Round page links beside a field that jumps to a typed page, the current
/// page on a pill that slides from page to page.
#[component]
pub fn Pagination12() -> impl IntoView {
    let current_pill = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel_transition =
        Signal::derive(move || travel_transition_of(should_reduce_motion.get()));
    let id = use_id();
    let current_page = RwSignal::new(FIRST_PAGE);
    let typed_page = RwSignal::new(FIRST_PAGE.to_string());
    let window = use_pagination(current_page, TOTAL_PAGES, PAGES_TO_DISPLAY);
    let previous_page = move || current_page.get() - 1;
    let next_page = move || current_page.get() + 1;
    let previous_href = Signal::derive(move || href_of(previous_page()));
    let next_href = Signal::derive(move || href_of(next_page()));
    let is_first_page = Signal::derive(move || current_page.get() == FIRST_PAGE);
    let is_last_page = Signal::derive(move || current_page.get() == TOTAL_PAGES);
    let show_page = move |page: i64| {
        let target = clamp_page(page);
        current_page.set(target);
        typed_page.set(target.to_string());
    };
    let go_to_page = move |event: ev::MouseEvent, page: i64| {
        event.prevent_default();
        show_page(page);
    };
    let update_typed_page = move |value: String| typed_page.set(value);
    let commit_typed_page = move || {
        let typed = typed_page.get_untracked();
        let Some(requested_page) = leading_integer_of(&typed) else {
            let current = current_page.get_untracked();
            typed_page.set(current.to_string());
            return;
        };
        show_page(requested_page);
    };
    let go_to_typed_page = move |event: ev::SubmitEvent| {
        event.prevent_default();
        commit_typed_page();
    };
    let go_to_previous = move |event: ev::MouseEvent| go_to_page(event, previous_page());
    let go_to_next = move |event: ev::MouseEvent| go_to_page(event, next_page());
    let pages = move || window.get().pages;
    let page_item = move |page: i64| {
        let is_current = move || current_page.get() == page;
        let aria_current = move || aria_current_of(is_current());
        let pill = move || {
            let pill = view! { <CurrentPill travel=current_pill transition=travel_transition /> };
            is_current().then_some(pill)
        };
        let href = href_of(page);
        let select_page = move |event: ev::MouseEvent| go_to_page(event, page);
        view! {
            <PaginationItem>
                <PaginationLink
                    href=href
                    attr:aria-current=aria_current
                    on_click=select_page
                    class=LINK
                >
                    {pill}
                    <span class="relative">{page}</span>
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
    view! {
        <div class="flex flex-wrap items-center justify-center gap-x-4 gap-y-3 sm:justify-between">
            <Pagination class="mx-0 w-auto">
                <PaginationContent class="max-sm:gap-0.5">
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
                    <For each=pages key=|page| *page children=page_item />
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
            <form on:submit=go_to_typed_page class="flex items-center gap-3">
                <Label attr:r#for=id.clone() class="whitespace-nowrap">"Go to page"</Label>
                <Input
                    id=id
                    attr:inputmode="numeric"
                    attr:autocomplete="off"
                    value=typed_page
                    on_value_change=update_typed_page
                    on:blur=move |_| commit_typed_page()
                    class="w-14 text-center tabular-nums"
                />
            </form>
        </div>
    }
}

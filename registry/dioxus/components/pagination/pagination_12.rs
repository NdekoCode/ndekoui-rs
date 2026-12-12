use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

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
fn CurrentPill(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            class: CURRENT_PILL,
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

/// Round page links beside a field that jumps to a typed page, the current
/// page on a pill that slides from page to page.
#[component]
pub fn Pagination12() -> Element {
    let current_pill = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel_transition = travel_transition_of(should_reduce_motion());
    let id = use_id();
    let mut current_page = use_signal(|| FIRST_PAGE);
    let mut typed_page = use_signal(|| FIRST_PAGE.to_string());
    let current = current_page();
    let window = use_pagination(current, TOTAL_PAGES, PAGES_TO_DISPLAY);
    let previous_page = current - 1;
    let next_page = current + 1;
    let is_first_page = current == FIRST_PAGE;
    let is_last_page = current == TOTAL_PAGES;
    let mut show_page = move |page: i64| {
        let target = clamp_page(page);
        current_page.set(target);
        typed_page.set(target.to_string());
    };
    let mut go_to_page = move |event: MouseEvent, page: i64| {
        event.prevent_default();
        show_page(page);
    };
    let mut commit_typed_page = move || {
        let typed = typed_page();
        let Some(requested_page) = leading_integer_of(&typed) else {
            typed_page.set(current.to_string());
            return;
        };
        show_page(requested_page);
    };
    let go_to_typed_page = move |event: FormEvent| {
        event.prevent_default();
        commit_typed_page();
    };
    rsx! {
        div { class: "flex flex-wrap items-center justify-center gap-x-4 gap-y-3 sm:justify-between",
            Pagination { class: "mx-0 w-auto",
                PaginationContent { class: "max-sm:gap-0.5",
                    PaginationItem {
                        PaginationLink {
                            href: href_of(previous_page),
                            aria_label: "Go to previous page",
                            is_disabled: is_first_page,
                            onclick: move |event| go_to_page(event, previous_page),
                            class: LINK,
                            ChevronLeftIcon {}
                        }
                    }
                    if window.show_left_ellipsis {
                        PaginationItem { PaginationEllipsis {} }
                    }
                    for page in window.pages.iter().copied() {
                        PaginationItem { key: "{page}",
                            PaginationLink {
                                href: href_of(page),
                                aria_current: aria_current_of(page == current),
                                onclick: move |event| go_to_page(event, page),
                                class: LINK,
                                if page == current {
                                    CurrentPill {
                                        travel: current_pill,
                                        transition: travel_transition,
                                    }
                                }
                                span { class: "relative", "{page}" }
                            }
                        }
                    }
                    if window.show_right_ellipsis {
                        PaginationItem { PaginationEllipsis {} }
                    }
                    PaginationItem {
                        PaginationLink {
                            href: href_of(next_page),
                            aria_label: "Go to next page",
                            is_disabled: is_last_page,
                            onclick: move |event| go_to_page(event, next_page),
                            class: LINK,
                            ChevronRightIcon {}
                        }
                    }
                }
            }
            form { onsubmit: go_to_typed_page, class: "flex items-center gap-3",
                Label { r#for: "{id}", class: "whitespace-nowrap", "Go to page" }
                Input {
                    id: "{id}",
                    inputmode: "numeric",
                    autocomplete: "off",
                    value: typed_page(),
                    on_value_change: move |value: String| typed_page.set(value),
                    onblur: move |_| commit_typed_page(),
                    class: "w-14 text-center tabular-nums",
                }
            }
        }
    }
}

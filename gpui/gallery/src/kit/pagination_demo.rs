use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_pagination::use_pagination;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
    PaginationNext, PaginationPrevious,
};

const FIRST_PAGE: i64 = 1;
const INITIAL_PAGE: i64 = 4;
const TOTAL_PAGES: i64 = 12;
const PAGES_TO_DISPLAY: i64 = 5;

fn clamp_page(page: i64) -> i64 {
    let at_least_first = page.max(FIRST_PAGE);
    at_least_first.min(TOTAL_PAGES)
}

fn href_of(page: i64) -> String {
    format!("#/page/{page}")
}

pub struct PaginationDemo {
    key: Key,
}

component!(PaginationDemo);
ndekoui_gpui::default_new!(PaginationDemo);

#[allow(dead_code)]
impl PaginationDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PaginationDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_page = use_signal(window, cx, || INITIAL_PAGE);
        let page_now = current_page();
        let page_window = use_pagination(page_now, TOTAL_PAGES, PAGES_TO_DISPLAY);
        let previous_page = page_now - 1;
        let next_page = page_now + 1;
        let is_first_page = page_now == FIRST_PAGE;
        let is_last_page = page_now == TOTAL_PAGES;

        let go_to_page = move |_: ClickEvent, page: i64| {
            prevent_default();
            let target = clamp_page(page);
            current_page.set(target);
        };

        Pagination::new().child(
            PaginationContent::new()
                .look(Look::new().flex_wrap().justify_center())
                .child(
                    PaginationItem::new().child(
                        PaginationPrevious::new()
                            .href(href_of(previous_page))
                            .is_disabled(is_first_page)
                            .on_click(move |event| go_to_page(event, previous_page)),
                    ),
                )
                .when(page_window.show_left_ellipsis, |parent| {
                    parent.child(PaginationItem::new().child(PaginationEllipsis::new()))
                })
                .children(page_window.pages.into_iter().map(|page| {
                    PaginationItem::new().key(page.to_string()).child(
                        PaginationLink::new()
                            .href(href_of(page))
                            .is_active(page == page_now)
                            .on_click(move |event| go_to_page(event, page))
                            .child(page.to_string()),
                    )
                }))
                .when(page_window.show_right_ellipsis, |parent| {
                    parent.child(PaginationItem::new().child(PaginationEllipsis::new()))
                })
                .child(
                    PaginationItem::new().child(
                        PaginationNext::new()
                            .href(href_of(next_page))
                            .is_disabled(is_last_page)
                            .on_click(move |event| go_to_page(event, next_page)),
                    ),
                ),
        )
    }
}

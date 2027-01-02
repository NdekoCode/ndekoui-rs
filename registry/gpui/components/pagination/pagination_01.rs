use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;

use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationNext, PaginationPrevious,
};

const FIRST_PAGE: i32 = 1;

const TOTAL_PAGES: i32 = 10;

fn clamp_page(page: i32) -> i32 {
    let at_least_first = FIRST_PAGE.max(page);
    TOTAL_PAGES.min(at_least_first)
}

fn href_of(page: i32) -> String {
    format!("#/page/{page}")
}

pub struct Pagination01 {
    key: Key,
}

component!(Pagination01);
ndekoui_gpui::default_new!(Pagination01);

#[allow(dead_code)]
impl Pagination01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pagination01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_page = use_signal(window, cx, || FIRST_PAGE);
        let previous_page = current_page() - 1;
        let next_page = current_page() + 1;
        let is_first_page = current_page() == FIRST_PAGE;
        let is_last_page = current_page() == TOTAL_PAGES;
        let href = href_of(previous_page);
        let href_2 = href_of(next_page);
        let go_to_page = move |_: ClickEvent, page: i32| {
            prevent_default();
            let target = clamp_page(page);
            current_page.set(target);
        };
        Pagination::new().child(
            PaginationContent::new()
                .look(Look::new().w_full().justify_between().gap_3())
                .child(
                    PaginationItem::new().child(
                        PaginationPrevious::new()
                            .look(Look::new().rounded_full())
                            .href(href)
                            .is_disabled(is_first_page)
                            .on_click({
                                let go_to_page = go_to_page.clone();
                                move |event: ClickEvent| go_to_page(event, previous_page)
                            }),
                    ),
                )
                .child(
                    PaginationItem::new().child(
                        PaginationNext::new()
                            .look(Look::new().rounded_full())
                            .href(href_2)
                            .is_disabled(is_last_page)
                            .on_click(move |event: ClickEvent| go_to_page(event, next_page)),
                    ),
                ),
        )
    }
}

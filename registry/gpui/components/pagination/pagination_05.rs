use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::ButtonSize;
use crate::components::ui::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationLink,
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

pub struct Pagination05 {
    key: Key,
}

component!(Pagination05);
ndekoui_gpui::default_new!(Pagination05);

#[allow(dead_code)]
impl Pagination05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pagination05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let page = use_signal(window, cx, || FIRST_PAGE);
        let previous_page = page() - 1;
        let next_page = page() + 1;
        let is_first_page = page() == FIRST_PAGE;
        let is_last_page = page() == TOTAL_PAGES;
        let page_value = f64::from(page());
        let href = href_of(previous_page);
        let href_2 = href_of(next_page);
        let go_to_page = {
            let page = page.clone();
            move |_: ClickEvent, target: i32| {
                prevent_default();
                let next_current = clamp_page(target);
                page.set(next_current);
            }
        };
        div()
            .look(Look::new().flex().items_center().justify_between().gap_3())
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_grow_1()
                            .text_size(px(13.0))
                            .tabular(),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!("Page {} of {TOTAL_PAGES}", page())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline())
                            .data("aria-hidden", true)
                            .child("Page\u{a0}")
                            .child(
                                MotionNumber::new()
                                    .look(Look::new().text_color(theme().foreground))
                                    .value(page_value),
                            )
                            .child("\u{a0}of\u{a0}")
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().foreground))
                                    .child(TOTAL_PAGES.to_string()),
                            ),
                    ),
            )
            .child(
                Pagination::new().look(Look::new().mx_0().w_auto()).child(
                    PaginationContent::new()
                        .look(Look::new().gap_3())
                        .child(
                            PaginationItem::new().child(
                                PaginationLink::new()
                                    .look(Look::new().rounded_full())
                                    .href(href)
                                    .size(ButtonSize::Default)
                                    .is_disabled(is_first_page)
                                    .on_click({
                                        let go_to_page = go_to_page.clone();
                                        move |event: ClickEvent| go_to_page(event, previous_page)
                                    })
                                    .child("Previous"),
                            ),
                        )
                        .child(
                            PaginationItem::new().child(
                                PaginationLink::new()
                                    .look(Look::new().rounded_full())
                                    .href(href_2)
                                    .size(ButtonSize::Default)
                                    .is_disabled(is_last_page)
                                    .on_click(move |event: ClickEvent| go_to_page(event, next_page))
                                    .child("Next"),
                            ),
                        ),
                ),
            )
    }
}

use ndekoui_gpui::icons::{ArrowLeftIcon, ArrowRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};

const FIRST_PAGE: i32 = 1;

const TOTAL_PAGES: i32 = 10;

pub struct Pagination02 {
    key: Key,
}

component!(Pagination02);
ndekoui_gpui::default_new!(Pagination02);

#[allow(dead_code)]
impl Pagination02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pagination02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_page = use_signal(window, cx, || FIRST_PAGE);
        let is_first_page = current_page() == FIRST_PAGE;
        let is_last_page = current_page() == TOTAL_PAGES;
        let go_to_previous_page = {
            let current_page = current_page.clone();
            move |_| {
                current_page.with_mut(|current| {
                    let previous_page = *current - 1;
                    *current = FIRST_PAGE.max(previous_page);
                });
            }
        };
        let go_to_next_page = move |_| {
            current_page.with_mut(|current| {
                let next_page = *current + 1;
                *current = TOTAL_PAGES.min(next_page);
            });
        };
        Pagination::new().child(
            PaginationContent::new()
                .look(Look::new().w_full().justify_between().gap_3())
                .child(
                    PaginationItem::new().child(
                        Button::new()
                            .look(Look::new().rounded_full().pl_2p5())
                            .variant(ButtonVariant::Ghost)
                            .disabled(is_first_page)
                            .on_click(go_to_previous_page)
                            .child(
                                ArrowLeftIcon::new().look(
                                    Look::new()
                                        .opacity(0.6)
                                        .transition(Moves::MOVE, 150, Curve::Default)
                                        .group_hover("button", |look| {
                                            look.translate_x(rems(-0.125))
                                        }),
                                ),
                            )
                            .child("Previous"),
                    ),
                )
                .child(
                    PaginationItem::new().child(
                        Button::new()
                            .look(Look::new().rounded_full().pr_2p5())
                            .variant(ButtonVariant::Ghost)
                            .disabled(is_last_page)
                            .on_click(go_to_next_page)
                            .child("Next")
                            .child(
                                ArrowRightIcon::new().look(
                                    Look::new()
                                        .opacity(0.6)
                                        .transition(Moves::MOVE, 150, Curve::Default)
                                        .group_hover("button", |look| {
                                            look.translate_x(rems(0.125))
                                        }),
                                ),
                            ),
                    ),
                ),
        )
    }
}

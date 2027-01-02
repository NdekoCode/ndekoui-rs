use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::prelude::*;

use crate::components::ui::segments::{Segment, Segments};

use super::model::{MOVE_FILTERS, Wallet};
use super::parts::{MoveItem, card_look};

const RECENT: usize = 5;

fn filter_segments() -> Vec<Segment> {
    let filters = MOVE_FILTERS.iter();
    let segments = filters.map(|filter| Segment::new(filter.0, filter.1));
    segments.collect()
}

pub struct ActivityPage {
    key: Key,
    wallet: Signal<Wallet>,
}

roots!(ActivityPage);

#[allow(dead_code)]
impl ActivityPage {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderRoots for ActivityPage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { wallet, .. } = self;

        let wallet = wallet;
        let rows = wallet.read().filtered_rows();
        let is_empty = rows.is_empty();
        let filter = wallet.read().move_filter;
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Activity"),
                    )
                    .child(
                        Segments::new()
                            .label("Kind")
                            .value(filter)
                            .segments(filter_segments())
                            .on_value_change(move |id: String| wallet.write().change_filter(&id)),
                    ),
            )
            .child(
                div()
                    .look(cn([card_look(), Look::new().p_1()]))
                    .role(Role::Region)
                    .aria_label("Transfers")
                    .when(is_empty, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_4()
                                        .py_12()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child("Nothing of this kind yet."),
                        )
                    })
                    .child(
                        div().look(Look::new()).role(Role::List).children(
                            rows.into_iter()
                                .map(|row| MoveItem::new(row.clone()).key(row.id.to_string())),
                        ),
                    ),
            )
    }
}

pub struct RecentAside {
    key: Key,
    wallet: Signal<Wallet>,
}

component!(RecentAside);

#[allow(dead_code)]
impl RecentAside {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderOnce for RecentAside {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { wallet, .. } = self;

        let rows = wallet.read().move_rows(RECENT);
        div()
            .look(
                Look::new()
                    .hidden()
                    .w(rems(22.0))
                    .flex_shrink_0()
                    .overflow_y_scroll()
                    .py_6()
                    .pr_5()
                    .at_container(px(1024.0), |look| look.block()),
            )
            .role(Role::Complementary)
            .aria_label("Recent activity")
            .child(
                div()
                    .look(
                        Look::new()
                            .px_3()
                            .pb_2()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Recent"),
            )
            .child(
                div().look(Look::new()).role(Role::List).children(
                    rows.into_iter()
                        .map(|row| MoveItem::new(row.clone()).key(row.id.to_string())),
                ),
            )
    }
}

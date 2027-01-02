pub mod account;
pub mod data;
pub mod depth_book;
pub mod dom;
pub mod format;
pub mod geometry;
pub mod header;
pub mod looks;
pub mod market;
pub mod model;
pub mod price_chart;
pub mod ticket;
pub mod watchlist;

use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;

use self::account::{Orders, Positions};
use self::depth_book::DepthBook;
use self::dom::keep_focus;
use self::header::{DeskHeader, PaneTabs};
use self::looks::pane_look_of;
use self::model::{Desk, Pane};
use self::price_chart::PriceChart;
use self::ticket::Ticket;
use self::watchlist::Watchlist;

const TICK_MS: u64 = 1_000;

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .min_h_0()
        .min_w_0()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_lg)
}

fn grid_look() -> Look {
    Look::new()
        .grid()
        .min_h_0()
        .flex_1()
        .grid_cols(1)
        .grid_rows(1)
        .gap_1()
        .at_container(px(1024.0), |look| {
            look.grid_columns(&[
                Track::Rem(14.0),
                Track::Fr(1.0),
                Track::Rem(15.0),
                Track::Rem(17.0),
            ])
            .grid_lines(&[Track::Fr(1.6), Track::Fr(1.0)])
        })
}

pub struct App08 {
    key: Key,
}

component!(App08);
ndekoui_gpui::default_new!(App08);

#[allow(dead_code)]
impl App08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let desk = use_signal(window, cx, Desk::new);
        let is_running = use_memo(window, cx, move || desk.read().is_running);
        let pane = desk.read().pane;
        let message = desk.read().spoken.clone();

        use_cleanup_effect(window, cx, move || {
            if !is_running() {
                return;
            }
            let timer = start_interval(move || desk.write().tick(), TICK_MS);
            on_cleanup(move || timer.clear());
        });

        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .tabindex(-1)
            .on_click(move |_| keep_focus(Vec::new()))
            .child(
                div()
                    .look(Look::new().flex().h_full().flex_col().gap_1().p_1())
                    .child(DeskHeader::new(desk))
                    .child(
                        html::tag()
                            .look(grid_look())
                            .role(Role::Main)
                            .tabindex(-1)
                            .child(
                                div()
                                    .look(cn([
                                        panel_look(),
                                        Look::new()
                                            .at_container(px(1024.0), |look| look.row_span(2)),
                                        pane_look_of(Pane::Markets, pane),
                                    ]))
                                    .role(Role::Region)
                                    .aria_label("Watchlist")
                                    .children(Watchlist::new(desk).roots(window, cx)),
                            )
                            .child(
                                div()
                                    .look(cn([panel_look(), pane_look_of(Pane::Chart, pane)]))
                                    .role(Role::Region)
                                    .aria_label("Chart")
                                    .children(PriceChart::new(desk).roots(window, cx)),
                            )
                            .child(
                                div()
                                    .look(cn([panel_look(), pane_look_of(Pane::Book, pane)]))
                                    .role(Role::Region)
                                    .aria_label("Order book")
                                    .children(DepthBook::new(desk).roots(window, cx)),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        panel_look(),
                                        Look::new().overflow_y_scroll(),
                                        pane_look_of(Pane::Trade, pane),
                                    ]))
                                    .role(Role::Region)
                                    .aria_label("Order ticket")
                                    .children(Ticket::new(desk).roots(window, cx)),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        panel_look(),
                                        Look::new()
                                            .overflow_y_scroll()
                                            .at_container(px(1024.0), |look| {
                                                look.col_span(3).flex_row()
                                            }),
                                        pane_look_of(Pane::Account, pane),
                                    ]))
                                    .role(Role::Region)
                                    .aria_label("Account")
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .container()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .at_container(px(1024.0), |look| {
                                                        look.overflow_y_scroll()
                                                    }),
                                            )
                                            .children(Positions::new(desk).roots(window, cx)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .at_container(px(1024.0), |look| {
                                                        look.w_80().overflow_y_scroll()
                                                    }),
                                            )
                                            .children(Orders::new(desk).roots(window, cx)),
                                    ),
                            ),
                    )
                    .child(PaneTabs::new(desk))
                    .child(LiveRegion::new().message(message)),
            )
    }
}

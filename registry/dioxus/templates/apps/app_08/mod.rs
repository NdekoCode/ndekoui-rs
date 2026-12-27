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

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};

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

const PANEL: &str = "bg-card min-h-0 min-w-0 flex-col overflow-hidden rounded-lg";

const GRID: &str = "outline-none grid min-h-0 flex-1 grid-cols-1 grid-rows-[minmax(0,1fr)] gap-1 @5xl:grid-cols-[14rem_minmax(0,1fr)_15rem_17rem] @5xl:grid-rows-[minmax(0,1.6fr)_minmax(0,1fr)]";

#[component]
pub fn App08() -> Element {
    let mut desk = use_signal(Desk::new);
    let is_running = use_memo(move || desk.read().is_running);
    let pane = desk.read().pane;
    let message = desk.read().spoken.clone();

    use_cleanup_effect(move || {
        if !is_running() {
            return;
        }
        let timer = start_interval(move || desk.write().tick(), TICK_MS);
        on_cleanup(move || timer.clear());
    });

    rsx! {
        div {
            tabindex: "-1",
            onclick: move |_| keep_focus(Vec::new()),
            class: "outline-none bg-sidebar text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden",
            div { class: "flex h-full flex-col gap-1 p-1",
                DeskHeader { desk }
                main { tabindex: "-1", class: GRID,
                    section {
                        "aria-label": "Watchlist",
                        class: cn(&[PANEL, "@5xl:row-span-2", pane_look_of(Pane::Markets, pane)]),
                        Watchlist { desk }
                    }
                    section {
                        "aria-label": "Chart",
                        class: cn(&[PANEL, pane_look_of(Pane::Chart, pane)]),
                        PriceChart { desk }
                    }
                    section {
                        "aria-label": "Order book",
                        class: cn(&[PANEL, pane_look_of(Pane::Book, pane)]),
                        DepthBook { desk }
                    }
                    section {
                        "aria-label": "Order ticket",
                        class: cn(&[PANEL, "overflow-y-auto", pane_look_of(Pane::Trade, pane)]),
                        Ticket { desk }
                    }
                    section {
                        "aria-label": "Account",
                        class: cn(&[
                            PANEL,
                            "overflow-y-auto @5xl:col-span-3 @5xl:flex-row",
                            pane_look_of(Pane::Account, pane),
                        ]),
                        div { class: "@container min-w-0 flex-1 @5xl:overflow-y-auto",
                            Positions { desk }
                        }
                        div { class: "min-w-0 @5xl:w-80 @5xl:overflow-y-auto",
                            Orders { desk }
                        }
                    }
                }
                PaneTabs { desk }
                LiveRegion { message }
            }
        }
    }
}

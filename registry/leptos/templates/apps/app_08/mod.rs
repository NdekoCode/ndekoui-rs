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

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;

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
pub fn App08() -> impl IntoView {
    let desk = RwSignal::new(Desk::new());
    let is_running = Memo::new(move |_| desk.with(|desk| desk.is_running));
    let pane = Memo::new(move |_| desk.with(|desk| desk.pane));
    let message = Memo::new(move |_| desk.with(|desk| desk.spoken.clone()));

    Effect::new(move |_| {
        if !is_running.get() {
            return;
        }
        let timer = start_interval(move || desk.update(Desk::tick), TICK_MS);
        on_cleanup(move || timer.clear());
    });

    view! {
        <div
            tabindex="-1"
            on:click=move |_| keep_focus(Vec::new())
            class="outline-none bg-sidebar text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden">
            <div class="flex h-full flex-col gap-1 p-1">
                <DeskHeader desk=desk />
                <main tabindex="-1" class=GRID>
                    <section
                        aria-label="Watchlist"
                        class=move || {
                            cn(&[PANEL, "@5xl:row-span-2", pane_look_of(Pane::Markets, pane.get())])
                        }
                    >
                        <Watchlist desk=desk />
                    </section>
                    <section
                        aria-label="Chart"
                        class=move || cn(&[PANEL, pane_look_of(Pane::Chart, pane.get())])
                    >
                        <PriceChart desk=desk />
                    </section>
                    <section
                        aria-label="Order book"
                        class=move || cn(&[PANEL, pane_look_of(Pane::Book, pane.get())])
                    >
                        <DepthBook desk=desk />
                    </section>
                    <section
                        aria-label="Order ticket"
                        class=move || {
                            cn(&[PANEL, "overflow-y-auto", pane_look_of(Pane::Trade, pane.get())])
                        }
                    >
                        <Ticket desk=desk />
                    </section>
                    <section
                        aria-label="Account"
                        class=move || {
                            cn(&[
                                PANEL,
                                "overflow-y-auto @5xl:col-span-3 @5xl:flex-row",
                                pane_look_of(Pane::Account, pane.get()),
                            ])
                        }
                    >
                        <div class="@container min-w-0 flex-1 @5xl:overflow-y-auto">
                            <Positions desk=desk />
                        </div>
                        <div class="min-w-0 @5xl:w-80 @5xl:overflow-y-auto">
                            <Orders desk=desk />
                        </div>
                    </section>
                </main>
                <PaneTabs desk=desk />
                <LiveRegion message=message />
            </div>
        </div>
    }
}

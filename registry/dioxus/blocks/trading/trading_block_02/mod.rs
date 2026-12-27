pub mod holdings;
pub mod impact;
pub mod live;
pub mod margin;
pub mod market;
pub mod panel;
pub mod performance;
pub mod plot;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sparkline::{TrendText, money_of, percent_change_of, signed_money_of};

use self::holdings::{HoldingTable, Line, SectorStrip, lines_of, total_of};
use self::impact::DayImpact;
use self::live::use_live_board;
use self::margin::MarginCard;
use self::panel::{Panel, SIMULATED};
use self::performance::Performance;

const PAGE: &str = "@container mx-auto w-full max-w-6xl p-4 sm:p-6";

const GRID: &str = "grid gap-4 @4xl:grid-cols-[minmax(0,1fr)_20rem]";

fn day_percent_of(worth: f64, moved: f64) -> f64 {
    percent_change_of(worth - moved, worth)
}

fn pause_words_of(is_running: bool) -> &'static str {
    if is_running {
        return "Pause prices";
    }
    "Resume prices"
}

#[component]
pub fn TradingBlock02() -> Element {
    let mut is_running = use_signal(|| true);
    let board = use_live_board(is_running);
    let mut sector = use_signal(|| None::<&'static str>);
    let lines = lines_of(&board.read());
    let worth = total_of(&lines, Line::value);
    let moved = total_of(&lines, Line::moved_today);
    rsx! {
        div { class: PAGE,
            header { class: "flex flex-wrap items-end justify-between gap-4 pb-5",
                div {
                    h2 { class: "text-muted-foreground text-[13px]", "Portfolio" }
                    p { class: "text-3xl leading-10 font-semibold tabular-nums", {money_of(worth)} }
                    p { class: "flex items-center gap-2 text-[13px]",
                        TrendText { value: moved, text: signed_money_of(moved) }
                        TrendText { value: day_percent_of(worth, moved), is_chip: true }
                        span { class: "text-muted-foreground", "today" }
                    }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| is_running.toggle(),
                    if is_running() {
                        PauseIcon { class: "size-3.5" }
                    } else {
                        PlayIcon { class: "size-3.5" }
                    }
                    {pause_words_of(is_running())}
                }
            }
            div { class: GRID,
                Performance {}
                DayImpact { lines: lines.clone() }
                Panel { title: "Holdings", note: SIMULATED,
                    SectorStrip {
                        lines: lines.clone(),
                        sector: sector(),
                        on_sector: move |next: Option<&'static str>| sector.set(next),
                    }
                    HoldingTable { lines, sector: sector() }
                }
                MarginCard {}
            }
        }
    }
}

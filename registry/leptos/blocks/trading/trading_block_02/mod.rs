pub mod holdings;
pub mod impact;
pub mod live;
pub mod margin;
pub mod market;
pub mod panel;
pub mod performance;
pub mod plot;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon};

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
pub fn TradingBlock02() -> impl IntoView {
    let is_running = RwSignal::new(true);
    let board = use_live_board(is_running);
    let sector = RwSignal::new(None::<&'static str>);
    let lines = Memo::new(move |_| board.with(lines_of));
    let worth = Signal::derive(move || lines.with(|lines| total_of(lines, Line::value)));
    let moved = Signal::derive(move || lines.with(|lines| total_of(lines, Line::moved_today)));
    let moved_text = Signal::derive(move || signed_money_of(moved.get()));
    let day_percent = Signal::derive(move || day_percent_of(worth.get(), moved.get()));
    let toggle =
        move |_: ev::MouseEvent| is_running.update(|is_running| *is_running = !*is_running);
    view! {
        <div class=PAGE>
            <header class="flex flex-wrap items-end justify-between gap-4 pb-5">
                <div>
                    <h2 class="text-muted-foreground text-[13px]">"Portfolio"</h2>
                    <p class="text-3xl leading-10 font-semibold tabular-nums">
                        {move || money_of(worth.get())}
                    </p>
                    <p class="flex items-center gap-2 text-[13px]">
                        <TrendText value=moved text=moved_text />
                        <TrendText value=day_percent is_chip=true />
                        <span class="text-muted-foreground">"today"</span>
                    </p>
                </div>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=toggle>
                    <Show
                        when=move || is_running.get()
                        fallback=|| view! { <PlayIcon class="size-3.5" /> }
                    >
                        <PauseIcon class="size-3.5" />
                    </Show>
                    {move || pause_words_of(is_running.get())}
                </Button>
            </header>
            <div class=GRID>
                <Performance />
                <DayImpact lines=lines />
                <Panel title="Holdings" note=SIMULATED>
                    <SectorStrip lines=lines sector=sector />
                    <HoldingTable lines=lines sector=sector />
                </Panel>
                <MarginCard />
            </div>
        </div>
    }
}

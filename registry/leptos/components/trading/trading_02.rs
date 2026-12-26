use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{ChevronDownIcon, SlidersIcon};

use super::parts::market::{INTERVALS, Interval, candles_of, listing_of};
use super::parts::panel::{SIMULATED, SymbolCell};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::candle_chart::{Candle, CandleChart};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuSeparator,
    DropdownMenuTrigger,
};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{TrendText, figure_of};
use crate::components::ui::spinner::Spinner;

const SYMBOL: &str = "HLDN";

const CANDLES: usize = 160;

const LOAD_MS: u64 = 450;

const PERIODS: [usize; 3] = [10, 20, 50];

const CARD: &str = "bg-card hairline-ring ring-border flex w-full max-w-3xl min-w-0 flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const STAGE: &str = "relative transition-opacity duration-200 data-loading:opacity-40";

fn interval_segments() -> Vec<Segment> {
    INTERVALS
        .iter()
        .map(|interval| Segment::new(interval.id(), interval.id()))
        .collect()
}

fn with_period(periods: &[usize], period: usize, is_on: bool) -> Vec<usize> {
    PERIODS
        .into_iter()
        .filter(|candidate| {
            if *candidate == period {
                return is_on;
            }
            periods.contains(candidate)
        })
        .collect()
}

fn chart_label_of(interval: Interval) -> String {
    let words = interval.words();
    format!("{SYMBOL}, {words} candles")
}

fn interval_candles(interval: Interval) -> Vec<Candle> {
    candles_of(listing_of(SYMBOL), interval, CANDLES)
}

#[component]
pub fn Trading02() -> impl IntoView {
    let listing = listing_of(SYMBOL);
    let wanted = RwSignal::new(Interval::Day);
    let loaded = RwSignal::new(Interval::Day);
    let periods = RwSignal::new(vec![20_usize]);
    let shows_volume = RwSignal::new(true);
    let candles = Memo::new(move |_| interval_candles(loaded.get()));
    let is_loading = Memo::new(move |_| wanted.get() != loaded.get());

    Effect::new(move |_| {
        let next = wanted.get();
        let is_ready = next == loaded.get();
        if is_ready {
            return;
        }
        let timer = start_timeout(move || loaded.set(next), LOAD_MS);
        on_cleanup(move || timer.clear());
    });

    let interval_id = Signal::derive(move || wanted.get().id().to_string());
    let chart_label = Signal::derive(move || chart_label_of(loaded.get()));
    let period_item = move |period: usize| {
        let is_checked = Signal::derive(move || periods.with(|periods| periods.contains(&period)));
        let change = move |is_on: bool| {
            let next = periods.with_untracked(|periods| with_period(periods, period, is_on));
            periods.set(next);
        };
        view! {
            <DropdownMenuCheckboxItem checked=is_checked on_checked_change=change>
                {format!("Moving average {period}")}
            </DropdownMenuCheckboxItem>
        }
    };
    let data_loading = move || is_loading.get().then_some("true");
    let busy = move || is_loading.get().to_string();

    view! {
        <section aria-label="Price chart" class=CARD>
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="flex min-w-0 items-center gap-4">
                    <SymbolCell symbol=listing.symbol name=listing.name />
                    <span class="flex flex-col items-end tabular-nums">
                        <span class="text-base leading-5 font-semibold">
                            {figure_of(listing.price, 2)}
                        </span>
                        <TrendText value=listing.change() class="text-xs" />
                    </span>
                </div>
                <Badge variant=BadgeVariant::Secondary>{SIMULATED}</Badge>
            </div>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <Segments
                    value=interval_id
                    segments=interval_segments()
                    label="Candle interval"
                    on_value_change=move |id: String| wanted.set(Interval::from_id(&id))
                />
                <div class="flex items-center gap-2">
                    <Show when=move || is_loading.get()>
                        <Spinner class="size-4" label="Loading candles" />
                    </Show>
                    <DropdownMenu>
                        <DropdownMenuTrigger class=button_variants(
                            ButtonVariant::Outline,
                            ButtonSize::Sm,
                        )>
                            <SlidersIcon class="size-3.5" />
                            "Indicators"
                            <ChevronDownIcon class="text-muted-foreground size-3.5" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent class="min-w-48">
                            {PERIODS.into_iter().map(period_item).collect_view()}
                            <DropdownMenuSeparator />
                            <DropdownMenuCheckboxItem
                                checked=shows_volume
                                on_checked_change=move |is_on: bool| shows_volume.set(is_on)
                            >
                                "Volume"
                            </DropdownMenuCheckboxItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </div>
            </div>
            <div class=STAGE aria-busy=busy data-loading=data_loading>
                <CandleChart
                    candles=candles
                    label=chart_label
                    averages=periods
                    shows_volume=shows_volume
                />
            </div>
        </section>
    }
}

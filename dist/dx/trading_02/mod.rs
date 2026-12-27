use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{ChevronDownIcon, SlidersIcon};

use self::parts::market::{INTERVALS, Interval, candles_of, listing_of};
use self::parts::panel::{SIMULATED, SymbolCell};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::candle_chart::{Candle, CandleChart};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuSeparator,
    DropdownMenuTrigger,
};
use crate::components::segments::{Segment, Segments};
use crate::components::sparkline::{TrendText, figure_of};
use crate::components::spinner::Spinner;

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
pub fn Trading02() -> Element {
    let listing = listing_of(SYMBOL);
    let mut wanted = use_signal(|| Interval::Day);
    let mut loaded = use_signal(|| Interval::Day);
    let mut periods = use_signal(|| vec![20_usize]);
    let mut shows_volume = use_signal(|| true);
    let candles = use_memo(move || interval_candles(loaded()));
    let is_loading = wanted() != loaded();

    use_cleanup_effect(move || {
        let next = wanted();
        let is_ready = next == loaded();
        if is_ready {
            return;
        }
        let timer = start_timeout(move || loaded.set(next), LOAD_MS);
        on_cleanup(move || timer.clear());
    });

    rsx! {
        section { "aria-label": "Price chart", class: CARD,
            div { class: "flex flex-wrap items-center justify-between gap-3",
                div { class: "flex min-w-0 items-center gap-4",
                    SymbolCell { symbol: listing.symbol, name: listing.name }
                    span { class: "flex flex-col items-end tabular-nums",
                        span { class: "text-base leading-5 font-semibold", {figure_of(listing.price, 2)} }
                        TrendText { value: listing.change(), class: "text-xs" }
                    }
                }
                Badge { variant: BadgeVariant::Secondary, {SIMULATED} }
            }
            div { class: "flex flex-wrap items-center justify-between gap-2",
                Segments {
                    value: wanted().id(),
                    segments: interval_segments(),
                    label: "Candle interval",
                    on_value_change: move |id: String| wanted.set(Interval::from_id(&id)),
                }
                div { class: "flex items-center gap-2",
                    if is_loading {
                        Spinner { class: "size-4", label: "Loading candles" }
                    }
                    DropdownMenu {
                        DropdownMenuTrigger { class: button_variants(ButtonVariant::Outline, ButtonSize::Sm),
                            SlidersIcon { class: "size-3.5" }
                            "Indicators"
                            ChevronDownIcon { class: "text-muted-foreground size-3.5" }
                        }
                        DropdownMenuContent { class: "min-w-48",
                            for period in PERIODS {
                                DropdownMenuCheckboxItem {
                                    key: "{period}",
                                    checked: periods.read().contains(&period),
                                    on_checked_change: move |is_on: bool| {
                                        let next = with_period(&periods.peek(), period, is_on);
                                        periods.set(next);
                                    },
                                    "Moving average {period}"
                                }
                            }
                            DropdownMenuSeparator {}
                            DropdownMenuCheckboxItem {
                                checked: shows_volume(),
                                on_checked_change: move |is_on: bool| shows_volume.set(is_on),
                                "Volume"
                            }
                        }
                    }
                }
            }
            div {
                class: STAGE,
                "aria-busy": "{is_loading}",
                "data-loading": is_loading.then_some("true"),
                CandleChart {
                    candles: candles(),
                    label: chart_label_of(loaded()),
                    averages: periods(),
                    shows_volume: shows_volume(),
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

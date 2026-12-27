use leptos::prelude::*;

use super::live::Quote;
use super::market::{Interval, Listing, candles_of};
use super::panel::{FigureRow, ILLUSTRATIVE, Panel, SIMULATED};
use crate::components::ui::sparkline::{compact_of, figure_of, money_of};

const RAIL: &str = "bg-foreground/[0.08] relative h-1.5 w-full rounded-full";

const MARK: &str = "bg-foreground ring-card absolute top-1/2 left-0 size-3 -translate-1/2 rounded-full ring-2 transition-[left] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Extent {
    low: f64,
    high: f64,
}

impl Extent {
    fn holding(self, price: f64) -> Self {
        Self {
            low: self.low.min(price),
            high: self.high.max(price),
        }
    }
}

fn extent_of(listing: &Listing, interval: Interval, count: usize) -> Extent {
    let candles = candles_of(listing, interval, count);
    let start = Extent {
        low: listing.price,
        high: listing.price,
    };
    let mut extent = start;
    for candle in candles {
        extent = extent.holding(candle.low);
        extent = extent.holding(candle.high);
    }
    extent
}

fn mark_style_of(extent: Extent, price: f64) -> String {
    let span = (extent.high - extent.low).max(0.01);
    let left = (price - extent.low) / span * 100.0;
    format!("left:{left:.2}%")
}

fn range_words_of(extent: Extent, price: f64) -> String {
    let low = figure_of(extent.low, 2);
    let high = figure_of(extent.high, 2);
    let price = figure_of(price, 2);
    format!("From {low} to {high}, now {price}")
}

fn worth_of(listing: &Listing, price: f64) -> String {
    let shares = listing.volume * 42.0;
    let worth = compact_of(shares * price);
    format!("${worth}")
}

fn earnings_of(listing: &Listing) -> f64 {
    let ratio = 14.0 + f64::from(listing.seed % 17);
    listing.previous / ratio
}

pub fn about_of(symbol: &str) -> &'static str {
    match symbol {
        "KAIO" => "Builds cranes and carts that work a port without a driver.",
        "LMRA" => "Grinds lenses for hospital scanners and film cameras.",
        "ORTL" => "Runs small satellites that carry calls for ships and farms.",
        "NVRA" => "Owns wind farms and the lines that bring their power to town.",
        "FRNW" => "Makes bread, soup and ready meals for grocers.",
        "SLTA" => "Sells home tests and the service that reads them.",
        "QLLN" => "Turns old boxes into new paper at four mills.",
        "TDWL" => "Moves containers along the coast on short routes.",
        "BRKN" => "Builds and repairs small wooden houses.",
        _ => "Makes rail wagons and the brakes that stop them.",
    }
}

#[component]
fn RangeBar(
    label: &'static str,
    #[prop(into)] extent: Signal<Extent>,
    #[prop(into)] price: Signal<f64>,
) -> impl IntoView {
    let shown = Memo::new(move |_| extent.get().holding(price.get()));
    view! {
        <div class="flex flex-col gap-2">
            <div class="flex justify-between text-xs tabular-nums">
                <span class="text-muted-foreground">
                    {move || figure_of(shown.get().low, 2)}
                </span>
                <span class="font-medium">{label}</span>
                <span class="text-muted-foreground">
                    {move || figure_of(shown.get().high, 2)}
                </span>
            </div>
            <div
                role="img"
                aria-label=move || range_words_of(shown.get(), price.get())
                class=RAIL
            >
                <span class=MARK style=move || mark_style_of(shown.get(), price.get())></span>
            </div>
        </div>
    }
}

#[component]
pub fn Facts(#[prop(into)] quote: Signal<Quote>) -> impl IntoView {
    let listing = Memo::new(move |_| quote.get().listing);
    let price = Signal::derive(move || quote.get().price);
    let day = Memo::new(move |_| extent_of(listing.get(), Interval::FiveMinutes, 78));
    let year = Memo::new(move |_| extent_of(listing.get(), Interval::Week, 52));
    view! {
        <Panel title="Key figures" note=SIMULATED>
            <div class="grid gap-x-8 gap-y-4 px-4 pb-4 @xl:grid-cols-2">
                <RangeBar label="Today" extent=day price=price />
                <RangeBar label="52 weeks" extent=year price=price />
                <dl class="flex flex-col">
                    <FigureRow label="Previous close">
                        {move || figure_of(listing.get().previous, 2)}
                    </FigureRow>
                    <FigureRow label="Volume">
                        {move || compact_of(listing.get().volume)}
                    </FigureRow>
                </dl>
                <dl class="flex flex-col">
                    <FigureRow label="Company worth">
                        {move || worth_of(listing.get(), price.get())}
                    </FigureRow>
                    <FigureRow label="Earned per share">
                        {move || money_of(earnings_of(listing.get()))}
                    </FigureRow>
                </dl>
            </div>
        </Panel>
    }
}

#[component]
pub fn About(#[prop(into)] listing: Signal<&'static Listing>) -> impl IntoView {
    let title = Signal::derive(move || format!("About {}", listing.get().name));
    view! {
        <Panel title=title note=ILLUSTRATIVE>
            <p class="text-muted-foreground px-4 pb-4 text-[13px] leading-5 text-pretty">
                {move || about_of(listing.get().symbol)}
            </p>
        </Panel>
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, PlusIcon};

use self::parts::market::{LISTINGS, Listing, day_values_of, listing_of};
use self::parts::panel::{SIMULATED, SymbolCell};
use crate::components::animated_size::AnimatedSize;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::sparkline::{Sparkline, TrendText, figure_of};

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-md overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const COMMAND: &str = "h-auto rounded-none bg-transparent";

const ITEM: &str = "h-11 gap-3";

const PREVIEW: &str = "bg-foreground/[0.025] flex items-center gap-3 px-4 py-3";

const SECTORS: [&str; 6] = [
    "Technology",
    "Industrials",
    "Consumer",
    "Energy",
    "Health",
    "Materials",
];

const KEPT_RECENT: usize = 3;

fn search_value_of(prefix: &str, listing: &Listing) -> String {
    let symbol = listing.symbol;
    let name = listing.name;
    let sector = listing.sector;
    format!("{prefix} {symbol} {name} {sector}")
}

fn listings_in(sector: &str) -> Vec<&'static Listing> {
    LISTINGS
        .iter()
        .filter(|listing| listing.sector == sector)
        .collect()
}

fn with_recent(recent: &[&'static str], symbol: &'static str) -> Vec<&'static str> {
    let mut next = vec![symbol];
    for known in recent {
        if *known != symbol {
            next.push(*known);
        }
    }
    next.truncate(KEPT_RECENT);
    next
}

fn toggled(watched: &[&'static str], symbol: &'static str) -> Vec<&'static str> {
    let mut next = watched.to_vec();
    if next.contains(&symbol) {
        next.retain(|known| *known != symbol);
    } else {
        next.push(symbol);
    }
    next
}

fn watch_words_of(is_watched: bool) -> &'static str {
    if is_watched {
        return "Watching";
    }
    "Watch"
}

#[component]
fn ListingItem(
    prefix: &'static str,
    symbol: &'static str,
    on_pick: EventHandler<&'static str>,
) -> Element {
    let listing = listing_of(symbol);
    rsx! {
        CommandItem {
            value: search_value_of(prefix, listing),
            class: ITEM,
            on_select: move |_: String| on_pick.call(symbol),
            SymbolCell { symbol, name: listing.name }
            span { class: "ms-auto flex items-center gap-3 tabular-nums",
                {figure_of(listing.price, 2)}
                TrendText { value: listing.change(), class: "w-16 justify-end text-xs" }
            }
        }
    }
}

#[component]
pub fn Trading13() -> Element {
    let mut query = use_signal(String::new);
    let mut recent = use_signal(|| vec!["KAIO", "TDWL"]);
    let mut watched = use_signal(|| vec!["HLDN"]);
    let mut picked = use_signal(|| "KAIO");
    let shown = listing_of(picked());
    let is_watched = watched.read().contains(&picked());
    let pick = move |symbol: &'static str| {
        let next = with_recent(&recent.peek(), symbol);
        recent.set(next);
        picked.set(symbol);
    };
    rsx! {
        section { "aria-label": "Symbol search", class: CARD,
            Command { label: "Find a symbol", class: COMMAND,
                CommandInput {
                    value: query(),
                    on_value_change: move |next: String| query.set(next),
                    placeholder: "Symbol, company or sector",
                    "aria-label": "Find a symbol",
                }
                AnimatedSize {
                    CommandList { class: "max-h-80",
                        CommandEmpty { class: "flex flex-col items-center gap-3 py-8",
                            span { "Nothing matches “{query}”" }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| query.set(String::new()),
                                "Clear the search"
                            }
                        }
                        if query.read().is_empty() {
                            CommandGroup { heading: "Recent",
                                for symbol in recent() {
                                    ListingItem {
                                        key: "{symbol}",
                                        prefix: "Recent",
                                        symbol,
                                        on_pick: pick,
                                    }
                                }
                            }
                        }
                        for sector in SECTORS {
                            CommandGroup { key: "{sector}", heading: sector,
                                for listing in listings_in(sector) {
                                    ListingItem {
                                        key: "{listing.symbol}",
                                        prefix: "All",
                                        symbol: listing.symbol,
                                        on_pick: pick,
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: PREVIEW,
                div { class: "min-w-0 flex-1",
                    p { class: "truncate text-[13px] font-medium", "{shown.name}" }
                    p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs",
                        "{shown.sector}"
                        Badge { variant: BadgeVariant::Outline, {SIMULATED} }
                    }
                }
                Sparkline {
                    values: day_values_of(shown, 32),
                    label: "{shown.symbol} today",
                    class: "w-20 shrink-0 max-sm:hidden",
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    class: "min-w-24 shrink-0",
                    aria_pressed: is_watched,
                    onclick: move |_| {
                        let next = toggled(&watched.peek(), picked());
                        watched.set(next);
                    },
                    if is_watched {
                        CheckIcon { class: "text-success-foreground size-3.5" }
                    } else {
                        PlusIcon { class: "size-3.5" }
                    }
                    {watch_words_of(is_watched)}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{EyeIcon, PauseIcon, PlayIcon, XIcon};

use self::parts::live::{flash_class_of, use_live_board};
use self::parts::market::{LISTINGS, Listing, day_values_of};
use self::parts::panel::{Panel, SIMULATED, SymbolCell};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};
use crate::components::sparkline::{Sparkline, TrendText, figure_of};

const SPARK_POINTS: usize = 32;

const ROW: &str = "group/row hover:bg-foreground/[0.03] relative grid h-14 grid-cols-[minmax(0,1fr)_5.5rem_1.75rem] @xs:grid-cols-[minmax(0,1fr)_4.5rem_5.5rem_1.75rem] items-center gap-3 rounded-md px-2 transition-colors duration-150";

const REMOVE: &str = "text-muted-foreground opacity-100 transition-opacity duration-150 sm:opacity-0 sm:group-focus-within/row:opacity-100 sm:group-hover/row:opacity-100";

const EMPTY: &str = "flex h-56 flex-col items-center justify-center gap-3 px-6 text-center transition-opacity duration-200 starting:opacity-0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    All,
    Rising,
    Falling,
}

fn shown_id_of(shown: Shown) -> &'static str {
    match shown {
        Shown::All => "all",
        Shown::Rising => "rising",
        Shown::Falling => "falling",
    }
}

fn shown_from(id: &str) -> Shown {
    match id {
        "rising" => Shown::Rising,
        "falling" => Shown::Falling,
        _ => Shown::All,
    }
}

fn filters() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("rising", "Rising"),
        Segment::new("falling", "Falling"),
    ]
}

fn is_shown(shown: Shown, change: f64) -> bool {
    match shown {
        Shown::All => true,
        Shown::Rising => change > 0.0,
        Shown::Falling => change < 0.0,
    }
}

fn first_symbols() -> Vec<&'static str> {
    LISTINGS
        .iter()
        .take(6)
        .map(|listing| listing.symbol)
        .collect()
}

fn empty_words_of(has_symbols: bool) -> &'static str {
    if has_symbols {
        return "No symbol moves that way right now";
    }
    "Your watchlist is empty"
}

fn pause_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Pause live prices";
    }
    "Resume live prices"
}

#[component]
fn WatchRow(
    listing: &'static Listing,
    price: f64,
    change: f64,
    flash: &'static str,
    on_remove: EventHandler<&'static str>,
) -> Element {
    let values = use_hook(|| day_values_of(listing, SPARK_POINTS));
    let symbol = listing.symbol;
    rsx! {
        li { class: ROW,
            SymbolCell { symbol, name: listing.name }
            Sparkline { values, label: "{symbol} today", is_area: true, class: "hidden @xs:block" }
            span { class: "flex flex-col items-end gap-0.5 text-[13px] tabular-nums",
                span { class: cn(&["px-1 font-medium", flash]), {figure_of(price, 2)} }
                TrendText { value: change, class: "px-1 text-xs" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: REMOVE,
                aria_label: "Remove {symbol} from the watchlist",
                onclick: move |_| on_remove.call(symbol),
                XIcon { class: "size-3.5" }
            }
        }
    }
}

#[component]
pub fn Trading01() -> Element {
    let mut is_running = use_signal(|| true);
    let board = use_live_board(is_running);
    let mut symbols = use_signal(first_symbols);
    let mut shown = use_signal(|| Shown::All);
    let mut spoken = use_signal(String::new);
    let live = board();
    let rows: Vec<&'static str> = symbols()
        .into_iter()
        .filter(|symbol| is_shown(shown(), live.quote(symbol).change()))
        .collect();
    let has_symbols = !symbols.read().is_empty();
    let remove = move |symbol: &'static str| {
        symbols.write().retain(|kept| *kept != symbol);
        spoken.set(format!("{symbol} removed from the watchlist"));
    };
    let restore = move |_: MouseEvent| {
        symbols.set(first_symbols());
        shown.set(Shown::All);
        spoken.set("Watchlist restored".to_string());
    };

    rsx! {
        Panel {
            title: "Watchlist",
            note: SIMULATED,
            class: "max-w-md",
            actions: rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: pause_label_of(is_running()),
                    onclick: move |_| is_running.toggle(),
                    if is_running() {
                        PauseIcon {}
                    } else {
                        PlayIcon {}
                    }
                }
            },
            div { class: "px-4 pb-2",
                Segments {
                    value: shown_id_of(shown()),
                    segments: filters(),
                    label: "Symbols shown",
                    class: "w-full",
                    on_value_change: move |id: String| shown.set(shown_from(&id)),
                }
            }
            if rows.is_empty() {
                div { class: EMPTY,
                    span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                        EyeIcon { class: "size-4" }
                    }
                    p { class: "text-[13px] font-medium", {empty_words_of(has_symbols)} }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: restore,
                        "Show the starting list"
                    }
                }
            } else {
                ul { class: "@container flex flex-col px-2 pb-2",
                    for symbol in rows {
                        WatchRow {
                            key: "{symbol}",
                            listing: live.quote(symbol).listing,
                            price: live.price(symbol),
                            change: live.quote(symbol).change(),
                            flash: flash_class_of(live.fresh_trend(symbol)),
                            on_remove: remove,
                        }
                    }
                }
            }
            LiveRegion { message: spoken() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

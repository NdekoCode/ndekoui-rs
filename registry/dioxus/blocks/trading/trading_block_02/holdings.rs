use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::live::Board;
use super::market::{Listing, day_values_of};
use super::panel::SymbolCell;
use crate::components::ui::sparkline::{
    Sparkline, TrendText, figure_of, money_of, percent_change_of, signed_money_of,
};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

const WIDE: &str = "hidden text-end tabular-nums @2xl:table-cell";

const TABLE_SCROLLER: &str = "overflow-x-auto outline-none focus-visible:ring-ring/25 focus-visible:ring-[3px] focus-visible:ring-inset [&>[data-slot=table-container]]:overflow-visible";

const SHARE_TRACK: &str =
    "bg-foreground/[0.06] relative block h-1 w-16 overflow-hidden rounded-full";

const SHARE_FILL: &str = "bg-foreground/45 absolute inset-0 origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

const LEGEND: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.04] aria-pressed:bg-foreground/[0.07] inline-flex h-8 cursor-pointer items-center gap-2 rounded-md px-2 text-[13px] tabular-nums outline-none transition-[background-color,opacity] duration-150 focus-visible:ring-[3px] data-dimmed:opacity-50";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Holding {
    pub symbol: &'static str,
    pub quantity: f64,
    pub cost: f64,
}

pub const HOLDINGS: [Holding; 7] = [
    Holding {
        symbol: "KAIO",
        quantity: 120.0,
        cost: 71.85,
    },
    Holding {
        symbol: "HLDN",
        quantity: 58.0,
        cost: 162.4,
    },
    Holding {
        symbol: "LMRA",
        quantity: 30.0,
        cost: 252.1,
    },
    Holding {
        symbol: "SLTA",
        quantity: 44.0,
        cost: 118.6,
    },
    Holding {
        symbol: "NVRA",
        quantity: 95.0,
        cost: 60.2,
    },
    Holding {
        symbol: "FRNW",
        quantity: 110.0,
        cost: 41.1,
    },
    Holding {
        symbol: "TDWL",
        quantity: 85.0,
        cost: 33.4,
    },
];

const SECTORS: [(&str, &str); 5] = [
    ("Technology", "var(--series-1)"),
    ("Industrials", "var(--series-2)"),
    ("Health", "var(--series-3)"),
    ("Energy", "var(--series-4)"),
    ("Consumer", "var(--series-5)"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub listing: &'static Listing,
    pub quantity: f64,
    pub cost: f64,
    pub price: f64,
}

impl Line {
    pub fn value(&self) -> f64 {
        self.quantity * self.price
    }

    pub fn profit(&self) -> f64 {
        self.quantity * (self.price - self.cost)
    }

    pub fn moved_today(&self) -> f64 {
        self.quantity * (self.price - self.listing.previous)
    }
}

pub fn line_of(holding: &Holding, board: &Board) -> Line {
    let quote = board.quote(holding.symbol);
    Line {
        listing: quote.listing,
        quantity: holding.quantity,
        cost: holding.cost,
        price: quote.price,
    }
}

pub fn lines_of(board: &Board) -> Vec<Line> {
    HOLDINGS
        .iter()
        .map(|holding| line_of(holding, board))
        .collect()
}

pub fn total_of(lines: &[Line], read: fn(&Line) -> f64) -> f64 {
    let mut total = 0.0;
    for line in lines {
        total += read(line);
    }
    total
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct SectorShare {
    name: &'static str,
    color: &'static str,
    percent: f64,
}

fn sector_share_of(lines: &[Line], name: &'static str, color: &'static str) -> SectorShare {
    let whole = total_of(lines, Line::value).max(1.0);
    let mut value = 0.0;
    for line in lines {
        if line.listing.sector == name {
            value += line.value();
        }
    }
    SectorShare {
        name,
        color,
        percent: value / whole * 100.0,
    }
}

fn is_listed(line: &Line, sector: Option<&'static str>) -> bool {
    sector.is_none_or(|sector| line.listing.sector == sector)
}

fn is_dimmed(name: &str, sector: Option<&'static str>) -> bool {
    sector.is_some_and(|sector| sector != name)
}

fn next_sector_of(sector: Option<&'static str>, pressed: &'static str) -> Option<&'static str> {
    if sector == Some(pressed) {
        return None;
    }
    Some(pressed)
}

fn slice_style_of(share: &SectorShare) -> String {
    let percent = share.percent;
    let color = share.color;
    format!("width:{percent:.2}%;background-color:{color}")
}

fn dot_style_of(share: &SectorShare) -> String {
    let color = share.color;
    format!("background-color:{color}")
}

fn slice_class_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "h-full opacity-30 transition-opacity duration-200";
    }
    "h-full transition-opacity duration-200"
}

fn fill_style_of(share: f64) -> String {
    format!("transform:scaleX({share:.3})")
}

#[component]
pub fn SectorStrip(
    lines: Vec<Line>,
    sector: Option<&'static str>,
    on_sector: EventHandler<Option<&'static str>>,
) -> Element {
    let shares = SECTORS.map(|(name, color)| sector_share_of(&lines, name, color));
    rsx! {
        div { class: "flex flex-col gap-2 px-4 pb-3",
            div { "aria-hidden": "true", class: "flex h-2.5 w-full gap-0.5 overflow-hidden rounded-full",
                for share in shares {
                    span {
                        key: "{share.name}",
                        class: slice_class_of(is_dimmed(share.name, sector)),
                        style: slice_style_of(&share),
                    }
                }
            }
            div { role: "group", "aria-label": "Show one sector", class: "-mx-2 flex flex-wrap gap-0.5",
                for share in shares {
                    button {
                        key: "{share.name}",
                        r#type: "button",
                        "aria-pressed": "{sector == Some(share.name)}",
                        "data-dimmed": is_dimmed(share.name, sector).then_some("true"),
                        class: LEGEND,
                        onclick: move |_| on_sector.call(next_sector_of(sector, share.name)),
                        span { "aria-hidden": "true", class: "size-2 rounded-full", style: dot_style_of(&share) }
                        "{share.name}"
                        span { class: "text-muted-foreground", "{share.percent:.0}%" }
                    }
                }
            }
        }
    }
}

#[component]
fn HoldingRow(line: Line, whole: f64) -> Element {
    let listing = line.listing;
    let share = line.value() / whole.max(1.0);
    let percent = share * 100.0;
    let profit = line.profit();
    rsx! {
        TableRow {
            TableCell { class: "max-w-32 @md:max-w-40",
                SymbolCell { symbol: listing.symbol, name: listing.name }
            }
            TableCell { class: "hidden w-28 @3xl:table-cell",
                Sparkline { values: day_values_of(listing, 28), label: "{listing.symbol} today" }
            }
            TableCell { class: WIDE, {figure_of(line.price, 2)} }
            TableCell { class: WIDE, {figure_of(line.quantity, 0)} }
            TableCell { class: "hidden @2xl:table-cell",
                span { class: "flex items-center justify-end gap-2 tabular-nums",
                    span { "aria-hidden": "true", class: SHARE_TRACK,
                        span { class: SHARE_FILL, style: fill_style_of(share) }
                    }
                    "{percent:.1}%"
                }
            }
            TableCell { class: "text-end font-medium tabular-nums", {money_of(line.value())} }
            TableCell { class: "text-end",
                span { class: "flex flex-col items-end",
                    TrendText { value: profit, text: signed_money_of(profit) }
                    TrendText {
                        value: percent_change_of(line.cost, line.price),
                        class: "text-xs [&_svg]:hidden",
                    }
                }
            }
        }
    }
}

#[component]
pub fn HoldingTable(lines: Vec<Line>, sector: Option<&'static str>) -> Element {
    let whole = total_of(&lines, Line::value);
    rsx! {
        div { role: "group", tabindex: "0", aria_label: "Holdings", class: TABLE_SCROLLER,
            Table {
                TableHeader {
                    TableRow { class: "hover:bg-transparent",
                        TableHead { "Symbol" }
                        TableHead { class: "hidden @3xl:table-cell", "Today" }
                        TableHead { class: cn(&[WIDE, "font-medium"]), "Last" }
                        TableHead { class: cn(&[WIDE, "font-medium"]), "Shares" }
                        TableHead { class: cn(&[WIDE, "font-medium"]), "Part of total" }
                        TableHead { class: "text-end", "Value" }
                        TableHead { class: "text-end", "Profit" }
                    }
                }
                TableBody {
                    for line in lines.into_iter().filter(|line| is_listed(line, sector)) {
                        HoldingRow { key: "{line.listing.symbol}", line, whole }
                    }
                }
            }
        }
    }
}

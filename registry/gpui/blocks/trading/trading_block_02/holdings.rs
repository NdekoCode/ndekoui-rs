use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::sparkline::{
    Sparkline, TrendText, figure_of, money_of, percent_change_of, signed_money_of,
};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::live::Board;
use super::market::{Listing, day_values_of};
use super::panel::SymbolCell;

fn wide_look() -> Look {
    Look::new()
        .hidden()
        .text_right()
        .tabular()
        .at_container(px(672.0), |look| look.block())
}

fn table_scroller_look() -> Look {
    Look::new()
        .overflow_x_scroll()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
        .descendants("slot=table-container", |look| look.overflow_visible())
}

fn share_track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .relative()
        .block()
        .h_1()
        .w_16()
        .overflow_hidden()
        .rounded_full()
}

fn share_fill_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.45))
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn legend_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .tabular()
        .transition(Moves::COLORS | Moves::OPACITY, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.07))
        })
        .when_data("dimmed", |look| look.opacity(0.5))
}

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

fn slice_style_of(share: &SectorShare) -> Look {
    let percent = share.percent;
    let color = share.color;
    Look::new()
        .w(relative(percent as f32 / 100.0))
        .bg(css_color(color))
}

fn dot_style_of(share: &SectorShare) -> Look {
    let color = share.color;
    Look::new().bg(css_color(color))
}

fn slice_look_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new()
            .h_full()
            .opacity(0.3)
            .transition(Moves::OPACITY, 200, Curve::Default);
    }
    Look::new()
        .h_full()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn fill_style_of(share: f64) -> Look {
    Look::new().scale_x(share as f32)
}

pub struct SectorStrip {
    key: Key,
    lines: Vec<Line>,
    sector: Option<&'static str>,
    on_sector: EventHandler<Option<&'static str>>,
}

component!(SectorStrip);

#[allow(dead_code)]
impl SectorStrip {
    #[track_caller]
    pub fn new(lines: Vec<Line>) -> Self {
        Self {
            key: Key::here(),
            lines,
            sector: None,
            on_sector: Callback::new(|_| {}),
        }
    }

    pub fn sector(mut self, sector: &'static str) -> Self {
        self.sector = Some(sector);
        self
    }

    pub fn on_sector(mut self, on_sector: impl Fn(Option<&'static str>) + 'static) -> Self {
        self.on_sector = Callback::new(on_sector);
        self
    }
}

impl RenderOnce for SectorStrip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lines,
            sector,
            on_sector,
            ..
        } = self;

        let shares = SECTORS.map(|(name, color)| sector_share_of(&lines, name, color));
        div()
            .look(Look::new().flex().flex_col().gap_2().px_4().pb_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_2p5()
                            .w_full()
                            .gap_0p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true)
                    .children(shares.into_iter().map(|share| {
                        div().id(share.name).look(cn([
                            slice_look_of(is_dimmed(share.name, sector)),
                            slice_style_of(&share),
                        ]))
                    })),
            )
            .child(
                div()
                    .look(Look::new().mx_neg_2().flex().flex_wrap().gap_0p5())
                    .role(Role::Group)
                    .aria_label("Show one sector")
                    .children(shares.into_iter().map(|share| {
                        html::button()
                            .key(share.name)
                            .look(legend_look())
                            .aria_pressed(sector == Some(share.name))
                            .data("dimmed", is_dimmed(share.name, sector))
                            .data("dimmed=true", is_dimmed(share.name, sector))
                            .on_click({
                                let on_sector = on_sector.clone();
                                let sector = sector.clone();
                                let share = share.clone();
                                move |_| on_sector.call(next_sector_of(sector, share.name))
                            })
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().size_2().rounded_full(),
                                        dot_style_of(&share),
                                    ]))
                                    .data("aria-hidden", true),
                            )
                            .child(share.name)
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(format!("{:.0}%", share.percent)),
                            )
                    })),
            )
    }
}

struct HoldingRow {
    key: Key,
    line: Line,
    whole: f64,
}

component!(HoldingRow);

impl HoldingRow {
    #[track_caller]
    pub fn new(line: Line) -> Self {
        Self {
            key: Key::here(),
            line,
            whole: 0.0,
        }
    }

    pub fn whole(mut self, whole: f64) -> Self {
        self.whole = whole;
        self
    }
}

impl RenderOnce for HoldingRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { line, whole, .. } = self;

        let listing = line.listing;
        let share = line.value() / whole.max(1.0);
        let percent = share * 100.0;
        let profit = line.profit();
        TableRow::new()
            .child(
                TableCell::new()
                    .look(
                        Look::new()
                            .max_w_32()
                            .at_container(px(448.0), |look| look.max_w_40()),
                    )
                    .child(SymbolCell::new().symbol(listing.symbol).name(listing.name)),
            )
            .child(
                TableCell::new()
                    .look(
                        Look::new()
                            .hidden()
                            .w(rems(7.0))
                            .at_container(px(768.0), |look| look.block()),
                    )
                    .child(
                        Sparkline::new()
                            .values(day_values_of(listing, 28))
                            .label(format!("{} today", listing.symbol)),
                    ),
            )
            .child(
                TableCell::new()
                    .look(wide_look())
                    .child(figure_of(line.price, 2)),
            )
            .child(
                TableCell::new()
                    .look(wide_look())
                    .child(figure_of(line.quantity, 0)),
            )
            .child(
                TableCell::new()
                    .look(
                        Look::new()
                            .hidden()
                            .at_container(px(672.0), |look| look.block()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .gap_2()
                                    .tabular(),
                            )
                            .child(
                                div()
                                    .look(share_track_look())
                                    .data("aria-hidden", true)
                                    .child(
                                        div().look(cn([share_fill_look(), fill_style_of(share)])),
                                    ),
                            )
                            .child(format!("{percent:.1}%")),
                    ),
            )
            .child(
                TableCell::new()
                    .look(
                        Look::new()
                            .text_right()
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(money_of(line.value())),
            )
            .child(
                TableCell::new().look(Look::new().text_right()).child(
                    div()
                        .look(Look::new().flex().flex_col().items_end())
                        .child(TrendText::new().value(profit).text(signed_money_of(profit)))
                        .child(
                            TrendText::new()
                                .look(
                                    Look::new()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .svg_look(|look| look.hidden()),
                                )
                                .value(percent_change_of(line.cost, line.price)),
                        ),
                ),
            )
    }
}

pub struct HoldingTable {
    key: Key,
    lines: Vec<Line>,
    sector: Option<&'static str>,
}

component!(HoldingTable);

#[allow(dead_code)]
impl HoldingTable {
    #[track_caller]
    pub fn new(lines: Vec<Line>) -> Self {
        Self {
            key: Key::here(),
            lines,
            sector: None,
        }
    }

    pub fn sector(mut self, sector: &'static str) -> Self {
        self.sector = Some(sector);
        self
    }
}

impl RenderOnce for HoldingTable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { lines, sector, .. } = self;

        let whole = total_of(&lines, Line::value);
        html::tag()
            .look(table_scroller_look())
            .role(Role::Group)
            .tabindex(0)
            .aria_label("Holdings")
            .child(
                Table::new()
                    .child(
                        TableHeader::new().child(
                            TableRow::new()
                                .look(Look::new().hover(|look| look.bg(transparent_black())))
                                .child(TableHead::new().child("Symbol"))
                                .child(
                                    TableHead::new()
                                        .look(
                                            Look::new()
                                                .hidden()
                                                .at_container(px(768.0), |look| look.block()),
                                        )
                                        .child("Today"),
                                )
                                .child(
                                    TableHead::new()
                                        .look(cn([
                                            wide_look(),
                                            Look::new().font_weight(FontWeight::MEDIUM),
                                        ]))
                                        .child("Last"),
                                )
                                .child(
                                    TableHead::new()
                                        .look(cn([
                                            wide_look(),
                                            Look::new().font_weight(FontWeight::MEDIUM),
                                        ]))
                                        .child("Shares"),
                                )
                                .child(
                                    TableHead::new()
                                        .look(cn([
                                            wide_look(),
                                            Look::new().font_weight(FontWeight::MEDIUM),
                                        ]))
                                        .child("Part of total"),
                                )
                                .child(
                                    TableHead::new()
                                        .look(Look::new().text_right())
                                        .child("Value"),
                                )
                                .child(
                                    TableHead::new()
                                        .look(Look::new().text_right())
                                        .child("Profit"),
                                ),
                        ),
                    )
                    .child(
                        TableBody::new().children(
                            lines
                                .into_iter()
                                .filter(|line| is_listed(line, sector))
                                .map(|line| {
                                    HoldingRow::new(line).key(line.listing.symbol).whole(whole)
                                }),
                        ),
                    ),
            )
    }
}

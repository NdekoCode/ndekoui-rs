use gpui::ClickEvent;
use ndekoui_gpui::icons::{BriefcaseIcon, ChevronDownIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, toast};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sparkline::{
    TrendText, figure_of, money_of, percent_change_of, signed_money_of,
};
use crate::components::ui::table::{
    Table, TableBody, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};

use super::parts::live::{Board, use_live_board};
use super::parts::panel::{Panel, SIMULATED, SymbolCell};

fn sort_button_look() -> Look {
    Look::new()
        .group("sort")
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_sm)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn sort_icon_look() -> Look {
    Look::new()
        .size_3()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::Default)
}

fn wide_cell_look() -> Look {
    Look::new()
        .hidden()
        .text_right()
        .tabular()
        .at_container(px(576.0), |look| look.block())
}

fn empty_look() -> Look {
    Look::new()
        .flex()
        .h_64()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .px_6()
        .text_center()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Holding {
    symbol: &'static str,
    quantity: f64,
    cost: f64,
}

const HOLDINGS: [Holding; 5] = [
    Holding {
        symbol: "HLDN",
        quantity: 40.0,
        cost: 162.4,
    },
    Holding {
        symbol: "KAIO",
        quantity: 120.0,
        cost: 71.85,
    },
    Holding {
        symbol: "ORTL",
        quantity: 65.0,
        cost: 88.2,
    },
    Holding {
        symbol: "FRNW",
        quantity: 210.0,
        cost: 41.1,
    },
    Holding {
        symbol: "SLTA",
        quantity: 28.0,
        cost: 118.6,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SortKey {
    Symbol,
    Value,
    Profit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sort {
    key: SortKey,
    is_descending: bool,
}

const FIRST_SORT: Sort = Sort {
    key: SortKey::Value,
    is_descending: true,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Position {
    holding: Holding,
    name: &'static str,
    price: f64,
}

impl Position {
    fn value(&self) -> f64 {
        self.holding.quantity * self.price
    }

    fn paid(&self) -> f64 {
        self.holding.quantity * self.holding.cost
    }

    fn profit(&self) -> f64 {
        self.value() - self.paid()
    }

    fn percent(&self) -> f64 {
        percent_change_of(self.holding.cost, self.price)
    }
}

fn first_holdings() -> Vec<Holding> {
    HOLDINGS.to_vec()
}

fn position_of(holding: &Holding, board: &Board) -> Position {
    let quote = board.quote(holding.symbol);
    Position {
        holding: *holding,
        name: quote.listing.name,
        price: quote.price,
    }
}

fn sorted_positions_of(holdings: &[Holding], board: &Board, sort: Sort) -> Vec<Position> {
    let mut positions: Vec<Position> = holdings
        .iter()
        .map(|holding| position_of(holding, board))
        .collect();
    positions.sort_by(|left, right| match sort.key {
        SortKey::Symbol => left.holding.symbol.cmp(right.holding.symbol),
        SortKey::Value => left.value().total_cmp(&right.value()),
        SortKey::Profit => left.profit().total_cmp(&right.profit()),
    });
    if sort.is_descending {
        positions.reverse();
    }
    positions
}

fn total_of(positions: &[Position], read: fn(&Position) -> f64) -> f64 {
    let mut total = 0.0;
    for position in positions {
        total += read(position);
    }
    total
}

fn next_sort_of(sort: Sort, key: SortKey) -> Sort {
    if sort.key == key {
        return Sort {
            key,
            is_descending: !sort.is_descending,
        };
    }
    let is_descending = key != SortKey::Symbol;
    Sort { key, is_descending }
}

fn sort_icon_look_of(sort: Sort, key: SortKey) -> Look {
    if sort.key != key {
        return cn([
            sort_icon_look(),
            Look::new()
                .opacity(0.0)
                .group_hover("sort", |look| look.opacity(0.5)),
        ]);
    }
    if sort.is_descending {
        return cn([sort_icon_look(), Look::new().opacity(1.0)]);
    }
    cn([sort_icon_look(), Look::new().rotate(180.0).opacity(1.0)])
}

fn close_words_of(position: &Position) -> String {
    let quantity = figure_of(position.holding.quantity, 0);
    let symbol = position.holding.symbol;
    let price = figure_of(position.price, 2);
    let profit = signed_money_of(position.profit());
    format!("Sells {quantity} {symbol} near {price}. That books {profit} before fees.")
}

struct SortHead {
    key: Key,
    label: &'static str,
    sort_key: SortKey,
    sort: Signal<Sort>,
    look: Look,
}

component!(SortHead);

impl SortHead {
    #[track_caller]
    pub fn new(sort_key: SortKey, sort: Signal<Sort>) -> Self {
        Self {
            key: Key::here(),
            label: "",
            sort_key,
            sort,
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SortHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            sort_key,
            sort,
            look,
            ..
        } = self;

        let sort = sort;
        TableHead::new().look(look).child(
            html::button()
                .look(sort_button_look())
                .on_click({
                    let sort = sort.clone();
                    let sort_key = sort_key.clone();
                    move |_| {
                        let next = next_sort_of(sort(), sort_key);
                        sort.set(next);
                    }
                })
                .child(label)
                .child(ChevronDownIcon::new().look(sort_icon_look_of(sort(), sort_key))),
        )
    }
}

pub struct Trading06 {
    key: Key,
}

component!(Trading06);
ndekoui_gpui::default_new!(Trading06);

#[allow(dead_code)]
impl Trading06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_running = use_signal(window, cx, || true);
        let board = use_live_board(window, cx, is_running);
        let holdings = use_signal(window, cx, first_holdings);
        let sort = use_signal(window, cx, || FIRST_SORT);
        let closing = use_signal(window, cx, || None::<&'static str>);
        let is_asking = use_signal(window, cx, || false);
        let live = board();
        let positions = sorted_positions_of(&holdings.read(), &live, sort());
        let value = total_of(&positions, Position::value);
        let paid = total_of(&positions, Position::paid);
        let profit = value - paid;
        let question = positions
            .iter()
            .find(|position| Some(position.holding.symbol) == closing())
            .map(close_words_of)
            .unwrap_or_default();
        let title = closing().unwrap_or("the position");
        let close = {
            let closing = closing.clone();
            let holdings = holdings.clone();
            let is_asking = is_asking.clone();
            move |_: ClickEvent| {
                let Some(symbol) = closing() else {
                    return;
                };
                holdings.write().retain(|holding| holding.symbol != symbol);
                is_asking.set(false);
                toast::success(format!("{symbol} position closed"), ToastOptions::new());
            }
        };

        Panel::new()
            .look(Look::new().max_w(rems(48.0)))
            .title("Positions")
            .note(SIMULATED)
            .map(|parent| {
                if positions.is_empty() {
                    return parent.child(
                        div()
                            .look(empty_look())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .size_9()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    )
                                    .child(BriefcaseIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("No open positions"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .max_w_64()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Shares you buy appear here with their profit or loss."),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| holdings.set(first_holdings()))
                                    .child("Bring the positions back"),
                            ),
                    );
                }
                parent.child(
                    Table::new()
                        .child(
                            TableHeader::new().child(
                                TableRow::new()
                                    .look(Look::new().hover(|look| look.bg(transparent_black())))
                                    .child(SortHead::new(SortKey::Symbol, sort).label("Symbol"))
                                    .child(
                                        TableHead::new()
                                            .look(
                                                Look::new()
                                                    .hidden()
                                                    .text_right()
                                                    .at_container(px(576.0), |look| look.block()),
                                            )
                                            .child("Shares"),
                                    )
                                    .child(
                                        TableHead::new()
                                            .look(
                                                Look::new()
                                                    .hidden()
                                                    .text_right()
                                                    .at_container(px(576.0), |look| look.block()),
                                            )
                                            .child("Average cost"),
                                    )
                                    .child(
                                        TableHead::new()
                                            .look(
                                                Look::new()
                                                    .hidden()
                                                    .text_right()
                                                    .at_container(px(576.0), |look| look.block()),
                                            )
                                            .child("Last"),
                                    )
                                    .child(
                                        SortHead::new(SortKey::Value, sort)
                                            .look(Look::new().text_right())
                                            .label("Value"),
                                    )
                                    .child(
                                        SortHead::new(SortKey::Profit, sort)
                                            .look(Look::new().text_right())
                                            .label("Profit"),
                                    )
                                    .child(
                                        TableHead::new().look(Look::new().w_px()).child(
                                            div().look(Look::new().sr_only()).child("Actions"),
                                        ),
                                    ),
                            ),
                        )
                        .child(
                            TableBody::new().children(positions.into_iter().map(|position| {
                                TableRow::new()
                                    .key(position.holding.symbol)
                                    .child(
                                        TableCell::new().look(Look::new().max_w(rems(9.0))).child(
                                            SymbolCell::new()
                                                .symbol(position.holding.symbol)
                                                .name(position.name),
                                        ),
                                    )
                                    .child(
                                        TableCell::new()
                                            .look(wide_cell_look())
                                            .child(figure_of(position.holding.quantity, 0)),
                                    )
                                    .child(
                                        TableCell::new()
                                            .look(wide_cell_look())
                                            .child(figure_of(position.holding.cost, 2)),
                                    )
                                    .child(
                                        TableCell::new()
                                            .look(wide_cell_look())
                                            .child(figure_of(position.price, 2)),
                                    )
                                    .child(
                                        TableCell::new()
                                            .look(
                                                Look::new()
                                                    .text_right()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(money_of(position.value())),
                                    )
                                    .child(
                                        TableCell::new().look(Look::new().text_right()).child(
                                            div()
                                                .look(Look::new().flex().flex_col().items_end())
                                                .child(
                                                    TrendText::new()
                                                        .value(position.profit())
                                                        .text(signed_money_of(position.profit())),
                                                )
                                                .child(
                                                    TrendText::new()
                                                        .look(
                                                            Look::new()
                                                                .text_xs()
                                                                .line_height(rems(1.0))
                                                                .svg_look(|look| look.hidden()),
                                                        )
                                                        .value(position.percent()),
                                                ),
                                        ),
                                    )
                                    .child(
                                        TableCell::new().look(Look::new().pl_0()).child(
                                            Button::new()
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .aria_label(format!(
                                                    "Close the {} position",
                                                    position.holding.symbol
                                                ))
                                                .on_click({
                                                    let closing = closing.clone();
                                                    let is_asking = is_asking.clone();
                                                    move |_| {
                                                        closing.set(Some(position.holding.symbol));
                                                        is_asking.set(true);
                                                    }
                                                })
                                                .child("Close"),
                                        ),
                                    )
                            })),
                        )
                        .child(
                            TableFooter::new().child(
                                TableRow::new()
                                    .look(Look::new().hover(|look| look.bg(transparent_black())))
                                    .child(TableCell::new().child("Total"))
                                    .child(TableCell::new().look(wide_cell_look()))
                                    .child(TableCell::new().look(wide_cell_look()))
                                    .child(TableCell::new().look(wide_cell_look()))
                                    .child(
                                        TableCell::new()
                                            .look(Look::new().text_right().tabular())
                                            .child(money_of(value)),
                                    )
                                    .child(
                                        TableCell::new().look(Look::new().text_right()).child(
                                            TrendText::new()
                                                .value(profit)
                                                .text(signed_money_of(profit)),
                                        ),
                                    )
                                    .child(TableCell::new()),
                            ),
                        ),
                )
            })
            .child(
                AlertDialog::new()
                    .open(is_asking())
                    .on_open_change(move |is_open: bool| is_asking.set(is_open))
                    .child(
                        AlertDialogContent::new()
                            .child(
                                AlertDialogHeader::new()
                                    .child(AlertDialogTitle::new().child(format!("Close {title}")))
                                    .child(AlertDialogDescription::new().child(question)),
                            )
                            .child(
                                AlertDialogFooter::new()
                                    .child(AlertDialogCancel::new().child("Keep the position"))
                                    .child(
                                        AlertDialogAction::new()
                                            .variant(ButtonVariant::Destructive)
                                            .on_click(close)
                                            .child("Close position"),
                                    ),
                            ),
                    ),
            )
    }
}

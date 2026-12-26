use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BriefcaseIcon, ChevronDownIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use super::parts::live::{Board, use_live_board};
use super::parts::panel::{Panel, SIMULATED, SymbolCell};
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

const SORT_BUTTON: &str = "group/sort hover:text-foreground focus-visible:ring-ring/25 inline-flex cursor-pointer items-center gap-1 rounded-sm outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const SORT_ICON: &str = "size-3 transition-[opacity,rotate] duration-150";

const WIDE_CELL: &str = "hidden text-end tabular-nums @xl:table-cell";

const EMPTY: &str = "flex h-64 flex-col items-center justify-center gap-3 px-6 text-center transition-opacity duration-200 starting:opacity-0";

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

fn aria_sort_of(sort: Sort, key: SortKey) -> &'static str {
    if sort.key != key {
        return "none";
    }
    if sort.is_descending {
        return "descending";
    }
    "ascending"
}

fn sort_icon_class_of(sort: Sort, key: SortKey) -> String {
    if sort.key != key {
        return cn(&[SORT_ICON, "opacity-0 group-hover/sort:opacity-50"]);
    }
    if sort.is_descending {
        return cn(&[SORT_ICON, "opacity-100"]);
    }
    cn(&[SORT_ICON, "rotate-180 opacity-100"])
}

fn close_words_of(position: &Position) -> String {
    let quantity = figure_of(position.holding.quantity, 0);
    let symbol = position.holding.symbol;
    let price = figure_of(position.price, 2);
    let profit = signed_money_of(position.profit());
    format!("Sells {quantity} {symbol} near {price}. That books {profit} before fees.")
}

#[component]
fn SortHead(
    label: &'static str,
    sort_key: SortKey,
    sort: RwSignal<Sort>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let change = move |_: ev::MouseEvent| {
        sort.update(|sort| *sort = next_sort_of(*sort, sort_key));
    };
    let icon_class = Signal::derive(move || sort_icon_class_of(sort.get(), sort_key));
    view! {
        <TableHead attr:aria-sort=move || aria_sort_of(sort.get(), sort_key) class=class>
            <button type="button" class=SORT_BUTTON on:click=change>
                {label}
                <ChevronDownIcon class=icon_class />
            </button>
        </TableHead>
    }
}

#[component]
fn PositionRow(
    #[prop(into)] position: Signal<Position>,
    on_close: Callback<&'static str>,
) -> impl IntoView {
    let first = position.get_untracked();
    let symbol = first.holding.symbol;
    let close = move |_: ev::MouseEvent| on_close.run(symbol);
    let profit = Signal::derive(move || position.get().profit());
    let profit_text = Signal::derive(move || signed_money_of(profit.get()));
    let percent = Signal::derive(move || position.get().percent());
    view! {
        <TableRow>
            <TableCell class="max-w-36">
                <SymbolCell symbol=symbol name=first.name />
            </TableCell>
            <TableCell class=WIDE_CELL>{figure_of(first.holding.quantity, 0)}</TableCell>
            <TableCell class=WIDE_CELL>{figure_of(first.holding.cost, 2)}</TableCell>
            <TableCell class=WIDE_CELL>{move || figure_of(position.get().price, 2)}</TableCell>
            <TableCell class="text-end font-medium tabular-nums">
                {move || money_of(position.get().value())}
            </TableCell>
            <TableCell class="text-end">
                <span class="flex flex-col items-end">
                    <TrendText value=profit text=profit_text />
                    <TrendText value=percent class="text-xs [&_svg]:hidden" />
                </span>
            </TableCell>
            <TableCell class="ps-0">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=close
                    attr:aria-label=format!("Close the {symbol} position")
                >
                    "Close"
                </Button>
            </TableCell>
        </TableRow>
    }
}

#[component]
pub fn Trading06() -> impl IntoView {
    let is_running = RwSignal::new(true);
    let board = use_live_board(is_running);
    let holdings = RwSignal::new(first_holdings());
    let sort = RwSignal::new(FIRST_SORT);
    let closing = RwSignal::new(None::<&'static str>);
    let is_asking = RwSignal::new(false);
    let positions = Memo::new(move |_| {
        let sort = sort.get();
        let holdings = holdings.get();
        board.with(|board| sorted_positions_of(&holdings, board, sort))
    });
    let has_positions = move || holdings.with(|holdings| !holdings.is_empty());
    let value = Signal::derive(move || positions.with(|rows| total_of(rows, Position::value)));
    let profit = Signal::derive(move || positions.with(|rows| total_of(rows, Position::profit)));
    let profit_text = Signal::derive(move || signed_money_of(profit.get()));
    let question = move || {
        let symbol = closing.get();
        positions.with(|rows| {
            rows.iter()
                .find(|position| Some(position.holding.symbol) == symbol)
                .map(close_words_of)
                .unwrap_or_default()
        })
    };
    let title = move || {
        let symbol = closing.get().unwrap_or("the position");
        format!("Close {symbol}")
    };
    let ask = Callback::new(move |symbol: &'static str| {
        closing.set(Some(symbol));
        is_asking.set(true);
    });
    let close = move |_: ev::MouseEvent| {
        let Some(symbol) = closing.get_untracked() else {
            return;
        };
        holdings.update(|holdings| holdings.retain(|holding| holding.symbol != symbol));
        is_asking.set(false);
        toast::success(format!("{symbol} position closed"), ToastOptions::new());
    };
    let restore = move |_: ev::MouseEvent| holdings.set(first_holdings());
    let symbols = move || {
        positions.with(|rows| {
            rows.iter()
                .map(|position| position.holding.symbol)
                .collect::<Vec<_>>()
        })
    };
    let position_of_symbol = move |symbol: &'static str| {
        let fallback = Position {
            holding: HOLDINGS[0],
            name: "",
            price: 0.0,
        };
        Memo::new(move |last: Option<&Position>| {
            let kept = last.copied().unwrap_or(fallback);
            positions.with(|rows| {
                let found = rows
                    .iter()
                    .find(|position| position.holding.symbol == symbol);
                found.copied().unwrap_or(kept)
            })
        })
    };
    let empty = move || {
        view! {
            <div class=EMPTY>
                <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                    <BriefcaseIcon class="size-4" />
                </span>
                <p class="text-[13px] font-medium">"No open positions"</p>
                <p class="text-muted-foreground max-w-64 text-xs text-pretty">
                    "Shares you buy appear here with their profit or loss."
                </p>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=restore>
                    "Bring the positions back"
                </Button>
            </div>
        }
    };

    view! {
        <Panel title="Positions" note=SIMULATED class="max-w-3xl">
            <Show when=has_positions fallback=empty>
                <Table>
                    <TableHeader>
                        <TableRow class="hover:bg-transparent">
                            <SortHead label="Symbol" sort_key=SortKey::Symbol sort=sort />
                            <TableHead class="hidden text-end @xl:table-cell">"Shares"</TableHead>
                            <TableHead class="hidden text-end @xl:table-cell">
                                "Average cost"
                            </TableHead>
                            <TableHead class="hidden text-end @xl:table-cell">"Last"</TableHead>
                            <SortHead
                                label="Value"
                                sort_key=SortKey::Value
                                sort=sort
                                class="text-end"
                            />
                            <SortHead
                                label="Profit"
                                sort_key=SortKey::Profit
                                sort=sort
                                class="text-end"
                            />
                            <TableHead class="w-px">
                                <span class="sr-only">"Actions"</span>
                            </TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        <For each=symbols key=|symbol| *symbol let:symbol>
                            <PositionRow position=position_of_symbol(symbol) on_close=ask />
                        </For>
                    </TableBody>
                    <TableFooter>
                        <TableRow class="hover:bg-transparent">
                            <TableCell>"Total"</TableCell>
                            <TableCell class=WIDE_CELL />
                            <TableCell class=WIDE_CELL />
                            <TableCell class=WIDE_CELL />
                            <TableCell class="text-end tabular-nums">
                                {move || money_of(value.get())}
                            </TableCell>
                            <TableCell class="text-end">
                                <TrendText value=profit text=profit_text />
                            </TableCell>
                            <TableCell />
                        </TableRow>
                    </TableFooter>
                </Table>
            </Show>
            <AlertDialog
                open=is_asking
                on_open_change=move |is_open: bool| is_asking.set(is_open)
            >
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>{title}</AlertDialogTitle>
                        <AlertDialogDescription>{question}</AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>"Keep the position"</AlertDialogCancel>
                        <AlertDialogAction variant=ButtonVariant::Destructive on_click=close>
                            "Close position"
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </Panel>
    }
}

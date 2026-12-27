use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{Columns3Icon, RotateCcwIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::sortable::Sortable;
use crate::components::switch::Switch;

use self::parts::cells::{CELL, GRID_CARD, HEAD, HINT, ROW, TOOLBAR, cell_view};
use self::parts::orders::{COLUMNS, Column, ORDERS, Order};

const PANEL: &str = "hairline-t border-border flex flex-col gap-2 p-3 transition-opacity duration-200 starting:opacity-0 md:hairline-l md:w-60 md:shrink-0 md:border-t-0";

const VIEWS: [View; 3] = [
    View {
        name: "Everything",
        columns: &COLUMNS,
    },
    View {
        name: "Money",
        columns: &[Column::Customer, Column::Amount, Column::Due],
    },
    View {
        name: "Packing",
        columns: &[
            Column::Due,
            Column::Customer,
            Column::Status,
            Column::Region,
        ],
    },
];

struct View {
    name: &'static str,
    columns: &'static [Column],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Choice {
    column: Column,
    is_shown: bool,
}

fn choices_of(columns: &[Column]) -> Vec<Choice> {
    let shown = columns.iter().map(|column| Choice {
        column: *column,
        is_shown: true,
    });
    let hidden = COLUMNS
        .into_iter()
        .filter(|column| !columns.contains(column))
        .map(|column| Choice {
            column,
            is_shown: false,
        });
    shown.chain(hidden).collect()
}

fn shown_of(choices: &[Choice]) -> Vec<Column> {
    let shown = choices.iter().filter(|choice| choice.is_shown);
    shown.map(|choice| choice.column).collect()
}

fn is_only_one(choices: &[Choice], column: Column) -> bool {
    shown_of(choices) == [column]
}

fn show_in(choices: &mut [Choice], column: Column, is_shown: bool) {
    let found = choices.iter_mut().find(|choice| choice.column == column);
    if let Some(choice) = found {
        choice.is_shown = is_shown;
    }
}

fn is_view(choices: &[Choice], view: &View) -> bool {
    shown_of(choices) == view.columns
}

fn count_text_of(choices: &[Choice]) -> String {
    let shown = shown_of(choices).len();
    format!("{shown} of {} columns", choices.len())
}

fn key_of(choice: Choice) -> String {
    choice.column.label().to_string()
}

fn view_button(view: &'static View, mut choices: Signal<Vec<Choice>>) -> Element {
    let is_current = is_view(&choices.read(), view);
    let variant = view_variant_of(is_current);
    rsx! {
        Button {
            key: "{view.name}",
            variant,
            size: ButtonSize::Sm,
            aria_pressed: "{is_current}",
            onclick: move |_| choices.set(choices_of(view.columns)),
            "{view.name}"
        }
    }
}

fn choice_row(choice: Choice, mut choices: Signal<Vec<Choice>>) -> Element {
    let column = choice.column;
    let is_locked = is_only_one(&choices.read(), column);
    rsx! {
        div { class: "flex h-8 min-w-0 flex-1 items-center gap-2 pe-2",
            span { class: "min-w-0 flex-1 truncate text-[13px]", "{column.label()}" }
            Switch {
                checked: choice.is_shown,
                disabled: is_locked,
                aria_label: "Show {column.label()}",
                on_checked_change: move |next| show_in(&mut choices.write(), column, next),
            }
        }
    }
}

fn order_row(order: Order, columns: &[Column]) -> Element {
    rsx! {
        tr { key: "{order.id}", class: ROW,
            for column in columns.iter().copied() {
                td { key: "{column.label()}", class: cn(&[CELL, column.align_class()]), {cell_view(order, column)} }
            }
        }
    }
}

fn view_variant_of(is_current: bool) -> ButtonVariant {
    if is_current {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Ghost
}

#[component]
pub fn DataGrid06() -> Element {
    let mut choices = use_signal(|| choices_of(&COLUMNS));
    let mut is_open = use_signal(|| true);
    let columns = shown_of(&choices.read());
    rsx! {
        section { aria_label: "Orders with chosen columns", class: cn(&[GRID_CARD, "max-w-4xl"]),
            div { class: TOOLBAR,
                div { role: "group", aria_label: "Saved views", class: "flex flex-wrap items-center gap-1",
                    {VIEWS.iter().map(|view| view_button(view, choices))}
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    class: "ml-auto",
                    aria_expanded: "{is_open()}",
                    onclick: move |_| is_open.toggle(),
                    Columns3Icon {}
                    "Columns"
                }
            }
            div { class: "flex flex-col-reverse md:flex-row",
                div { role: "group", tabindex: "0", aria_label: "Orders", class: "hairline-t border-border min-w-0 flex-1 overflow-x-auto focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px] focus-visible:ring-inset",
                    table { class: "w-full min-w-md border-separate border-spacing-0",
                        thead {
                            tr {
                                for column in columns.iter().copied() {
                                    th { key: "{column.label()}", scope: "col", class: cn(&[HEAD, column.align_class()]), "{column.label()}" }
                                }
                            }
                        }
                        tbody { class: "[&>tr:last-child>td]:border-b-0",
                            {ORDERS[..7].iter().map(|order| order_row(*order, &columns))}
                        }
                    }
                }
                if is_open() {
                    aside { aria_label: "Choose columns", class: PANEL,
                        div { class: "flex h-7 items-center justify-between",
                            p { role: "status", class: cn(&[HINT, "tabular-nums"]), {count_text_of(&choices.read())} }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                aria_label: "Bring back the first columns",
                                onclick: move |_| choices.set(choices_of(&COLUMNS)),
                                RotateCcwIcon {}
                            }
                        }
                        Sortable {
                            items: choices(),
                            aria_label: "Columns in order",
                            has_handle: true,
                            on_reorder: move |next: Vec<Choice>| choices.set(next),
                            get_key: move |choice: Choice| key_of(choice),
                            get_label: move |choice: Choice| key_of(choice),
                            render_item: move |choice: Choice| choice_row(choice, choices),
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::accounts::{
    ACCOUNT_COLUMNS, Account, AccountColumn, Sorting, TEXT_CELL, currency, direction_of,
    is_page_partly_selected, is_page_selected, row_state_of, status_text, status_variant_of,
    toggled, with_page,
};
use super::sort_glyph::{SortGlyph, aria_sort_of};

/// The card around the accounts table.
pub const CARD: &str = "bg-card hairline-ring ring-border overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The width of the selection column.
pub const SELECT_WIDTH: &str = "width:28px";

const HEAD: &str = "h-11";

const SORT_BUTTON: &str = "text-muted-foreground hover:text-foreground -mx-2.5 gap-1.5";

/// The figures put their chevrons before the label, on the side they line
/// up on.
const FIGURE_SORT_BUTTON: &str = "flex-row-reverse";

fn sort_button_class_of(column: AccountColumn) -> String {
    if column.is_figure() {
        return cn(&[SORT_BUTTON, FIGURE_SORT_BUTTON]);
    }
    SORT_BUTTON.to_string()
}

fn width_style_of(column: AccountColumn) -> String {
    let width = column.width();
    format!("width:{width}px")
}

/// The classes of a column's head.
pub fn head_class_of(align: &str) -> String {
    cn(&[HEAD, align])
}

fn balance_of(account: &Account) -> String {
    let balance = f64::from(account.balance);
    currency(balance)
}

/// What a row shows in `column`'s cell.
pub fn field_of(account: &'static Account, column: AccountColumn) -> Element {
    match column {
        AccountColumn::Name => rsx! {
            span { class: "font-medium", "{account.name}" }
        },
        AccountColumn::Email => rsx! {
            span { class: "text-muted-foreground", "{account.email}" }
        },
        AccountColumn::Location => rsx! { "{account.location}" },
        AccountColumn::Status => rsx! {
            Badge { variant: status_variant_of(account.status), {status_text(account.status)} }
        },
        AccountColumn::Balance => rsx! {
            {balance_of(account)}
        },
    }
}

/// The head of a sortable column: a button that sorts the rows by it, with
/// chevrons that show the direction.
#[component]
pub fn AccountHead(
    column: AccountColumn,
    sorting: Sorting,
    on_sort: EventHandler<AccountColumn>,
) -> Element {
    let direction = direction_of(sorting, column);
    let head_class = head_class_of(column.align_class());
    rsx! {
        TableHead {
            "aria-sort": aria_sort_of(direction),
            style: width_style_of(column),
            class: head_class,
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| on_sort.call(column),
                class: sort_button_class_of(column),
                {column.label()}
                SortGlyph { direction }
            }
        }
    }
}

/// The head of the selection column: a checkbox that selects or clears
/// every row of the page, mixed while only some of them are selected.
#[component]
pub fn SelectHead(mut selected: Signal<Vec<&'static str>>, page: Vec<&'static Account>) -> Element {
    let ids = selected();
    let is_all = is_page_selected(&ids, &page);
    let is_some = is_page_partly_selected(&ids, &page);
    let head_class = head_class_of(TEXT_CELL);
    let toggle_page = move |checked: bool| {
        selected.with_mut(|ids| *ids = with_page(ids, &page, checked));
    };
    rsx! {
        TableHead { style: SELECT_WIDTH, class: head_class,
            Checkbox {
                checked: is_all,
                indeterminate: is_some,
                on_checked_change: toggle_page,
                aria_label: "Select all rows on this page",
            }
        }
    }
}

/// One account of the page, with its selection checkbox.
#[component]
fn AccountRow(account: &'static Account, mut selected: Signal<Vec<&'static str>>) -> Element {
    let is_selected = selected().contains(&account.id);
    let toggle = move |checked: bool| {
        selected.with_mut(|ids| *ids = toggled(ids, account.id, checked));
    };
    rsx! {
        TableRow { "data-state": row_state_of(is_selected),
            TableCell { class: TEXT_CELL,
                Checkbox {
                    checked: is_selected,
                    on_checked_change: toggle,
                    aria_label: "Select {account.name}",
                }
            }
            for column in ACCOUNT_COLUMNS {
                TableCell { key: "{column.label()}", class: column.align_class(),
                    {field_of(account, column)}
                }
            }
        }
    }
}

/// The accounts table of the paginated tables: sortable heads, a
/// selection column and the rows of the page.
#[component]
pub fn AccountsTable(
    sorting: Sorting,
    on_sort: EventHandler<AccountColumn>,
    page: Vec<&'static Account>,
    selected: Signal<Vec<&'static str>>,
) -> Element {
    rsx! {
        div { class: CARD,
            Table { class: "table-fixed",
                TableHeader {
                    TableRow { class: "hover:bg-transparent",
                        SelectHead { selected, page: page.clone() }
                        for column in ACCOUNT_COLUMNS {
                            AccountHead {
                                key: "{column.label()}",
                                column,
                                sorting,
                                on_sort,
                            }
                        }
                    }
                }
                TableBody {
                    for account in page {
                        AccountRow { key: "{account.id}", account, selected }
                    }
                }
            }
        }
    }
}

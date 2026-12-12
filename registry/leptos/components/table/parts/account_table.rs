use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::accounts::{
    ACCOUNT_COLUMNS, Account, AccountColumn, Sorting, Status, TEXT_CELL, currency, direction_of,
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

fn status_badge(status: Status) -> AnyView {
    let variant = status_variant_of(status);
    let text = status_text(status);
    view! { <Badge variant=variant>{text}</Badge> }.into_any()
}

fn balance_of(account: &Account) -> String {
    let balance = f64::from(account.balance);
    currency(balance)
}

/// What a row shows in `column`'s cell.
pub fn field_of(account: &'static Account, column: AccountColumn) -> AnyView {
    match column {
        AccountColumn::Name => view! { <span class="font-medium">{account.name}</span> }.into_any(),
        AccountColumn::Email => {
            view! { <span class="text-muted-foreground">{account.email}</span> }.into_any()
        }
        AccountColumn::Location => account.location.into_any(),
        AccountColumn::Status => status_badge(account.status),
        AccountColumn::Balance => balance_of(account).into_any(),
    }
}

/// The head of a sortable column: a button that sorts the rows by it, with
/// chevrons that show the direction.
#[component]
pub fn AccountHead(
    column: AccountColumn,
    #[prop(into)] sorting: Signal<Sorting>,
    #[prop(into)] on_sort: Callback<AccountColumn>,
) -> impl IntoView {
    let direction = Signal::derive(move || direction_of(sorting.get(), column));
    let aria_sort = move || aria_sort_of(direction.get());
    let sort = move |_| on_sort.run(column);
    let head_class = head_class_of(column.align_class());
    view! {
        <TableHead attr:aria-sort=aria_sort attr:style=width_style_of(column) class=head_class>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=sort
                class=sort_button_class_of(column)
            >
                {column.label()}
                <SortGlyph direction=direction />
            </Button>
        </TableHead>
    }
}

/// The head of the selection column: a checkbox that selects or clears
/// every row of the page, mixed while only some of them are selected.
#[component]
pub fn SelectHead(
    selected: RwSignal<Vec<&'static str>>,
    #[prop(into)] page: Signal<Vec<&'static Account>>,
) -> impl IntoView {
    let is_all = move || {
        let ids = selected.get();
        page.with(|page| is_page_selected(&ids, page))
    };
    let is_some = move || {
        let ids = selected.get();
        page.with(|page| is_page_partly_selected(&ids, page))
    };
    let toggle_page = move |checked: bool| {
        let rows = page.get_untracked();
        selected.update(|ids| *ids = with_page(ids, &rows, checked));
    };
    let head_class = head_class_of(TEXT_CELL);
    view! {
        <TableHead attr:style=SELECT_WIDTH class=head_class>
            <Checkbox
                checked=Signal::derive(is_all)
                indeterminate=Signal::derive(is_some)
                on_checked_change=toggle_page
                attr:aria-label="Select all rows on this page"
            />
        </TableHead>
    }
}

fn field_cell(account: &'static Account, column: AccountColumn) -> impl IntoView {
    view! { <TableCell class=column.align_class()>{field_of(account, column)}</TableCell> }
}

fn account_row(account: &'static Account, selected: RwSignal<Vec<&'static str>>) -> impl IntoView {
    let is_selected = move || selected.with(|ids| ids.contains(&account.id));
    let toggle = move |checked: bool| {
        selected.update(|ids| *ids = toggled(ids, account.id, checked));
    };
    let aria_label = format!("Select {}", account.name);
    let cells = move || {
        let cells = ACCOUNT_COLUMNS
            .iter()
            .map(|column| field_cell(account, *column));
        cells.collect_view()
    };
    view! {
        <TableRow attr:data-state=move || row_state_of(is_selected())>
            <TableCell class=TEXT_CELL>
                <Checkbox
                    checked=Signal::derive(is_selected)
                    on_checked_change=toggle
                    attr:aria-label=aria_label
                />
            </TableCell>
            {cells}
        </TableRow>
    }
}

/// The accounts table of the paginated tables: sortable heads, a
/// selection column and the rows of the page.
#[component]
pub fn AccountsTable(
    #[prop(into)] sorting: Signal<Sorting>,
    #[prop(into)] on_sort: Callback<AccountColumn>,
    #[prop(into)] page: Signal<Vec<&'static Account>>,
    selected: RwSignal<Vec<&'static str>>,
) -> impl IntoView {
    let heads = move || {
        let heads = ACCOUNT_COLUMNS.iter().map(|column| {
            view! { <AccountHead column=*column sorting=sorting on_sort=on_sort /> }
        });
        heads.collect_view()
    };
    let rows = move || page.get();
    view! {
        <div class=CARD>
            <Table class="table-fixed">
                <TableHeader>
                    <TableRow class="hover:bg-transparent">
                        <SelectHead selected=selected page=page />
                        {heads}
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <For
                        each=rows
                        key=|account| account.id
                        children=move |account| account_row(account, selected)
                    />
                </TableBody>
            </Table>
        </div>
    }
}

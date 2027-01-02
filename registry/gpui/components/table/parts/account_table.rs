use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::accounts::{
    ACCOUNT_COLUMNS, Account, AccountColumn, Sorting, currency, direction_of,
    is_page_partly_selected, is_page_selected, status_text, status_variant_of, text_cell_look,
    toggled, with_page,
};
use super::sort_glyph::SortGlyph;

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn select_width_look() -> Look {
    Look::new().w(px(28.0))
}

fn head_look() -> Look {
    Look::new().h_11()
}

fn sort_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .mx_neg_2p5()
        .gap_1p5()
        .hover(|look| look.text_color(theme().foreground))
}

fn figure_sort_button_look() -> Look {
    Look::new().flex_row_reverse()
}

fn sort_button_look_of(column: AccountColumn) -> Look {
    if column.is_figure() {
        return cn([sort_button_look(), figure_sort_button_look()]);
    }
    sort_button_look()
}

fn width_style_of(column: AccountColumn) -> Look {
    let width = column.width();
    Look::new().w(px(width as f32))
}

pub fn head_look_of(align: Look) -> Look {
    cn([head_look(), align])
}

fn balance_of(account: &Account) -> String {
    let balance = f64::from(account.balance);
    currency(balance)
}

pub fn field_of(account: &'static Account, column: AccountColumn) -> AnyElement {
    match column {
        AccountColumn::Name => div()
            .look(Look::new().font_weight(FontWeight::MEDIUM))
            .child(account.name)
            .into_any_element(),
        AccountColumn::Email => div()
            .look(Look::new().text_color(theme().muted_foreground))
            .child(account.email)
            .into_any_element(),
        AccountColumn::Location => account.location.into_any_element(),
        AccountColumn::Status => Badge::new()
            .variant(status_variant_of(account.status))
            .child(status_text(account.status))
            .into_any_element(),
        AccountColumn::Balance => balance_of(account).into_any_element(),
    }
}

pub struct AccountHead {
    key: Key,
    column: AccountColumn,
    sorting: Sorting,
    on_sort: EventHandler<AccountColumn>,
}

component!(AccountHead);

#[allow(dead_code)]
impl AccountHead {
    #[track_caller]
    pub fn new(column: AccountColumn, sorting: Sorting) -> Self {
        Self {
            key: Key::here(),
            column,
            sorting,
            on_sort: Callback::new(|_| {}),
        }
    }

    pub fn on_sort(mut self, on_sort: impl Fn(AccountColumn) + 'static) -> Self {
        self.on_sort = Callback::new(on_sort);
        self
    }
}

impl RenderOnce for AccountHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            column,
            sorting,
            on_sort,
            ..
        } = self;

        let direction = direction_of(sorting, column);
        let own_head_look = head_look_of(column.align_look());
        TableHead::new()
            .look(cn([width_style_of(column), own_head_look]))
            .child(
                Button::new()
                    .look(sort_button_look_of(column))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let column = column.clone();
                        move |_| on_sort.call(column)
                    })
                    .child(column.label())
                    .child(
                        SortGlyph::new()
                            .when_some(direction, |parent, direction| parent.direction(direction)),
                    ),
            )
    }
}

pub struct SelectHead {
    key: Key,
    selected: Signal<Vec<&'static str>>,
    page: Vec<&'static Account>,
}

component!(SelectHead);

#[allow(dead_code)]
impl SelectHead {
    #[track_caller]
    pub fn new(selected: Signal<Vec<&'static str>>, page: Vec<&'static Account>) -> Self {
        Self {
            key: Key::here(),
            selected,
            page,
        }
    }
}

impl RenderOnce for SelectHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { selected, page, .. } = self;

        let ids = selected();
        let is_all = is_page_selected(&ids, &page);
        let is_some = is_page_partly_selected(&ids, &page);
        let own_head_look = head_look_of(text_cell_look());
        let toggle_page = move |checked: bool| {
            selected.with_mut(|ids| *ids = with_page(ids, &page, checked));
        };
        TableHead::new()
            .look(cn([select_width_look(), own_head_look]))
            .child(
                Checkbox::new()
                    .checked(is_all)
                    .indeterminate(is_some)
                    .on_checked_change(toggle_page)
                    .aria_label("Select all rows on this page"),
            )
    }
}

struct AccountRow {
    key: Key,
    account: &'static Account,
    selected: Signal<Vec<&'static str>>,
}

component!(AccountRow);

impl AccountRow {
    #[track_caller]
    pub fn new(account: &'static Account, selected: Signal<Vec<&'static str>>) -> Self {
        Self {
            key: Key::here(),
            account,
            selected,
        }
    }
}

impl RenderOnce for AccountRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            account, selected, ..
        } = self;

        let is_selected = selected().contains(&account.id);
        let toggle = {
            let account = account.clone();
            move |checked: bool| {
                selected.with_mut(|ids| *ids = toggled(ids, account.id, checked));
            }
        };
        TableRow::new()
            .child(
                TableCell::new().look(text_cell_look()).child(
                    Checkbox::new()
                        .checked(is_selected)
                        .on_checked_change(toggle)
                        .aria_label(format!("Select {}", account.name)),
                ),
            )
            .children(ACCOUNT_COLUMNS.into_iter().map(|column| {
                TableCell::new()
                    .key(column.label())
                    .look(column.align_look())
                    .child(field_of(account, column))
            }))
    }
}

pub struct AccountsTable {
    key: Key,
    sorting: Sorting,
    on_sort: EventHandler<AccountColumn>,
    page: Vec<&'static Account>,
    selected: Signal<Vec<&'static str>>,
}

component!(AccountsTable);

#[allow(dead_code)]
impl AccountsTable {
    #[track_caller]
    pub fn new(
        sorting: Sorting,
        page: Vec<&'static Account>,
        selected: Signal<Vec<&'static str>>,
    ) -> Self {
        Self {
            key: Key::here(),
            sorting,
            on_sort: Callback::new(|_| {}),
            page,
            selected,
        }
    }

    pub fn on_sort(mut self, on_sort: impl Fn(AccountColumn) + 'static) -> Self {
        self.on_sort = Callback::new(on_sort);
        self
    }
}

impl RenderOnce for AccountsTable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            sorting,
            on_sort,
            page,
            selected,
            ..
        } = self;

        div().look(card_look()).child(
            Table::new()
                .data("table-fixed", true)
                .look(Look::new())
                .child(
                    TableHeader::new().child(
                        TableRow::new()
                            .look(Look::new().hover(|look| look.bg(transparent_black())))
                            .child(SelectHead::new(selected, page.clone()))
                            .children(ACCOUNT_COLUMNS.into_iter().map(|column| {
                                AccountHead::new(column, sorting)
                                    .key(column.label())
                                    .on_sort({
                                        let on_sort = on_sort.clone();
                                        move |event| on_sort.call(event)
                                    })
                            })),
                    ),
                )
                .child(
                    TableBody::new().children(
                        page.into_iter()
                            .map(|account| AccountRow::new(account, selected).key(account.id)),
                    ),
                ),
        )
    }
}

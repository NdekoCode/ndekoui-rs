use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::Trash2Icon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::model::{CATEGORIES, Ledger, TransactionRow};
use super::parts::{CategoryTile, PageTitle, card_look};
use super::top_bar::MonthSwitcher;

const ALL: &str = "All categories";

fn amount_look_of(is_income: bool) -> Look {
    if is_income {
        return Look::new()
            .text_color(theme().success_foreground)
            .w_24()
            .text_right()
            .font_weight(FontWeight::MEDIUM)
            .tabular();
    }
    Look::new()
        .w_24()
        .text_right()
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

pub fn category_choices() -> Vec<Choice> {
    let categories = CATEGORIES.into_iter();
    let choices = categories.map(|category| Choice::new(category.label(), category.label()));
    choices.collect()
}

fn filter_choices() -> Vec<Choice> {
    let mut choices = vec![Choice::new(ALL, ALL)];
    choices.extend(category_choices());
    choices
}

fn filter_value_of(ledger: &Ledger) -> String {
    let Some(category) = ledger.category_filter else {
        return ALL.to_string();
    };
    category.label().to_string()
}

struct TransactionItem {
    key: Key,
    row: TransactionRow,
    ledger: Signal<Ledger>,
}

component!(TransactionItem);

impl TransactionItem {
    #[track_caller]
    pub fn new(row: TransactionRow, ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            row,
            ledger,
        }
    }
}

impl RenderOnce for TransactionItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, ledger, .. } = self;

        let ledger = ledger;
        let id = row.id;
        let remove_label = format!("Remove {}", row.payee);
        let menu_label = format!("Category of {}", row.payee);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_2()
                    .py_2()
                    .text_size(px(13.0)),
            )
            .child(CategoryTile::new(row.category))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                            .child(row.payee.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(row.account),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .order(9999)
                            .flex()
                            .w_full()
                            .justify_end()
                            .gap_1()
                            .at_container(px(672.0), |look| look.order(0).w_auto()),
                    )
                    .child(
                        ChoiceMenu::new(category_choices())
                            .look(Look::new().w_40())
                            .label(menu_label)
                            .value(row.category.label())
                            .on_change({
                                let id = id.clone();
                                let ledger = ledger.clone();
                                move |label: String| ledger.write().move_to_category(id, &label)
                            }),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label(remove_label)
                            .on_click(move |_| ledger.write().remove(id))
                            .child(Trash2Icon::new()),
                    ),
            )
            .child(
                div()
                    .look(amount_look_of(row.is_income))
                    .child(row.amount.clone()),
            )
    }
}

pub struct TransactionsPage {
    key: Key,
    ledger: Signal<Ledger>,
}

roots!(TransactionsPage);

#[allow(dead_code)]
impl TransactionsPage {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderRoots for TransactionsPage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { ledger, .. } = self;

        let ledger = ledger;
        let groups = ledger.read().day_groups();
        let is_empty = groups.is_empty();
        let query = ledger.read().query.clone();
        let filter = filter_value_of(&ledger.read());
        let line = ledger.read().shown_label();
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_end()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(PageTitle::new().title("Transactions").line(line))
                    .child(MonthSwitcher::new(ledger)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .at_container(px(512.0), |look| look.flex_row()),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().at_container(px(512.0), |look| look.max_w_72()))
                            .r#type("search")
                            .aria_label("Search transactions")
                            .placeholder("Search a shop or a person")
                            .value(query)
                            .on_value_change({
                                let ledger = ledger.clone();
                                move |text: String| ledger.write().query = text
                            }),
                    )
                    .child(
                        ChoiceMenu::new(filter_choices())
                            .look(
                                Look::new()
                                    .w_full()
                                    .at_container(px(512.0), |look| look.w(rems(11.0))),
                            )
                            .label("Category")
                            .value(filter)
                            .on_change({
                                let ledger = ledger.clone();
                                move |label: String| ledger.write().filter_by(&label)
                            }),
                    ),
            )
            .map(|parent| {
                if is_empty {
                    return parent.child(
                        div()
                            .look(cn([
                                card_look(),
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_1()
                                    .px_6()
                                    .py(rems(3.5))
                                    .text_center(),
                            ]))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Nothing in this view"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("No transaction of this month matches the filters."),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().mt_3())
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| ledger.write().clear_filters())
                                    .child("Clear filters"),
                            ),
                    );
                }
                parent.child(div().look(Look::new().flex().flex_col().gap_3()).children(
                    groups.into_iter().map(|group| {
                        div()
                            .id(group.day.to_string())
                            .look(cn([card_look(), Look::new().px_4().py_2p5()]))
                            .role(Role::Region)
                            .aria_label(group.label.clone())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .justify_between()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(div().child(group.label.clone()))
                                    .child(div().child(group.total.clone())),
                            )
                            .child(div().look(Look::new()).role(Role::List).children(
                                group.rows.into_iter().map(|row| {
                                    TransactionItem::new(row.clone(), ledger)
                                        .key(row.id.to_string())
                                }),
                            ))
                    }),
                ))
            })
    }
}

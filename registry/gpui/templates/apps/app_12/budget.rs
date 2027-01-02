use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::format::money_of;
use super::model::{BudgetRow, Ledger};
use super::parts::{CategoryTile, Meter, PageTitle, card_look};
use super::top_bar::MonthSwitcher;

fn plan_title_of(unplanned: i64) -> String {
    let amount = money_of(unplanned.abs());
    if unplanned < 0 {
        return format!("{amount} planned beyond income");
    }
    format!("{amount} of income without a plan")
}

fn left_look_of(is_over: bool) -> Look {
    if is_over {
        return Look::new()
            .text_color(theme().destructive_ink)
            .text_xs()
            .line_height(rems(1.0))
            .tabular();
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

struct BudgetItem {
    key: Key,
    row: BudgetRow,
    on_step: EventHandler<(usize, i64)>,
}

component!(BudgetItem);

impl BudgetItem {
    #[track_caller]
    pub fn new(row: BudgetRow) -> Self {
        Self {
            key: Key::here(),
            row,
            on_step: Callback::new(|_| {}),
        }
    }

    pub fn on_step(mut self, on_step: impl Fn((usize, i64)) + 'static) -> Self {
        self.on_step = Callback::new(on_step);
        self
    }
}

impl RenderOnce for BudgetItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, on_step, .. } = self;

        let index = row.index;
        let label = row.category.label();
        div()
            .look(
                Look::new()
                    .grid()
                    .grid_columns(&[Track::Auto, Track::Fr(1.0), Track::Auto])
                    .items_center()
                    .gap_x_3()
                    .gap_y_2()
                    .py_3()
                    .text_size(px(13.0)),
            )
            .child(CategoryTile::new(row.category))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col())
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                            .child(label),
                    )
                    .child(
                        div()
                            .look(left_look_of(row.is_over))
                            .child(format!("{} spent, {}", row.spent, row.left)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .role(Role::Group)
                    .aria_label(format!("Limit for {label}"))
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Lower the limit by 25 dollars")
                            .on_click({
                                let index = index.clone();
                                let on_step = on_step.clone();
                                move |_| on_step.call((index, -1))
                            })
                            .child(MinusIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .w_20()
                                    .text_center()
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(row.limit.clone()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Raise the limit by 25 dollars")
                            .on_click(move |_| on_step.call((index, 1)))
                            .child(PlusIcon::new()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().col_span(3))
                    .child(Meter::new().share(row.share).is_over(row.is_over)),
            )
    }
}

pub struct BudgetPage {
    key: Key,
    ledger: Signal<Ledger>,
}

roots!(BudgetPage);

#[allow(dead_code)]
impl BudgetPage {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderRoots for BudgetPage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { ledger, .. } = self;

        let ledger = ledger;
        let rows = ledger.read().budget_rows();
        let title = plan_title_of(ledger.read().unplanned());
        let planned = money_of(ledger.read().planned());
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
                    .child(
                        PageTitle::new()
                            .title(title)
                            .line(format!("{planned} planned across seven categories")),
                    )
                    .child(MonthSwitcher::new(ledger)),
            )
            .child(
                div()
                    .look(cn([card_look(), Look::new().px_4().py_1()]))
                    .role(Role::Region)
                    .aria_label("Limits")
                    .child(div().look(Look::new()).role(Role::List).children(
                        rows.into_iter().map(|row| {
                            BudgetItem::new(row.clone()).key(row.index).on_step({
                                let ledger = ledger.clone();
                                move |(index, step): (usize, i64)| {
                                    ledger.write().change_limit(index, step)
                                }
                            })
                        }),
                    )),
            )
    }
}

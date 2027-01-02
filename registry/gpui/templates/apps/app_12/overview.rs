use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::day_chart::DayChart;
use super::format::money_of;
use super::model::{Ledger, Page};
use super::parts::{CategoryTile, Meter, PageTitle, card_look};
use super::top_bar::MonthSwitcher;

struct FlowFigure {
    key: Key,
    label: &'static str,
    value: String,
}

component!(FlowFigure);

impl FlowFigure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
}

impl RenderOnce for FlowFigure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(value),
            )
    }
}

struct AccountsCard {
    key: Key,
    ledger: Signal<Ledger>,
}

component!(AccountsCard);

impl AccountsCard {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderOnce for AccountsCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { ledger, .. } = self;

        let rows = ledger.read().account_rows();
        let worth = money_of(ledger.read().net_worth());
        div()
            .look(cn([
                card_look(),
                Look::new().flex().flex_col().gap_4().p_4(),
            ]))
            .role(Role::Region)
            .aria_label("Accounts")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("All accounts, end of month"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(worth),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        div()
                            .id(row.name)
                            .look(Look::new().flex().items_center().justify_between().gap_3())
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(row.name),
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
                                            .child(row.note),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(row.balance.clone()),
                            )
                    })),
            )
    }
}

struct UpcomingCard {
    key: Key,
    ledger: Signal<Ledger>,
}

component!(UpcomingCard);

impl UpcomingCard {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderOnce for UpcomingCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { ledger, .. } = self;

        let ledger = ledger;
        let upcoming = ledger.read().upcoming();
        let is_empty = upcoming.is_empty();
        let short = ledger.read().month().short;
        div()
            .look(cn([
                card_look(),
                Look::new().flex().flex_col().gap_3().p_4(),
            ]))
            .role(Role::Region)
            .aria_label("Still to come")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Still to come"),
            )
            .map(|parent| {
                if is_empty {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("No charge left this month."),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2p5())
                        .role(Role::List)
                        .children(upcoming.into_iter().map(|item| {
                            div()
                                .id(item.id)
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .text_size(px(13.0)),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .w_12()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(format!("{short} {}", item.day)),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1().truncate())
                                        .child(item.name),
                                )
                                .child(
                                    div()
                                        .look(Look::new().tabular())
                                        .child(money_of(item.amount)),
                                )
                        })),
                )
            })
            .child(
                Button::new()
                    .look(Look::new().self_start())
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| ledger.write().go_to(Page::Subscriptions))
                    .child("See subscriptions"),
            )
    }
}

pub struct OverviewPage {
    key: Key,
    ledger: Signal<Ledger>,
}

roots!(OverviewPage);

#[allow(dead_code)]
impl OverviewPage {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderRoots for OverviewPage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { ledger, .. } = self;

        let ledger = ledger;
        let left = money_of(ledger.read().left_to_spend());
        let income = money_of(ledger.read().income());
        let spent = money_of(ledger.read().spent());
        let upcoming = money_of(ledger.read().upcoming_total());
        let rows = ledger.read().budget_rows();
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
                            .title(format!("{left} left this month"))
                            .line(
                                "Income, minus what was spent and what is still to come",
                            ),
                    )
                    .child(MonthSwitcher::new(ledger)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_4()
                            .at_container(
                                px(896.0),
                                |look| {
                                    look.grid_columns(&[Track::Fr(1.0), Track::Rem(20.0)])
                                },
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_4())
                            .child(
                                div()
                                    .look(
                                        cn([
                                            card_look(),
                                            Look::new().flex().flex_col().gap_5().p_4(),
                                        ]),
                                    )
                                    .role(Role::Region)
                                    .aria_label("Spending")
                                    .child(
                                        div()
                                            .look(Look::new().grid().grid_cols(3).gap_3())
                                            .child(FlowFigure::new().label("Came in").value(income))
                                            .child(FlowFigure::new().label("Went out").value(spent))
                                            .child(
                                                FlowFigure::new().label("Still to come").value(upcoming),
                                            ),
                                    )
                                    .child(DayChart::new(ledger)),
                            )
                            .child(
                                div()
                                    .look(cn([card_look(), Look::new().p_4()]))
                                    .role(Role::Region)
                                    .aria_label("Where it went")
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .mb_2()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Where it went"),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().mx_neg_2().flex().flex_col())
                                            .role(Role::List)
                                            .children(
                                                rows
                                                    .into_iter()
                                                    .map(|row| {
                                                        div()
                                                            .id(row.index)
                                                            .child(
                                                                html::button()
                                                                    .look(
                                                                        Look::new()
                                                                            .grid()
                                                                            .w_full()
                                                                            .cursor_pointer()
                                                                            .grid_columns(&[Track::Auto, Track::Fr(1.0), Track::Auto])
                                                                            .items_center()
                                                                            .gap_x_3()
                                                                            .rounded(theme().radius_lg)
                                                                            .px_2()
                                                                            .py_2()
                                                                            .text_left()
                                                                            .text_size(px(13.0))
                                                                            .transition(Moves::COLORS, 150, Curve::Default)
                                                                            .hover(|look| look.bg(theme().foreground.opacity(0.03)))
                                                                            .focus_visible(|look| {
                                                                                look.ring(px(3.0), theme().ring.opacity(0.25))
                                                                            }),
                                                                    )
                                                                    .on_click({
                                                                        let ledger = ledger.clone();
                                                                        let row = row.clone();
                                                                        move |_| ledger.write().show_category(row.category)
                                                                    })
                                                                    .child(CategoryTile::new(row.category))
                                                                    .child(
                                                                        div()
                                                                            .look(Look::new().flex().min_w_0().flex_col().gap_1p5())
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new().truncate().font_weight(FontWeight::MEDIUM),
                                                                                    )
                                                                                    .child(row.category.label()),
                                                                            )
                                                                            .child(Meter::new().share(row.share).is_over(row.is_over)),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new().flex().w_24().flex_col().text_right().tabular(),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                                                    .child(row.spent.clone()),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_color(theme().muted_foreground)
                                                                                            .text_xs()
                                                                                            .line_height(rems(1.0)),
                                                                                    )
                                                                                    .child(row.left.clone()),
                                                                            ),
                                                                    ),
                                                            )
                                                    }),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_4())
                            .child(AccountsCard::new(ledger))
                            .child(UpcomingCard::new(ledger)),
                    ),
            )
    }
}

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BankIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::model::{Console, FILTERS, Payment, Payout, Tab};
use super::money::money_of;

fn row_look() -> Look {
    Look::new()
        .grid()
        .w_full()
        .cursor_pointer()
        .grid_columns(&[Track::Fr(1.0), Track::Auto])
        .items_center()
        .gap_x_4()
        .gap_y_0p5()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
        .at_container_named("list", px(672.0), |look| {
            look.grid_columns(&[
                Track::Fr(1.0),
                Track::Rem(8.0),
                Track::Rem(7.0),
                Track::Rem(6.0),
            ])
        })
}

fn row_look_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn payout_badge_of(has_arrived: bool) -> (&'static str, BadgeVariant) {
    if has_arrived {
        return ("Arrived", BadgeVariant::Success);
    }
    ("On its way", BadgeVariant::Info)
}

fn second_line_of(payment: &Payment, tab: Tab) -> &'static str {
    let dispute = payment.dispute.as_ref();
    match (tab, dispute) {
        (Tab::Disputes, Some(dispute)) => dispute.reason,
        _ => payment.what,
    }
}

fn filter_choices() -> Vec<Choice> {
    let filters = FILTERS.into_iter();
    filters.map(|filter| Choice::new(filter, filter)).collect()
}

struct PaymentRow {
    key: Key,
    payment: Payment,
    desk: Signal<Console>,
}

component!(PaymentRow);

impl PaymentRow {
    #[track_caller]
    pub fn new(payment: Payment, desk: Signal<Console>) -> Self {
        Self {
            key: Key::here(),
            payment,
            desk,
        }
    }
}

impl RenderOnce for PaymentRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { payment, desk, .. } = self;

        let desk = desk;
        let id = payment.id;
        let is_selected = desk.read().selected == Some(id);
        let tab = desk.read().tab;
        let (status, variant) = payment.status();
        let second_line = second_line_of(&payment, tab);
        div().child(
            html::button()
                .look(cn([row_look(), row_look_of(is_selected)]))
                .data(format!("payment={id}"), true)
                .aria_pressed(is_selected)
                .on_click(move |_| desk.write().pick(id))
                .child(
                    div()
                        .look(Look::new().row_span(2).min_w_0().at_container_named(
                            "list",
                            px(672.0),
                            |look| look.row_span(1),
                        ))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .block()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(payment.who),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .block()
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(second_line),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .hidden()
                                .truncate()
                                .text_xs()
                                .line_height(rems(1.0))
                                .at_container_named("list", px(672.0), |look| look.block()),
                        )
                        .child(payment.time),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .h_6()
                                .items_center()
                                .at_container_named("list", px(672.0), |look| look.mr_auto())
                                .below_container_named("list", px(672.0), |look| {
                                    look.order(9999).col_start(2).ml_auto()
                                }),
                        )
                        .child(Badge::new().variant(variant).child(status)),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_right()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .tabular(),
                        )
                        .child(money_of(payment.cents)),
                ),
        )
    }
}

struct PayoutRow {
    key: Key,
    payout: Payout,
}

component!(PayoutRow);

impl PayoutRow {
    #[track_caller]
    pub fn new(payout: Payout) -> Self {
        Self {
            key: Key::here(),
            payout,
        }
    }
}

impl RenderOnce for PayoutRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { payout, .. } = self;

        let (status, variant) = payout_badge_of(payout.has_arrived);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .py_2p5()
                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0)),
            )
            .child(
                BankIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_4()
                        .flex_shrink_0(),
                ),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(payout.day),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("Payout {}, account ending 0618", payout.id)),
                    ),
            )
            .child(Badge::new().variant(variant).child(status))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex_shrink_0()
                            .text_right()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular()
                            .at_container(px(512.0), |look| look.w_24()),
                    )
                    .child(money_of(payout.cents)),
            )
    }
}

pub struct PayoutList {
    key: Key,
    desk: Signal<Console>,
}

component!(PayoutList);

#[allow(dead_code)]
impl PayoutList {
    #[track_caller]
    pub fn new(desk: Signal<Console>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for PayoutList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let payouts = desk.read().payouts.clone();
        div()
            .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
            .role(Role::List)
            .aria_label("Payouts")
            .children(
                payouts
                    .into_iter()
                    .map(|payout| PayoutRow::new(payout).key(payout.id.to_string())),
            )
    }
}

pub struct PaymentList {
    key: Key,
    desk: Signal<Console>,
}

component!(PaymentList);

#[allow(dead_code)]
impl PaymentList {
    #[track_caller]
    pub fn new(desk: Signal<Console>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for PaymentList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let desk = desk;
        let payments = desk.read().shown();
        let query = desk.read().query.clone();
        let has_filter = desk.read().tab == Tab::Payments;
        let filter = desk.read().filter.clone();
        let title = desk.read().tab.label();
        div()
            .look(
                Look::new()
                    .container_named("list")
                    .flex()
                    .min_h_0()
                    .flex_1()
                    .flex_col()
                    .gap_2(),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .relative()
                                    .min_w_0()
                                    .flex_1()
                                    .at_container_named("list", px(672.0), |look| look.max_w_72()),
                            )
                            .on_key_down(move |_: KeyDownEvent| stop_propagation())
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .top_1_2()
                                        .left_2p5()
                                        .size_4()
                                        .translate_y(relative(-0.5)),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .r#type("search")
                                    .aria_label("Search by name, item or number")
                                    .placeholder("Name, item or number")
                                    .value(query)
                                    .on_value_change({
                                        let desk = desk.clone();
                                        move |text: String| desk.write().query = text
                                    }),
                            ),
                    )
                    .when(has_filter, |parent| {
                        parent.child(
                            ChoiceMenu::new(filter_choices())
                                .look(Look::new().w(rems(7.0)))
                                .label("Status")
                                .value(filter)
                                .on_change({
                                    let desk = desk.clone();
                                    move |filter: String| desk.write().filter = filter
                                }),
                        )
                    }),
            )
            .when(payments.is_empty(), |parent| {
                parent.child(
                    EmptyState::new()
                        .title("Nothing matches")
                        .description("Try another name or show every status."),
                )
            })
            .child(
                div()
                    .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
                    .role(Role::List)
                    .aria_label(title)
                    .children(payments.into_iter().map(|payment| {
                        PaymentRow::new(payment.clone(), desk).key(payment.id.to_string())
                    })),
            )
    }
}

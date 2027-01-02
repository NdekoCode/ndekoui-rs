use gpui::ClickEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::ui::auth_card::StepSwap;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::sparkline::{TrendText, figure_of, money_of};

use super::parts::market::listing_of;
use super::parts::panel::{FigureRow, Panel, SIMULATED, SymbolCell};
use super::parts::ticket::{Order, OrderKind, OrderTicket, Side};

const SYMBOL: &str = "KAIO";

const START_CASH: f64 = 4_250.0;

const START_HELD: u32 = 24;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Account {
    cash: f64,
    held: u32,
}

const START: Account = Account {
    cash: START_CASH,
    held: START_HELD,
};

fn is_filled_now(order: &Order) -> bool {
    order.kind == OrderKind::Market
}

fn account_after(account: Account, order: &Order) -> Account {
    match order.side {
        Side::Buy => {
            let cash = account.cash - order.total();
            let bought = account.held + order.quantity;
            let mut held = account.held;
            if is_filled_now(order) {
                held = bought;
            }
            Account { cash, held }
        }
        Side::Sell => {
            let mut cash = account.cash;
            if is_filled_now(order) {
                cash += order.total();
            }
            let held = account.held.saturating_sub(order.quantity);
            Account { cash, held }
        }
    }
}

fn result_title_of(order: &Order) -> &'static str {
    if is_filled_now(order) {
        return "Order filled";
    }
    "Order resting in the book"
}

fn step_of(placed: Option<Order>) -> &'static str {
    if placed.is_some() {
        return "placed";
    }
    "ticket"
}

fn total_label_of(side: Side) -> &'static str {
    match side {
        Side::Buy => "Cash set aside",
        Side::Sell => "Proceeds after the fee",
    }
}

struct Receipt {
    key: Key,
    order: Order,
    account: Account,
    on_again: EventHandler<()>,
}

component!(Receipt);

impl Receipt {
    #[track_caller]
    pub fn new(order: Order, account: Account) -> Self {
        Self {
            key: Key::here(),
            order,
            account,
            on_again: Callback::new(|_| {}),
        }
    }

    pub fn on_again(mut self, on_again: impl Fn(()) + 'static) -> Self {
        self.on_again = Callback::new(on_again);
        self
    }
}

impl RenderOnce for Receipt {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            order,
            account,
            on_again,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .px_4()
                    .pt_6()
                    .pb_4(),
            )
            .child(
                DrawnCheck::new()
                    .tone(DrawnCheckTone::Success)
                    .label("Done"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1().text_center())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(result_title_of(&order)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .tabular(),
                            )
                            .child(format!(
                                "{} at {}",
                                order.words(),
                                figure_of(order.price, 2)
                            )),
                    ),
            )
            .child(
                div()
                    .look(Look::new().w_full())
                    .child(FigureRow::new().label("Fee").child(money_of(order.fee())))
                    .child(
                        FigureRow::new()
                            .label(total_label_of(order.side))
                            .child(money_of(order.total())),
                    )
                    .child(
                        FigureRow::new()
                            .label("Buying power left")
                            .child(money_of(account.cash)),
                    )
                    .child(
                        FigureRow::new()
                            .label("Shares free to sell")
                            .child(account.held.to_string()),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Lg)
                    .on_click(move |_| on_again.call(()))
                    .child("Write another order"),
            )
    }
}

pub struct Trading04 {
    key: Key,
}

component!(Trading04);
ndekoui_gpui::default_new!(Trading04);

#[allow(dead_code)]
impl Trading04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let listing = listing_of(SYMBOL);
        let account = use_signal(window, cx, || START);
        let placed = use_signal(window, cx, || None::<Order>);
        let place = {
            let account = account.clone();
            let placed = placed.clone();
            move |order: Order| {
                let next = account_after(account(), &order);
                account.set(next);
                placed.set(Some(order));
            }
        };
        let reset = {
            let account = account.clone();
            let placed = placed.clone();
            move |_: ClickEvent| {
                account.set(START);
                placed.set(None);
                toast::message("Demo account reset", ToastOptions::new());
            }
        };

        Panel::new()
            .look(Look::new().max_w_96())
            .title("Order ticket")
            .note(SIMULATED)
            .actions(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(reset)
                    .child("Reset")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_4()
                            .pb_3(),
                    )
                    .child(SymbolCell::new().symbol(listing.symbol).name(listing.name))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_end().tabular())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(figure_of(listing.price, 2)),
                            )
                            .child(
                                TrendText::new()
                                    .look(Look::new().text_xs().line_height(rems(1.0)))
                                    .value(listing.change()),
                            ),
                    ),
            )
            .child(StepSwap::new().step_key(step_of(placed())).content({
                let listing = listing.clone();
                move || {
                    if let Some(order) = placed() {
                        Receipt::new(order, account())
                            .on_again({
                                let placed = placed.clone();
                                move |_| placed.set(None)
                            })
                            .into_any_element()
                    } else {
                        OrderTicket::new()
                            .symbol(SYMBOL)
                            .last(listing.price)
                            .cash(account().cash)
                            .held(account().held)
                            .verb("Place")
                            .on_place(place.clone())
                            .into_any_element()
                    }
                }
            }))
    }
}

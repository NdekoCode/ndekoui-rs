pub mod hold_button;
pub mod keypad;
pub mod live;
pub mod market;
pub mod panel;
pub mod ticket;

use gpui::Role;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronLeftIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::auth_card::StepSwap;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{Sparkline, TrendText, figure_of, money_of};

use self::hold_button::HoldButton;
use self::keypad::Keypad;
use self::live::{Board, Quote, use_live_board};
use self::market::{day_values_of, listing_of};
use self::panel::{FigureRow, SIMULATED, SymbolCell};
use self::ticket::{Order, OrderKind, Side, affordable_of, quantity_from};

fn stage_look() -> Look {
    Look::new()
        .mx_auto()
        .flex()
        .w_full()
        .max_w(rems(28.0))
        .justify_center()
        .p_3()
        .sm(|look| look.p_6())
}

fn screen_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_h(rems(41.0))
        .w_full()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn quote_row_look() -> Look {
    Look::new()
        .flex()
        .h(rems(3.5))
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn part_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .h_8()
        .flex_1()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

const PARTS: [(&str, f64); 3] = [("A quarter", 0.25), ("Half", 0.5), ("All", 1.0)];

const SHOWN: [&str; 7] = ["KAIO", "HLDN", "LMRA", "NVRA", "SLTA", "FRNW", "TDWL"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Pick,
    Amount,
    Review,
    Done,
}

impl Step {
    fn key(self) -> &'static str {
        match self {
            Self::Pick => "pick",
            Self::Amount => "amount",
            Self::Review => "review",
            Self::Done => "done",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Pick => "Choose a company",
            Self::Amount => "How many shares",
            Self::Review => "Check the order",
            Self::Done => "Order filled",
        }
    }

    fn before(self) -> Option<Self> {
        match self {
            Self::Amount => Some(Self::Pick),
            Self::Review => Some(Self::Amount),
            Self::Pick | Self::Done => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stake {
    symbol: &'static str,
    quantity: u32,
}

#[derive(Clone, Debug, PartialEq)]
struct Wallet {
    cash: f64,
    stakes: Vec<Stake>,
}

impl Wallet {
    fn new() -> Self {
        Self {
            cash: 3_150.0,
            stakes: vec![Stake {
                symbol: "HLDN",
                quantity: 12,
            }],
        }
    }

    fn held(&self, symbol: &str) -> u32 {
        let found = self.stakes.iter().find(|stake| stake.symbol == symbol);
        found.map_or(0, |stake| stake.quantity)
    }

    fn most(&self, side: Side, symbol: &str, price: f64) -> u32 {
        match side {
            Side::Buy => affordable_of(self.cash, price),
            Side::Sell => self.held(symbol),
        }
    }

    fn take(&mut self, order: Order) {
        let before = self.held(order.symbol);
        let after = match order.side {
            Side::Buy => {
                self.cash -= order.total();
                before + order.quantity
            }
            Side::Sell => {
                self.cash += order.total();
                before.saturating_sub(order.quantity)
            }
        };
        self.stakes.retain(|stake| stake.symbol != order.symbol);
        if after > 0 {
            self.stakes.push(Stake {
                symbol: order.symbol,
                quantity: after,
            });
        }
    }
}

fn side_segments() -> Vec<Segment> {
    vec![Segment::new("buy", "Buy"), Segment::new("sell", "Sell")]
}

fn quotes_of(board: &Board) -> Vec<Quote> {
    SHOWN
        .into_iter()
        .map(|symbol| board.quote(symbol))
        .collect()
}

fn order_of(symbol: &'static str, side: Side, text: &str, price: f64) -> Order {
    Order {
        symbol,
        side,
        kind: OrderKind::Market,
        quantity: quantity_from(text).unwrap_or(0),
        price,
    }
}

fn share_word_of(quantity: u32) -> &'static str {
    if quantity == 1 {
        return "share";
    }
    "shares"
}

fn room_words_of(side: Side, most: u32) -> String {
    let word = share_word_of(most);
    match side {
        Side::Buy => format!("Your cash covers {most} {word}"),
        Side::Sell => format!("You hold {most} {word}"),
    }
}

fn is_too_many(order: &Order, most: u32) -> bool {
    order.quantity > most
}

fn room_look_of(is_too_many: bool) -> Look {
    if is_too_many {
        return Look::new()
            .text_color(theme().destructive_ink)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .tabular();
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
        .tabular()
}

fn part_text_of(most: u32, share: f64) -> String {
    let part = f64::from(most) * share;
    let part = part.floor().max(1.0);
    format!("{part:.0}")
}

fn held_words_of(held: u32) -> String {
    let word = share_word_of(held);
    format!("You hold {held} {word}")
}

fn total_label_of(side: Side) -> &'static str {
    match side {
        Side::Buy => "You pay about",
        Side::Sell => "You receive about",
    }
}

fn step_dot_of(place: usize, step: Step) -> Look {
    let reached = match step {
        Step::Pick => 0,
        Step::Amount => 1,
        Step::Review => 2,
        Step::Done => 3,
    };
    let base =
        Look::new()
            .h_1()
            .flex_1()
            .rounded_full()
            .transition(Moves::COLORS, 200, Curve::Default);
    if place <= reached {
        return cn([base, Look::new().bg(theme().primary)]);
    }
    cn([base, Look::new().bg(theme().foreground.opacity(0.1))])
}

fn spoken_of(step: Step, order: &Order) -> String {
    if step == Step::Done {
        let words = order.words();
        return format!("Filled: {words}");
    }
    step.title().to_string()
}

struct PickStep {
    key: Key,
    board: Board,
    wallet: Wallet,
    on_pick: EventHandler<&'static str>,
}

component!(PickStep);

impl PickStep {
    #[track_caller]
    pub fn new(board: Board, wallet: Wallet) -> Self {
        Self {
            key: Key::here(),
            board,
            wallet,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for PickStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            board,
            wallet,
            on_pick,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().px_2())
            .role(Role::List)
            .children(quotes_of(&board).into_iter().map(|quote| {
                div().id(quote.listing.symbol).child(
                    html::button()
                        .look(quote_row_look())
                        .on_click({
                            let on_pick = on_pick.clone();
                            let quote = quote.clone();
                            move |_| on_pick.call(quote.listing.symbol)
                        })
                        .child(
                            div().look(Look::new().min_w_0().flex_1()).child(
                                SymbolCell::new()
                                    .symbol(quote.listing.symbol)
                                    .name(quote.listing.name),
                            ),
                        )
                        .when(wallet.held(quote.listing.symbol) > 0, |parent| {
                            parent.child(
                                Badge::new()
                                    .variant(BadgeVariant::Outline)
                                    .child(format!("{} held", wallet.held(quote.listing.symbol))),
                            )
                        })
                        .child(
                            Sparkline::new()
                                .look(Look::new().w(rems(3.5)).flex_shrink_0())
                                .values(day_values_of(quote.listing, 24))
                                .label(format!("{} today", quote.listing.symbol)),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .w_16()
                                        .flex_shrink_0()
                                        .flex_col()
                                        .items_end()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .tabular(),
                                )
                                .child(figure_of(quote.price, 2))
                                .child(
                                    TrendText::new()
                                        .look(Look::new().text_xs().line_height(rems(1.0)))
                                        .value(quote.change()),
                                ),
                        ),
                )
            }))
    }
}

struct OrderFacts {
    key: Key,
    order: Order,
}

component!(OrderFacts);

impl OrderFacts {
    #[track_caller]
    pub fn new(order: Order) -> Self {
        Self {
            key: Key::here(),
            order,
        }
    }
}

impl RenderOnce for OrderFacts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { order, .. } = self;

        div()
            .look(Look::new().flex().flex_col())
            .child(
                FigureRow::new()
                    .label("Shares")
                    .child(order.quantity.to_string()),
            )
            .child(
                FigureRow::new()
                    .label("Price now")
                    .child(figure_of(order.price, 2)),
            )
            .child(FigureRow::new().label("Fee").child(money_of(order.fee())))
            .child(
                FigureRow::new()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .label(total_label_of(order.side))
                    .child(money_of(order.total())),
            )
    }
}

pub struct TradingBlock04 {
    key: Key,
}

component!(TradingBlock04);
ndekoui_gpui::default_new!(TradingBlock04);

#[allow(dead_code)]
impl TradingBlock04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TradingBlock04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Pick);
        let symbol = use_signal(window, cx, || "KAIO");
        let side = use_signal(window, cx, || Side::Buy);
        let text = use_signal(window, cx, || "0".to_string());
        let wallet = use_signal(window, cx, Wallet::new);
        let filled = use_signal(window, cx, || None::<Order>);
        let is_running = use_signal(window, cx, || true);
        let board = use_live_board(window, cx, is_running);
        let live = board();
        let shown_step = step();
        let quote = live.quote(symbol());
        let listing = listing_of(symbol());
        let order = order_of(symbol(), side(), &text.read(), quote.price);
        let most = wallet.read().most(side(), symbol(), quote.price);
        let has_too_many = is_too_many(&order, most);
        let is_ready = order.quantity > 0 && !has_too_many;
        let done_order = filled().unwrap_or(order);
        let held = wallet.read().held(symbol());
        let confirm = {
            let order = order.clone();
            let step = step.clone();
            let wallet = wallet.clone();
            move |_: ()| {
                wallet.write().take(order);
                filled.set(Some(order));
                step.set(Step::Done);
            }
        };
        let content = Drawing::new({
            let listing = listing.clone();
            {
                let done_order = done_order.clone();
                let shown_step = shown_step.clone();
                let step = step.clone();
                let wallet = wallet.clone();
                move || match shown_step {
                    Step::Pick => PickStep::new(live.clone(), wallet())
                        .on_pick({
                            let side = side.clone();
                            let step = step.clone();
                            let symbol = symbol.clone();
                            let text = text.clone();
                            move |next: &'static str| {
                                symbol.set(next);
                                side.set(Side::Buy);
                                text.set("0".to_string());
                                step.set(Step::Amount);
                            }
                        })
                        .into_any_element(),
                    Step::Amount => div()
                        .look(Look::new().flex().flex_1().flex_col().gap_4().px_4().pb_4())
                        .child(
                            div()
                                .look(Look::new().flex().items_center().justify_between().gap_3())
                                .child(SymbolCell::new().symbol(listing.symbol).name(listing.name))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .tabular(),
                                        )
                                        .child(figure_of(quote.price, 2)),
                                ),
                        )
                        .child(
                            Segments::new()
                                .look(Look::new().w_full())
                                .value(side().id())
                                .segments(side_segments())
                                .label("Side")
                                .on_value_change({
                                    let side = side.clone();
                                    move |id: String| side.set(Side::from_id(&id))
                                }),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_1()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap_1()
                                        .py_2()
                                        .text_center(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(rems(3.0))
                                                .line_height(rems(3.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .tabular(),
                                        )
                                        .child(text.to_string()),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0))
                                                .tabular(),
                                        )
                                        .child(money_of(order.value())),
                                )
                                .child(
                                    div()
                                        .look(room_look_of(has_too_many))
                                        .child(room_words_of(side(), most)),
                                ),
                        )
                        .child(div().look(Look::new().flex().gap_1p5()).children(
                            PARTS.into_iter().map(|(label, share)| {
                                html::button()
                                    .key(label)
                                    .look(part_look())
                                    .disabled(most == 0)
                                    .on_click({
                                        let most = most.clone();
                                        let text = text.clone();
                                        move |_| text.set(part_text_of(most, share))
                                    })
                                    .child(label)
                            }),
                        ))
                        .child(Keypad::new().value(text()).on_change({
                            let text = text.clone();
                            move |next: String| text.set(next)
                        }))
                        .child(
                            Button::new()
                                .look(Look::new().w_full())
                                .size(ButtonSize::Lg)
                                .disabled(!is_ready)
                                .on_click({
                                    let step = step.clone();
                                    move |_| step.set(Step::Review)
                                })
                                .child("Check the order"),
                        )
                        .into_any_element(),
                    Step::Review => div()
                        .look(Look::new().flex().flex_1().flex_col().gap_4().px_4().pb_4())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_1()
                                        .flex_col()
                                        .justify_center()
                                        .gap_5(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_center()
                                                .text_2xl()
                                                .line_height(rems(2.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .balance()
                                                .tabular(),
                                        )
                                        .child(order.words()),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.03))
                                                .rounded(theme().radius_lg)
                                                .px_4()
                                                .py_3(),
                                        )
                                        .child(OrderFacts::new(order)),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_center()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("The price keeps moving until you confirm."),
                                ),
                        )
                        .child(
                            HoldButton::new()
                                .label(format!("Hold to {}", side().id()))
                                .disabled(!is_ready)
                                .on_complete(confirm.clone()),
                        )
                        .into_any_element(),
                    Step::Done => div()
                        .look(Look::new().flex().flex_1().flex_col().gap_4().px_4().pb_4())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_1()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap_3()
                                        .text_center(),
                                )
                                .child(
                                    DrawnCheck::new()
                                        .tone(DrawnCheckTone::Success)
                                        .label("Done"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_lg()
                                                .line_height(rems(1.75))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .tabular(),
                                        )
                                        .child(done_order.words()),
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
                                            "Filled at {}. {}.",
                                            figure_of(done_order.price, 2),
                                            held_words_of(held)
                                        )),
                                ),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().w_full())
                                .size(ButtonSize::Lg)
                                .on_click({
                                    let step = step.clone();
                                    move |_| step.set(Step::Pick)
                                })
                                .child("Back to the list"),
                        )
                        .into_any_element(),
                }
            }
        });
        div().look(stage_look()).child(
            div()
                .look(screen_look())
                .role(Role::Region)
                .aria_label("Place an order")
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_3().px_4().pt_4().pb_3())
                        .child(
                            div()
                                .look(Look::new().flex().gap_1())
                                .data("aria-hidden", true)
                                .children((0..4_usize).map(|place| {
                                    div().id(place).look(step_dot_of(place, shown_step))
                                })),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().min_h_8().items_center().gap_2())
                                .when_some(shown_step.before(), |parent, before| {
                                    parent.child(
                                        Button::new()
                                            .look(Look::new().ml_neg_2())
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label("Go back")
                                            .on_click(move |_| step.set(before))
                                            .child(ChevronLeftIcon::new()),
                                    )
                                })
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .min_w_0()
                                                .flex_1()
                                                .truncate()
                                                .text_base()
                                                .line_height(rems(1.5))
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                        .child(shown_step.title()),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .tabular(),
                                        )
                                        .child(div().look(Look::new().sr_only()).child("Cash "))
                                        .child(money_of(wallet.read().cash)),
                                ),
                        )
                        .child(
                            Badge::new()
                                .look(Look::new().self_start())
                                .variant(BadgeVariant::Secondary)
                                .child(SIMULATED),
                        ),
                )
                .child(StepSwap::new().step_key(shown_step.key()).content(move || {
                    div()
                        .look(Look::new().flex().min_h(rems(33.0)).flex_col())
                        .child(content.clone())
                }))
                .child(LiveRegion::new().message(spoken_of(shown_step, &done_order))),
        )
    }
}

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{figure_of, money_of, percent_change_of, signed_percent_of};

use super::parts::market::{Listing, cents_of, listing_of};
use super::parts::panel::{FigureRow, Panel, SIMULATED};

const SYMBOL: &str = "KAIO";

const SHARES_PER_CONTRACT: f64 = 100.0;

const STRIKE_STEP: f64 = 2.5;

const STRIKES: usize = 9;

fn chain_grid_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Fr(1.0), Track::Rem(4.5), Track::Fr(1.0)])
        .items_stretch()
        .text_size(px(13.0))
        .tabular()
}

fn price_cell_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_2()
        .px_4()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().foreground)
        })
}

fn in_the_money_look() -> Look {
    Look::new().bg(theme().foreground.opacity(0.035))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Right {
    Call,
    Put,
}

fn right_word_of(right: Right) -> &'static str {
    match right {
        Right::Call => "call",
        Right::Put => "put",
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Expiry {
    id: &'static str,
    label: &'static str,
    days: f64,
}

const EXPIRIES: [Expiry; 3] = [
    Expiry {
        id: "week",
        label: "Jan 2",
        days: 15.0,
    },
    Expiry {
        id: "month",
        label: "Jan 16",
        days: 29.0,
    },
    Expiry {
        id: "quarter",
        label: "Mar 20",
        days: 92.0,
    },
];

fn expiry_from(id: &str) -> Expiry {
    let found = EXPIRIES.into_iter().find(|expiry| expiry.id == id);
    found.unwrap_or(EXPIRIES[1])
}

fn expiry_segments() -> Vec<Segment> {
    EXPIRIES
        .iter()
        .map(|expiry| Segment::new(expiry.id, expiry.label))
        .collect()
}

fn strikes_of(listing: &Listing) -> Vec<f64> {
    let nearest = (listing.price / STRIKE_STEP).round() * STRIKE_STEP;
    let half = (STRIKES / 2) as f64;
    let lowest = nearest - half * STRIKE_STEP;
    (0..STRIKES)
        .map(|place| lowest + place as f64 * STRIKE_STEP)
        .collect()
}

fn inner_value_of(right: Right, strike: f64, last: f64) -> f64 {
    let gap = match right {
        Right::Call => last - strike,
        Right::Put => strike - last,
    };
    gap.max(0.0)
}

fn premium_of(right: Right, strike: f64, last: f64, days: f64) -> f64 {
    let spread = last * 0.42 * (days / 365.0).sqrt();
    let distance = (strike - last) / spread;
    let time_value = spread * 0.4 * (-0.5 * distance * distance).exp();
    cents_of(inner_value_of(right, strike, last) + time_value).max(0.01)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Contract {
    right: Right,
    strike: f64,
}

fn break_even_of(contract: &Contract, premium: f64) -> f64 {
    match contract.right {
        Right::Call => contract.strike + premium,
        Right::Put => contract.strike - premium,
    }
}

fn contract_words_of(contract: &Contract, expiry: &Expiry) -> String {
    let strike = figure_of(contract.strike, 2);
    let right = right_word_of(contract.right);
    let label = expiry.label;
    format!("{SYMBOL} {strike} {right}, {label}")
}

fn need_words_of(contract: &Contract, premium: f64, last: f64) -> String {
    let break_even = break_even_of(contract, premium);
    let move_needed = signed_percent_of(percent_change_of(last, break_even));
    let price = figure_of(break_even, 2);
    let side = match contract.right {
        Right::Call => "above",
        Right::Put => "below",
    };
    format!("Pays off {side} {price} at expiry, a move of {move_needed} from here.")
}

fn cell_look_of(contract: &Contract, last: f64) -> Look {
    let is_inside = inner_value_of(contract.right, contract.strike, last) > 0.0;
    if is_inside {
        return cn([price_cell_look(), in_the_money_look()]);
    }
    price_cell_look()
}

fn cell_label_of(contract: &Contract, premium: f64) -> String {
    let strike = figure_of(contract.strike, 2);
    let right = right_word_of(contract.right);
    let price = figure_of(premium, 2);
    format!("{strike} {right} at {price}")
}

fn time_value_text_of(contract: &Contract, premium: f64, last: f64) -> String {
    let inner = inner_value_of(contract.right, contract.strike, last);
    figure_of(premium - inner, 2)
}

fn is_line_before(strikes: &[f64], index: usize, last: f64) -> bool {
    let Some(strike) = strikes.get(index) else {
        return false;
    };
    let previous = index.checked_sub(1).and_then(|place| strikes.get(place));
    let was_below = previous.is_some_and(|previous| *previous < last);
    was_below && *strike >= last
}

struct ContractCell {
    key: Key,
    contract: Contract,
    last: f64,
    days: f64,
    is_picked: bool,
    on_pick: EventHandler<Contract>,
}

component!(ContractCell);

impl ContractCell {
    #[track_caller]
    pub fn new(contract: Contract) -> Self {
        Self {
            key: Key::here(),
            contract,
            last: 0.0,
            days: 0.0,
            is_picked: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn last(mut self, last: f64) -> Self {
        self.last = last;
        self
    }

    pub fn days(mut self, days: f64) -> Self {
        self.days = days;
        self
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(Contract) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for ContractCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            contract,
            last,
            days,
            is_picked,
            on_pick,
            ..
        } = self;

        let premium = premium_of(contract.right, contract.strike, last, days);
        html::button()
            .look(cell_look_of(&contract, last))
            .aria_pressed(is_picked)
            .aria_label(cell_label_of(&contract, premium))
            .on_click({
                let contract = contract.clone();
                move |_| on_pick.call(contract)
            })
            .child(
                div()
                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                    .child(figure_of(premium, 2)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(time_value_text_of(&contract, premium, last)),
            )
    }
}

pub struct Trading18 {
    key: Key,
}

component!(Trading18);
ndekoui_gpui::default_new!(Trading18);

#[allow(dead_code)]
impl Trading18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading18 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let listing = listing_of(SYMBOL);
        let last = listing.price;
        let strikes = strikes_of(listing);
        let expiry_id = use_signal(window, cx, || "month".to_string());
        let picked = use_signal(window, cx, || Contract {
            right: Right::Call,
            strike: 95.0,
        });
        let expiry = expiry_from(&expiry_id.read());
        let contract = picked();
        let premium = premium_of(contract.right, contract.strike, last, expiry.days);
        let pick = move |contract: Contract| picked.set(contract);
        Panel::new()
            .look(Look::new().max_w(rems(32.0)))
            .title(format!("{SYMBOL} options"))
            .note(SIMULATED)
            .actions(
                Segments::new()
                    .value(expiry_id())
                    .segments(expiry_segments())
                    .label("Expiry")
                    .on_value_change(move |id: String| expiry_id.set(id))
                    .into_any_element(),
            )
            .child(
                div()
                    .look(cn([
                        chain_grid_look(),
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .pb_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    ]))
                    .child(
                        div()
                            .look(Look::new().flex().justify_between().px_4())
                            .child(div().child("Call"))
                            .child(div().child("Time value")),
                    )
                    .child(div().look(Look::new().text_center()).child("Strike"))
                    .child(
                        div()
                            .look(Look::new().flex().justify_between().px_4())
                            .child(div().child("Put"))
                            .child(div().child("Time value")),
                    ),
            )
            .child(
                div()
                    .look(Look::new())
                    .role(Role::Group)
                    .aria_label("Contracts by strike")
                    .children(strikes.iter().copied().enumerate().map(|(index, strike)| {
                        div()
                            .id(index)
                            .when(is_line_before(&strikes, index, last), |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().primary_ink)
                                                .flex()
                                                .h_6()
                                                .items_center()
                                                .gap_2()
                                                .px_4()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .tabular(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().primary.opacity(0.3))
                                                        .h_px()
                                                        .flex_1(),
                                                )
                                                .data("aria-hidden", true),
                                        )
                                        .child(format!("{SYMBOL} at {}", figure_of(last, 2)))
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().primary.opacity(0.3))
                                                        .h_px()
                                                        .flex_1(),
                                                )
                                                .data("aria-hidden", true),
                                        ),
                                )
                            })
                            .child(
                                div()
                                    .look(chain_grid_look())
                                    .child(
                                        ContractCell::new(Contract {
                                            right: Right::Call,
                                            strike,
                                        })
                                        .last(last)
                                        .days(expiry.days)
                                        .is_picked(
                                            contract
                                                == Contract {
                                                    right: Right::Call,
                                                    strike,
                                                },
                                        )
                                        .on_pick(pick),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(figure_of(strike, 2)),
                                    )
                                    .child(
                                        ContractCell::new(Contract {
                                            right: Right::Put,
                                            strike,
                                        })
                                        .last(last)
                                        .days(expiry.days)
                                        .is_picked(
                                            contract
                                                == Contract {
                                                    right: Right::Put,
                                                    strike,
                                                },
                                        )
                                        .on_pick(pick),
                                    ),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .m_3()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(contract_words_of(&contract, &expiry)),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_1().flex().flex_col())
                            .child(
                                FigureRow::new()
                                    .label("One contract, 100 shares")
                                    .child(money_of(premium * SHARES_PER_CONTRACT)),
                            )
                            .child(
                                FigureRow::new()
                                    .label("Most a buyer can lose")
                                    .child(money_of(premium * SHARES_PER_CONTRACT)),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(need_words_of(&contract, premium, last)),
                    ),
            )
    }
}

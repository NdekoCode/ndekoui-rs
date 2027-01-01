use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowUpDownIcon, ChevronRightIcon, SlidersIcon};
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::panel::{
    DetailRow, Illustrative, Outcome, Panel, morph_state_of, use_work,
};
use crate::components::crypto::parts::swap_quote::{
    ImpactLevel, Quote, impact_level_of, quote_of, rate_words_of, slippage_segments,
    swap_problem_of,
};
use crate::components::crypto::parts::token_field::TokenField;
use crate::components::crypto::parts::wallet::{token_amount_of, token_of, usd_of};
use crate::components::ui::amount_input::{number_of, plain_amount_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::popover::{Align, Popover, PopoverContent, PopoverTrigger};
use crate::components::ui::segments::Segments;
use crate::components::ui::status_orb::StatusOrbTone;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const QUOTE_MS: u64 = 450;

const SWAP_MS: u64 = 1500;

fn flip_look() -> Look {
    Look::new()
        .border_color(theme().card)
        .bg(theme().card)
        .absolute()
        .left_1_2()
        .top_1_2()
        .z(10)
        .translate(relative(-0.5), relative(-0.5))
        .rounded(theme().radius_md)
        .border_4()
        .hover(|look| look.bg(theme().muted))
}

fn route_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_end()
        .gap_1p5()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pair {
    from: &'static str,
    to: &'static str,
}

fn pair_from(pair: Pair, picked: &'static str) -> Pair {
    let is_same = picked == pair.to;
    if is_same {
        return Pair {
            from: picked,
            to: pair.from,
        };
    }
    Pair {
        from: picked,
        to: pair.to,
    }
}

fn pair_to(pair: Pair, picked: &'static str) -> Pair {
    let is_same = picked == pair.from;
    if is_same {
        return Pair {
            from: pair.to,
            to: picked,
        };
    }
    Pair {
        from: pair.from,
        to: picked,
    }
}

fn quote_for(pair: Pair, amount: &str, slippage: &str) -> Quote {
    let from = token_of(pair.from);
    let to = token_of(pair.to);
    quote_of(from, to, number_of(amount), number_of(slippage))
}

fn problem_for(pair: Pair, amount: &str) -> Option<String> {
    let from = token_of(pair.from);
    let to = token_of(pair.to);
    swap_problem_of(from, to, number_of(amount))
}

fn received_text_of(quote: &Quote) -> String {
    if quote.received <= 0.0 {
        return String::new();
    }
    plain_amount_of(quote.received, 6)
}

fn idle_label_of(problem: Option<String>, pair: Pair) -> String {
    let ready = format!("Swap {} for {}", pair.from, pair.to);
    problem.unwrap_or(ready)
}

fn impact_words_of(impact: f64) -> String {
    let is_tiny = impact < 0.01;
    if is_tiny {
        return "Under 0.01%".to_string();
    }
    format!("{impact:.2}%")
}

fn done_words_of(pair: Pair, amount: &str, received: f64) -> String {
    let paid = token_amount_of(number_of(amount), pair.from);
    let got = token_amount_of(received, pair.to);
    format!("{paid} became {got}.")
}

struct SlippageMenu {
    key: Key,
    slippage: String,
    on_change: EventHandler<String>,
}

component!(SlippageMenu);

impl SlippageMenu {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            slippage: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn slippage(mut self, slippage: impl Into<String>) -> Self {
        self.slippage = slippage.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for SlippageMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            slippage,
            on_change,
            ..
        } = self;

        Popover::new()
            .child(
                PopoverTrigger::new()
                    .look(button_variants(ButtonVariant::Ghost, ButtonSize::Sm))
                    .aria_label(format!("Slippage, {slippage}%"))
                    .child(SlidersIcon::new().look(Look::new().size_3p5()))
                    .child(
                        div().look(Look::new().tabular()).child(format!("{slippage}%")),
                    ),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w_64().p_3())
                    .align(Align::End)
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Slippage limit"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        "If the price moves against you by more than this, the swap is cancelled.",
                                    ),
                            )
                            .child(
                                Segments::new()
                                    .value(slippage)
                                    .segments(slippage_segments())
                                    .label("Slippage limit")
                                    .on_value_change(move |event| on_change.call(event)),
                            ),
                    ),
            )
    }
}

pub struct SwapCard {
    key: Key,
}

component!(SwapCard);
ndekoui_gpui::default_new!(SwapCard);

#[allow(dead_code)]
impl SwapCard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SwapCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pair = use_signal(window, cx, || Pair {
            from: "TRN",
            to: "VELD",
        });
        let amount = use_signal(window, cx, || "2.5".to_string());
        let slippage = use_signal(window, cx, || "0.5".to_string());
        let is_quoting = use_signal(window, cx, || false);
        let is_swapping = use_signal(window, cx, || false);
        let accepts_impact = use_signal(window, cx, || false);
        let done = use_signal(window, cx, || None::<String>);
        let check_id = use_id(window, cx);

        let current = pair();
        let quote = quote_for(current, &amount(), &slippage());
        let problem = problem_for(current, &amount());
        let has_quote = problem.is_none();
        let level = impact_level_of(quote.impact);
        let is_severe = has_quote && level == ImpactLevel::Severe;
        let is_unconfirmed = is_severe && !accepts_impact();
        let is_blocked = !has_quote || is_unconfirmed || is_quoting();
        let idle_label = idle_label_of(problem, current);
        let labels = MorphLabels::new(idle_label, "Swapping", "Swapped");
        let from = token_of(current.from);
        let to = token_of(current.to);

        use_work(window, cx, is_quoting, QUOTE_MS, move || {});
        use_work(window, cx, is_swapping, SWAP_MS, {
            let amount = amount.clone();
            let done = done.clone();
            let pair = pair.clone();
            let slippage = slippage.clone();
            move || {
                let quote = quote_for(pair(), &amount(), &slippage());
                let words = done_words_of(pair(), &amount(), quote.received);
                done.set(Some(words));
            }
        });

        let change_pair = {
            let accepts_impact = accepts_impact.clone();
            let is_quoting = is_quoting.clone();
            let pair = pair.clone();
            move |next: Pair| {
                pair.set(next);
                accepts_impact.set(false);
                is_quoting.set(true);
            }
        };
        let flip = {
            let change_pair = change_pair.clone();
            let pair = pair.clone();
            move |_| {
                let current = pair();
                change_pair(Pair {
                    from: current.to,
                    to: current.from,
                });
            }
        };
        let restart = {
            let accepts_impact = accepts_impact.clone();
            let amount = amount.clone();
            let done = done.clone();
            move |_| {
                done.set(None);
                amount.set(String::new());
                accepts_impact.set(false);
            }
        };

        if let Some(words) = done() {
            return Panel::new()
                .title("Swap")
                .child(
                    Outcome::new(StatusOrbTone::Success)
                        .title("Swap complete")
                        .text(words)
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(restart)
                                .child("Make another swap"),
                        ),
                )
                .into_any_element();
        }

        Panel::new()
            .title("Swap")
            .hint("Trade one token for another from your own wallet.")
            .action(
                SlippageMenu::new()
                    .slippage(slippage())
                    .on_change(move |next: String| slippage.set(next))
                    .into_any_element(),
            )
            .child(
                html::tag()
                    .look(Look::new().flex().min_w_0().flex_col().gap_4())
                    .role(Role::Group)
                    .inert(is_swapping())
                    .child(
                        div()
                            .look(Look::new().relative().flex().flex_col().gap_1p5())
                            .child(
                                TokenField::new()
                                    .label("You pay")
                                    .symbol(current.from)
                                    .amount(amount())
                                    .on_token_change({
                                        let change_pair = change_pair.clone();
                                        let pair = pair.clone();
                                        move |picked: &'static str| change_pair(
                                            pair_from(pair(), picked),
                                        )
                                    })
                                    .on_amount_change({
                                        let accepts_impact = accepts_impact.clone();
                                        let is_quoting = is_quoting.clone();
                                        move |next: String| {
                                            amount.set(next);
                                            accepts_impact.set(false);
                                            is_quoting.set(true);
                                        }
                                    }),
                            )
                            .child(
                                Button::new()
                                    .look(flip_look())
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Swap the two tokens around")
                                    .on_click(flip)
                                    .child(ArrowUpDownIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                TokenField::new()
                                    .label("You receive, estimated")
                                    .symbol(current.to)
                                    .amount(received_text_of(&quote))
                                    .on_token_change(move |picked: &'static str| change_pair(
                                        pair_to(pair(), picked),
                                    )),
                            ),
                    )
                    .child(
                        Fold::new()
                            .open(has_quote)
                            .child(
                                html::tag()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_2()
                                            .transition(Moves::OPACITY, 150, Curve::Default)
                                            .when_data("aria-busy", |look| look.opacity(0.5)),
                                    )
                                    .aria_busy(is_quoting())
                                    .child(
                                        DetailRow::new()
                                            .label("Rate")
                                            .child(rate_words_of(from, to, quote.rate)),
                                    )
                                    .child(
                                        DetailRow::new()
                                            .label("Route")
                                            .child(
                                                div()
                                                    .look(route_look())
                                                    .children(
                                                        quote
                                                            .route
                                                            .iter()
                                                            .enumerate()
                                                            .flat_map(|(index, symbol)| {
                                                                Roots::new()
                                                                    .when(
                                                                        index > 0,
                                                                        |parent| {
                                                                            parent
                                                                                .child(
                                                                                    ChevronRightIcon::new()
                                                                                        .look(
                                                                                            Look::new().text_color(theme().muted_foreground).size_3(),
                                                                                        ),
                                                                                )
                                                                        },
                                                                    )
                                                                    .child(
                                                                        TokenMark::new()
                                                                            .seed((*symbol).to_string())
                                                                            .size(TokenMarkSize::Xs),
                                                                    )
                                                                    .child(*symbol)
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        DetailRow::new()
                                            .label("Price impact")
                                            .child(
                                                div().look(level.ink()).child(impact_words_of(quote.impact)),
                                            ),
                                    )
                                    .child(
                                        DetailRow::new()
                                            .label("Swap fee, 0.3%")
                                            .child(usd_of(quote.fee_usd)),
                                    )
                                    .child(
                                        DetailRow::new()
                                            .label("Least you receive")
                                            .child(token_amount_of(quote.least, to.symbol)),
                                    ),
                            ),
                    )
                    .child(
                        Fold::new()
                            .open(is_severe)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().destructive.opacity(0.1))
                                            .flex()
                                            .items_start()
                                            .gap_2p5()
                                            .rounded(theme().radius_lg)
                                            .p_3(),
                                    )
                                    .child(
                                        Checkbox::new()
                                            .look(Look::new().mt_0p5())
                                            .id(check_id.clone())
                                            .checked(accepts_impact())
                                            .on_checked_change(move |next: bool| {
                                                accepts_impact.set(next)
                                            }),
                                    )
                                    .child(
                                        Label::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().destructive_ink)
                                                    .line_height(relative(1.375))
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .r#for(check_id)
                                            .child(
                                                format!(
                                                    "This order is large for the pool. I accept to lose about {:.1}% of its value.",
                                                    quote.impact
                                                ),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        MorphButton::new()
                            .look(Look::new().w_full())
                            .state(morph_state_of(is_swapping()))
                            .labels(labels)
                            .size(ButtonSize::Lg)
                            .disabled(is_blocked)
                            .on_click(move |_| is_swapping.set(true)),
                    ),
            )
            .child(
                Illustrative::new()
                    .text(
                        "Illustrative prices. A swap cannot be undone once it is confirmed.",
                    ),
            )
            .into_any_element()
    }
}

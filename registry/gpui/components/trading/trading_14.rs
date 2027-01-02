use gpui::{ClickEvent, Role};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};
use ndekoui_gpui::{html, toast};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::slider::Slider;
use crate::components::ui::sparkline::money_of;

use super::parts::panel::{ILLUSTRATIVE, Panel};
use super::parts::ticket::Side;

const COUNT: usize = 5;

fn bar_look() -> Look {
    Look::new()
        .flex()
        .h_3()
        .w_full()
        .gap_0p5()
        .overflow_hidden()
        .rounded_full()
}

fn slice_look() -> Look {
    Look::new()
        .h_full()
        .min_w_0()
        .transition(Moves::SIZE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

const SMALLEST_TRADE: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Sleeve {
    name: &'static str,
    color: &'static str,
    value: f64,
}

const SLEEVES: [Sleeve; COUNT] = [
    Sleeve {
        name: "Large companies",
        color: "var(--series-1)",
        value: 21_480.0,
    },
    Sleeve {
        name: "Small companies",
        color: "var(--series-2)",
        value: 6_120.0,
    },
    Sleeve {
        name: "Government bonds",
        color: "var(--series-3)",
        value: 9_300.0,
    },
    Sleeve {
        name: "Property",
        color: "var(--series-4)",
        value: 3_840.0,
    },
    Sleeve {
        name: "Cash",
        color: "var(--series-5)",
        value: 3_260.0,
    },
];

const PLAN: [f64; COUNT] = [40.0, 15.0, 30.0, 10.0, 5.0];

type Shares = [f64; COUNT];

fn first_values() -> Shares {
    SLEEVES.map(|sleeve| sleeve.value)
}

fn sum_of(shares: &Shares) -> f64 {
    shares.iter().sum()
}

fn percent_of(value: f64, total: f64) -> f64 {
    value / total * 100.0
}

fn with_target(targets: Shares, index: usize, percent: f64) -> Shares {
    let mut next = targets;
    if let Some(target) = next.get_mut(index) {
        *target = percent;
    }
    next
}

fn filled_to_hundred(targets: Shares) -> Shares {
    let total = sum_of(&targets);
    if total <= 0.0 {
        return PLAN;
    }
    let mut next = targets.map(|target| (target / total * 100.0).floor());
    let missing = 100.0 - sum_of(&next);
    let mut widest = 0;
    for (index, share) in next.iter().enumerate() {
        if *share > next[widest] {
            widest = index;
        }
    }
    next[widest] += missing;
    next
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Trade {
    name: &'static str,
    side: Side,
    amount: f64,
}

fn trades_of(values: &Shares, targets: &Shares) -> Vec<Trade> {
    let total = sum_of(values);
    let mut trades = Vec::new();
    for (index, sleeve) in SLEEVES.iter().enumerate() {
        let wanted = targets[index] / 100.0 * total;
        let gap = wanted - values[index];
        let is_cash = index + 1 == COUNT;
        let is_small = gap.abs() < SMALLEST_TRADE;
        if is_cash || is_small {
            continue;
        }
        let mut side = Side::Buy;
        if gap < 0.0 {
            side = Side::Sell;
        }
        trades.push(Trade {
            name: sleeve.name,
            side,
            amount: gap.abs(),
        });
    }
    trades
}

fn settled_values_of(values: &Shares, targets: &Shares) -> Shares {
    let total = sum_of(values);
    targets.map(|target| target / 100.0 * total)
}

fn is_whole(targets: &Shares) -> bool {
    let gap = sum_of(targets) - 100.0;
    gap.abs() < 0.01
}

fn total_words_of(targets: &Shares) -> String {
    let total = sum_of(targets);
    let gap = 100.0 - total;
    let size = gap.abs();
    if size < 0.01 {
        return "Targets add up to 100%".to_string();
    }
    if gap > 0.0 {
        return format!("{size:.0}% left to assign");
    }
    format!("{size:.0}% too much")
}

fn total_look_of(is_whole: bool) -> Look {
    if is_whole {
        return Look::new()
            .text_color(theme().success_foreground)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .tabular();
    }
    Look::new()
        .text_color(theme().warning_foreground)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn place_words_of(count: usize) -> String {
    if count == 0 {
        return "Nothing to trade".to_string();
    }
    if count == 1 {
        return "Place 1 trade".to_string();
    }
    format!("Place {count} trades")
}

fn slice_style_of(share: f64, color: &str) -> Look {
    let grow = share.max(0.01);
    Look::new()
        .flex_grow(grow as f32)
        .flex_basis(px(0.0))
        .bg(css_color(color))
}

fn bar_words_of(name: &str, shares: &Shares) -> String {
    let total = sum_of(shares).max(1.0);
    let mut parts = Vec::new();
    for (index, sleeve) in SLEEVES.iter().enumerate() {
        let label = sleeve.name;
        let percent = percent_of(shares[index], total);
        parts.push(format!("{label} {percent:.0}%"));
    }
    let list = parts.join(", ");
    format!("{name}: {list}")
}

struct ShareBar {
    key: Key,
    name: &'static str,
    shares: Shares,
}

component!(ShareBar);

impl ShareBar {
    #[track_caller]
    pub fn new(shares: Shares) -> Self {
        Self {
            key: Key::here(),
            name: "",
            shares,
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for ShareBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, shares, .. } = self;

        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_12()
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(name),
            )
            .child(
                div()
                    .look(bar_look())
                    .role(Role::Image)
                    .aria_label(bar_words_of(name, &shares))
                    .children(SLEEVES.into_iter().enumerate().map(|(index, sleeve)| {
                        div().id(sleeve.name).look(cn([
                            slice_look(),
                            slice_style_of(shares[index], sleeve.color),
                        ]))
                    })),
            )
    }
}

pub struct Trading14 {
    key: Key,
}

component!(Trading14);
ndekoui_gpui::default_new!(Trading14);

#[allow(dead_code)]
impl Trading14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let values = use_signal(window, cx, first_values);
        let targets = use_signal(window, cx, || PLAN);
        let current = values();
        let wanted = targets();
        let total = sum_of(&current);
        let is_ready = is_whole(&wanted);
        let trades = trades_of(&current, &wanted);
        let trade_count = trades.len();
        let place = {
            let targets = targets.clone();
            move |_: ClickEvent| {
                let before = values();
                let next = settled_values_of(&before, &targets());
                values.set(next);
                let undo = ToastAction::new("Undo", {
                    let values = values.clone();
                    move |_| {
                        let values = values;
                        values.set(before);
                    }
                });
                let options = ToastOptions::new().action(undo);
                toast::success("Portfolio rebalanced", options);
            }
        };
        Panel::new()
            .look(Look::new().max_w(rems(32.0)))
            .title("Allocation")
            .note(ILLUSTRATIVE)
            .actions(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular(),
                    )
                    .child(money_of(total))
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2().px_4().pb_4())
                    .child(ShareBar::new(current).name("Today"))
                    .child(ShareBar::new(wanted).name("Target")),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3().px_4().pb_4())
                    .role(Role::List)
                    .children(SLEEVES.into_iter().enumerate().map(|(index, sleeve)| {
                        div()
                            .id(sleeve.name)
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        div()
                                            .look(cn([
                                                Look::new().size_2().flex_shrink_0().rounded_full(),
                                                Look::new().bg(css_color(sleeve.color)),
                                            ]))
                                            .data("aria-hidden", true),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .truncate()
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(sleeve.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .tabular(),
                                            )
                                            .child(format!(
                                                "{:.1}% now",
                                                percent_of(current[index], total)
                                            )),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .w_10()
                                                    .text_right()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(format!("{:.0}%", wanted[index])),
                                    ),
                            )
                            .child(
                                Slider::new()
                                    .value(vec![wanted[index]])
                                    .min(0.0)
                                    .max(100.0)
                                    .step(1.0)
                                    .thumb_labels(vec![format!(
                                        "Target for {}, in percent",
                                        sleeve.name
                                    )])
                                    .on_value_change({
                                        let targets = targets.clone();
                                        move |next: Vec<f64>| {
                                            let percent = next.first().copied().unwrap_or(0.0);
                                            let changed = with_target(targets(), index, percent);
                                            targets.set(changed);
                                        }
                                    }),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_8()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_4(),
                    )
                    .child(
                        div()
                            .look(total_look_of(is_ready))
                            .role(Role::Status)
                            .child(total_words_of(&wanted)),
                    )
                    .when(!is_ready, |parent| {
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| {
                                    let next = filled_to_hundred(targets());
                                    targets.set(next);
                                })
                                .child("Bring to 100%"),
                        )
                    }),
            )
            .child(AnimatedSize::new().when(is_ready, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5().px_4().pt_3())
                        .role(Role::List)
                        .children(trades.into_iter().map(|trade| {
                            div()
                                .id(trade.name)
                                .look(
                                    Look::new()
                                        .flex()
                                        .justify_between()
                                        .gap_3()
                                        .text_size(px(13.0))
                                        .tabular(),
                                )
                                .child(
                                    html::inline()
                                        .child(
                                            div()
                                                .look(cn([
                                                    Look::new().font_weight(FontWeight::MEDIUM),
                                                    trade.side.ink(),
                                                ]))
                                                .child(format!("{} ", trade.side.word())),
                                        )
                                        .child(trade.name),
                                )
                                .child(
                                    div()
                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                        .child(money_of(trade.amount)),
                                )
                        })),
                )
            }))
            .child(
                div().look(Look::new().p_4()).child(
                    Button::new()
                        .look(Look::new().w_full())
                        .size(ButtonSize::Lg)
                        .disabled(!is_ready || trade_count == 0)
                        .on_click(place)
                        .child(place_words_of(trade_count)),
                ),
            )
    }
}

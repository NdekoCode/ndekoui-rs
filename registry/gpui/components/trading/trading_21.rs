use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::candle_chart::{Candle, CandleChart, LineMove, LineTone, PriceLine};
use crate::components::ui::sparkline::{figure_of, money_of, percent_change_of, signed_percent_of};

use super::parts::market::{Interval, candles_of, cents_of, listing_of};
use super::parts::panel::{Panel, SIMULATED};

const SYMBOL: &str = "HLDN";

const SHARES: f64 = 40.0;

const CLOSEST: f64 = 0.25;

const REACH: f64 = 0.2;

const THIN_RATIO: f64 = 1.5;

fn figure_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_col()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .p_3()
        .tabular()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Plan {
    entry: f64,
    stop: f64,
    target: f64,
}

fn first_plan() -> Plan {
    let entry = listing_of(SYMBOL).price;
    Plan {
        entry,
        stop: cents_of(entry * 0.97),
        target: cents_of(entry * 1.06),
    }
}

impl Plan {
    fn moved(self, change: &LineMove) -> Self {
        let entry = self.entry;
        let price = cents_of(change.price);
        match change.id.as_str() {
            "stop" => {
                let stop = price.clamp(entry * (1.0 - REACH), entry - CLOSEST);
                Self { stop, ..self }
            }
            "target" => {
                let target = price.clamp(entry + CLOSEST, entry * (1.0 + REACH));
                Self { target, ..self }
            }
            _ => self,
        }
    }

    fn loss(&self) -> f64 {
        (self.entry - self.stop) * SHARES
    }

    fn gain(&self) -> f64 {
        (self.target - self.entry) * SHARES
    }

    fn ratio(&self) -> f64 {
        self.gain() / self.loss()
    }

    fn lines(&self) -> Vec<PriceLine> {
        vec![
            PriceLine::new("target", "Target", self.target, LineTone::Up).draggable(),
            PriceLine::new("entry", "Entry", self.entry, LineTone::Neutral),
            PriceLine::new("stop", "Stop", self.stop, LineTone::Down).draggable(),
        ]
    }
}

fn plan_candles() -> Vec<Candle> {
    candles_of(listing_of(SYMBOL), Interval::Hour, 120)
}

fn distance_words_of(entry: f64, price: f64) -> String {
    let price_text = figure_of(price, 2);
    let percent = signed_percent_of(percent_change_of(entry, price));
    format!("{price_text}, {percent}")
}

fn ratio_words_of(ratio: f64) -> String {
    format!("{ratio:.1} to 1")
}

fn advice_of(ratio: f64) -> &'static str {
    if ratio < 1.0 {
        return "Risks more than it can win";
    }
    if ratio < THIN_RATIO {
        return "A thin reward";
    }
    "Wins more than it risks"
}

fn ratio_look_of(ratio: f64) -> Look {
    if ratio < THIN_RATIO {
        return cn([
            figure_look(),
            Look::new()
                .bg(theme().warning.opacity(0.1))
                .text_color(theme().warning_foreground),
        ]);
    }
    cn([
        figure_look(),
        Look::new().bg(theme().foreground.opacity(0.04)),
    ])
}

fn loss_figure_look() -> Look {
    Look::new()
        .bg(theme().destructive.opacity(0.1))
        .text_color(theme().destructive_ink)
        .flex()
        .min_w_0()
        .flex_col()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .p_3()
        .tabular()
}

fn gain_figure_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.1))
        .text_color(theme().success_foreground)
        .flex()
        .min_w_0()
        .flex_col()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .p_3()
        .tabular()
}

fn value_look() -> Look {
    Look::new()
        .text_base()
        .line_height(rems(1.25))
        .font_weight(FontWeight::SEMIBOLD)
}

const SAVE: &str = "Save stop and target";

const SAVED: &str = "Stop and target saved";

fn save_words_of(is_saved: bool) -> &'static str {
    if is_saved {
        return SAVED;
    }
    SAVE
}

pub struct Trading21 {
    key: Key,
}

component!(Trading21);
ndekoui_gpui::default_new!(Trading21);

#[allow(dead_code)]
impl Trading21 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading21 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let candles = use_hook(window, cx, plan_candles);
        let plan = use_signal(window, cx, first_plan);
        let saved = use_signal(window, cx, || None::<Plan>);
        let shown = plan();
        let is_saved = saved() == Some(shown);
        let is_first = shown == first_plan();
        Panel::new()
            .look(Look::new().max_w(rems(48.0)))
            .title(format!("Protect 40 {SYMBOL}"))
            .note(SIMULATED)
            .actions(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(is_first)
                    .on_click({
                        let plan = plan.clone();
                        move |_| plan.set(first_plan())
                    })
                    .child("Reset")
                    .into_any_element(),
            )
            .child(
                div().look(Look::new().px_3()).child(
                    CandleChart::new()
                        .candles(candles)
                        .label(format!("{SYMBOL}, hourly candles with a stop and a target"))
                        .lines(shown.lines())
                        .on_line_move({
                            let plan = plan.clone();
                            move |change: LineMove| {
                                let next = plan().moved(&change);
                                plan.set(next);
                            }
                        })
                        .shows_volume(false)
                        .shows_last_price(false)
                        .default_visible(60),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_2()
                            .p_3()
                            .at_container(px(448.0), |look| look.grid_cols(3)),
                    )
                    .child(
                        div()
                            .look(loss_figure_look())
                            .child(
                                div()
                                    .look(Look::new().text_xs().line_height(rems(1.0)))
                                    .child(format!(
                                        "Stop {}",
                                        distance_words_of(shown.entry, shown.stop)
                                    )),
                            )
                            .child(
                                div()
                                    .look(value_look())
                                    .child(format!("Lose {}", money_of(shown.loss()))),
                            ),
                    )
                    .child(
                        div()
                            .look(gain_figure_look())
                            .child(
                                div()
                                    .look(Look::new().text_xs().line_height(rems(1.0)))
                                    .child(format!(
                                        "Target {}",
                                        distance_words_of(shown.entry, shown.target)
                                    )),
                            )
                            .child(
                                div()
                                    .look(value_look())
                                    .child(format!("Gain {}", money_of(shown.gain()))),
                            ),
                    )
                    .child(
                        div()
                            .look(ratio_look_of(shown.ratio()))
                            .child(
                                div()
                                    .look(Look::new().text_xs().line_height(rems(1.0)))
                                    .child(advice_of(shown.ratio())),
                            )
                            .child(
                                div()
                                    .look(value_look())
                                    .child(ratio_words_of(shown.ratio())),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_4()
                            .pb_4(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Drag either line, or focus it and use the arrow keys."),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .disabled(is_saved)
                            .on_click(move |_| {
                                saved.set(Some(plan()));
                                toast::success(SAVED, ToastOptions::new());
                            })
                            .child(save_words_of(is_saved)),
                    ),
            )
    }
}

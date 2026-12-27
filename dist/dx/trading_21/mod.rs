use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::toast::{self, ToastOptions};

use self::parts::market::{Interval, candles_of, cents_of, listing_of};
use self::parts::panel::{Panel, SIMULATED};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::candle_chart::{Candle, CandleChart, LineMove, LineTone, PriceLine};
use crate::components::sparkline::{figure_of, money_of, percent_change_of, signed_percent_of};

const SYMBOL: &str = "HLDN";

const SHARES: f64 = 40.0;

const CLOSEST: f64 = 0.25;

const REACH: f64 = 0.2;

const THIN_RATIO: f64 = 1.5;

const FIGURE: &str = "flex min-w-0 flex-col gap-0.5 rounded-lg p-3 tabular-nums";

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

fn ratio_class_of(ratio: f64) -> String {
    if ratio < THIN_RATIO {
        return cn(&[FIGURE, "bg-warning/10 text-warning-foreground"]);
    }
    cn(&[FIGURE, "bg-foreground/[0.04]"])
}

const LOSS_FIGURE: &str = "bg-destructive/10 text-destructive-ink flex min-w-0 flex-col gap-0.5 rounded-lg p-3 tabular-nums";

const GAIN_FIGURE: &str = "bg-success/10 text-success-foreground flex min-w-0 flex-col gap-0.5 rounded-lg p-3 tabular-nums";

const VALUE: &str = "text-base leading-5 font-semibold";

const SAVE: &str = "Save stop and target";

const SAVED: &str = "Stop and target saved";

fn save_words_of(is_saved: bool) -> &'static str {
    if is_saved {
        return SAVED;
    }
    SAVE
}

#[component]
pub fn Trading21() -> Element {
    let candles = use_hook(plan_candles);
    let mut plan = use_signal(first_plan);
    let mut saved = use_signal(|| None::<Plan>);
    let shown = plan();
    let is_saved = saved() == Some(shown);
    let is_first = shown == first_plan();
    rsx! {
        Panel {
            title: "Protect 40 {SYMBOL}",
            note: SIMULATED,
            class: "max-w-3xl",
            actions: rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: is_first,
                    onclick: move |_| plan.set(first_plan()),
                    "Reset"
                }
            },
            div { class: "px-3",
                CandleChart {
                    candles,
                    label: "{SYMBOL}, hourly candles with a stop and a target",
                    lines: shown.lines(),
                    on_line_move: move |change: LineMove| {
                        let next = plan().moved(&change);
                        plan.set(next);
                    },
                    shows_volume: false,
                    shows_last_price: false,
                    default_visible: 60,
                }
            }
            div { class: "grid gap-2 p-3 @md:grid-cols-3",
                div { class: LOSS_FIGURE,
                    span { class: "text-xs", "Stop {distance_words_of(shown.entry, shown.stop)}" }
                    span { class: VALUE, "Lose {money_of(shown.loss())}" }
                }
                div { class: GAIN_FIGURE,
                    span { class: "text-xs", "Target {distance_words_of(shown.entry, shown.target)}" }
                    span { class: VALUE, "Gain {money_of(shown.gain())}" }
                }
                div { class: ratio_class_of(shown.ratio()),
                    span { class: "text-xs", {advice_of(shown.ratio())} }
                    span { class: VALUE, {ratio_words_of(shown.ratio())} }
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-3 px-4 pb-4",
                p { class: "text-muted-foreground text-xs text-pretty",
                    "Drag either line, or focus it and use the arrow keys."
                }
                Button {
                    size: ButtonSize::Sm,
                    disabled: is_saved,
                    onclick: move |_| {
                        saved.set(Some(plan()));
                        toast::success(SAVED, ToastOptions::new());
                    },
                    {save_words_of(is_saved)}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

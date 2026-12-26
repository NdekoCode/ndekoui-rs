use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::toast::{self, ToastOptions};

use super::parts::market::{Interval, candles_of, cents_of, listing_of};
use super::parts::panel::{Panel, SIMULATED};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::candle_chart::{Candle, CandleChart, LineMove, LineTone, PriceLine};
use crate::components::ui::sparkline::{figure_of, money_of, percent_change_of, signed_percent_of};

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
pub fn Trading21() -> impl IntoView {
    let candles = plan_candles();
    let plan = RwSignal::new(first_plan());
    let saved = RwSignal::new(None::<Plan>);
    let is_saved = Signal::derive(move || saved.get() == Some(plan.get()));
    let is_first = Signal::derive(move || plan.get() == first_plan());
    let lines = Signal::derive(move || plan.get().lines());
    let ratio = move || plan.get().ratio();
    let stop_words = move || {
        let plan = plan.get();
        distance_words_of(plan.entry, plan.stop)
    };
    let target_words = move || {
        let plan = plan.get();
        distance_words_of(plan.entry, plan.target)
    };
    let move_line = move |change: LineMove| {
        plan.update(|plan| *plan = plan.moved(&change));
    };
    let reset = move |_: ev::MouseEvent| plan.set(first_plan());
    let save = move |_: ev::MouseEvent| {
        saved.set(Some(plan.get_untracked()));
        toast::success(SAVED, ToastOptions::new());
    };
    view! {
        <Panel
            title=format!("Protect 40 {SYMBOL}")
            note=SIMULATED
            class="max-w-3xl"
            actions=move || {
                view! {
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=is_first
                        on_click=reset
                    >
                        "Reset"
                    </Button>
                }
            }
        >
            <div class="px-3">
                <CandleChart
                    candles=Signal::stored(candles)
                    label=format!("{SYMBOL}, hourly candles with a stop and a target")
                    lines=lines
                    on_line_move=move_line
                    shows_volume=false
                    shows_last_price=false
                    default_visible=60
                />
            </div>
            <div class="grid gap-2 p-3 @md:grid-cols-3">
                <div class=LOSS_FIGURE>
                    <span class="text-xs">"Stop " {stop_words}</span>
                    <span class=VALUE>"Lose " {move || money_of(plan.get().loss())}</span>
                </div>
                <div class=GAIN_FIGURE>
                    <span class="text-xs">"Target " {target_words}</span>
                    <span class=VALUE>"Gain " {move || money_of(plan.get().gain())}</span>
                </div>
                <div class=move || ratio_class_of(ratio())>
                    <span class="text-xs">{move || advice_of(ratio())}</span>
                    <span class=VALUE>{move || ratio_words_of(ratio())}</span>
                </div>
            </div>
            <div class="flex flex-wrap items-center justify-between gap-3 px-4 pb-4">
                <p class="text-muted-foreground text-xs text-pretty">
                    "Drag either line, or focus it and use the arrow keys."
                </p>
                <Button size=ButtonSize::Sm disabled=is_saved on_click=save>
                    {move || save_words_of(is_saved.get())}
                </Button>
            </div>
        </Panel>
    }
}

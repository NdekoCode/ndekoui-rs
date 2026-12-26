use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

use super::parts::panel::{ILLUSTRATIVE, Panel};
use super::parts::ticket::Side;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::slider::Slider;
use crate::components::ui::sparkline::money_of;

const COUNT: usize = 5;

const BAR: &str = "flex h-3 w-full gap-0.5 overflow-hidden rounded-full";

const SLICE: &str = "h-full min-w-0 transition-[flex-grow] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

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

fn total_class_of(is_whole: bool) -> &'static str {
    if is_whole {
        return "text-success-foreground text-[13px] font-medium tabular-nums";
    }
    "text-warning-foreground text-[13px] font-medium tabular-nums"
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

fn slice_style_of(share: f64, color: &str) -> String {
    let grow = share.max(0.01);
    format!("flex-grow:{grow:.2};flex-basis:0;background-color:{color}")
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

#[component]
fn ShareBar(name: &'static str, #[prop(into)] shares: Signal<Shares>) -> impl IntoView {
    let slices = SLEEVES
        .into_iter()
        .enumerate()
        .map(move |(index, sleeve)| {
            let style = move || slice_style_of(shares.get()[index], sleeve.color);
            view! { <span class=SLICE style=style></span> }
        })
        .collect_view();
    view! {
        <div class="flex items-center gap-3">
            <span class="text-muted-foreground w-12 shrink-0 text-xs">{name}</span>
            <div
                role="img"
                aria-label=move || bar_words_of(name, &shares.get())
                class=BAR
            >
                {slices}
            </div>
        </div>
    }
}

#[component]
pub fn Trading14() -> impl IntoView {
    let values = RwSignal::new(first_values());
    let targets = RwSignal::new(PLAN);
    let is_ready = Memo::new(move |_| is_whole(&targets.get()));
    let trades = Memo::new(move |_| trades_of(&values.get(), &targets.get()));
    let trade_count = move || trades.with(Vec::len);
    let is_blocked = Signal::derive(move || {
        let has_no_trade = trade_count() == 0;
        !is_ready.get() || has_no_trade
    });
    let place = move |_: ev::MouseEvent| {
        let before = values.get_untracked();
        let next = settled_values_of(&before, &targets.get_untracked());
        values.set(next);
        let undo = ToastAction::new("Undo", move |_| values.set(before));
        let options = ToastOptions::new().action(undo);
        toast::success("Portfolio rebalanced", options);
    };
    let fill = move |_: ev::MouseEvent| {
        targets.update(|targets| *targets = filled_to_hundred(*targets));
    };
    let sleeve_row = move |(index, sleeve): (usize, Sleeve)| {
        let now = move || {
            let values = values.get();
            let percent = percent_of(values[index], sum_of(&values));
            format!("{percent:.1}% now")
        };
        let wanted = move || {
            let target = targets.get()[index];
            format!("{target:.0}%")
        };
        let slider_value = Signal::derive(move || vec![targets.get()[index]]);
        let thumb_labels = vec![format!("Target for {}, in percent", sleeve.name)];
        let change = move |next: Vec<f64>| {
            let percent = next.first().copied().unwrap_or(0.0);
            targets.update(|targets| *targets = with_target(*targets, index, percent));
        };
        view! {
            <li class="flex flex-col gap-2">
                <div class="flex items-center gap-2 text-[13px]">
                    <span
                        aria-hidden="true"
                        class="size-2 shrink-0 rounded-full"
                        style=format!("background-color:{}", sleeve.color)
                    ></span>
                    <span class="min-w-0 flex-1 truncate font-medium">{sleeve.name}</span>
                    <span class="text-muted-foreground tabular-nums">{now}</span>
                    <span class="w-10 text-end font-medium tabular-nums">{wanted}</span>
                </div>
                <Slider
                    value=slider_value
                    min=0.0
                    max=100.0
                    step=1.0
                    thumb_labels=thumb_labels
                    on_value_change=change
                />
            </li>
        }
    };
    let trade_row = |trade: Trade| {
        view! {
            <li class="flex justify-between gap-3 text-[13px] tabular-nums">
                <span>
                    <span class=cn(
                        &["font-medium", trade.side.ink()],
                    )>{trade.side.word()} " "</span>
                    {trade.name}
                </span>
                <span class="font-medium">{money_of(trade.amount)}</span>
            </li>
        }
    };
    let rows = SLEEVES
        .into_iter()
        .enumerate()
        .map(sleeve_row)
        .collect_view();
    view! {
        <Panel
            title="Allocation"
            note=ILLUSTRATIVE
            class="max-w-lg"
            actions=move || {
                view! {
                    <span class="text-sm font-semibold tabular-nums">
                        {move || money_of(sum_of(&values.get()))}
                    </span>
                }
            }
        >
            <div class="flex flex-col gap-2 px-4 pb-4">
                <ShareBar name="Today" shares=values />
                <ShareBar name="Target" shares=targets />
            </div>
            <ul class="flex flex-col gap-3 px-4 pb-4">{rows}</ul>
            <div class="flex min-h-8 items-center justify-between gap-3 px-4">
                <p role="status" class=move || total_class_of(is_ready.get())>
                    {move || total_words_of(&targets.get())}
                </p>
                <Show when=move || !is_ready.get()>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=fill>
                        "Bring to 100%"
                    </Button>
                </Show>
            </div>
            <AnimatedSize>
                <Show when=move || is_ready.get()>
                    <ul class="flex flex-col gap-1.5 px-4 pt-3">
                        {move || trades.get().into_iter().map(trade_row).collect_view()}
                    </ul>
                </Show>
            </AnimatedSize>
            <div class="p-4">
                <Button size=ButtonSize::Lg class="w-full" disabled=is_blocked on_click=place>
                    {move || place_words_of(trade_count())}
                </Button>
            </div>
        </Panel>
    }
}

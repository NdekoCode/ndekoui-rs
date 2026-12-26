use leptos::prelude::*;
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::crypto::parts::panel::{Callout, DetailRow, Illustrative, Panel};
use crate::components::crypto::parts::wallet::{MONEY, usd_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;
use crate::components::ui::switch::Switch;

const FEES: [f64; 12] = [
    0.62, 0.48, 0.44, 0.71, 1.35, 1.9, 2.4, 2.15, 1.72, 1.24, 0.96, 0.8,
];

const NOW: usize = 9;

const TALLEST: f64 = 2.6;

const BAR: &str =
    "group/bar flex h-full min-w-0 flex-1 cursor-default items-end rounded-sm outline-none";

const BAR_FILL: &str = "group-focus-visible/bar:ring-ring/40 w-full rounded-sm transition-[background-color] duration-150 group-focus-visible/bar:ring-[3px]";

struct Action {
    name: &'static str,
    weight: f64,
}

const ACTIONS: [Action; 3] = [
    Action {
        name: "Send a token",
        weight: 1.0,
    },
    Action {
        name: "Swap",
        weight: 3.4,
    },
    Action {
        name: "Bridge",
        weight: 5.1,
    },
];

fn hour_of(index: usize) -> String {
    let hour = index * 2;
    format!("{hour:02}:00")
}

fn cheapest() -> usize {
    let mut best = 0;
    for (index, fee) in FEES.iter().enumerate() {
        if *fee < FEES[best] {
            best = index;
        }
    }
    best
}

fn level_of(fee: f64) -> &'static str {
    if fee < 0.8 {
        return "Calm";
    }
    if fee < 1.8 {
        return "Usual";
    }
    "Busy"
}

fn variant_of(fee: f64) -> BadgeVariant {
    match level_of(fee) {
        "Calm" => BadgeVariant::Success,
        "Busy" => BadgeVariant::Warning,
        _ => BadgeVariant::Secondary,
    }
}

fn height_of(fee: f64) -> String {
    let share = fee / TALLEST * 100.0;
    format!("height:{share:.1}%")
}

fn fill_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "bg-primary";
    }
    "bg-foreground/15"
}

fn bar_label_of(index: usize) -> String {
    let hour = hour_of(index);
    let fee = usd_of(FEES[index]);
    format!("{hour}, {fee}")
}

fn when_words_of(index: usize) -> String {
    if index == NOW {
        return "Right now".to_string();
    }
    format!("At {}", hour_of(index))
}

fn advice() -> String {
    let best = cheapest();
    let hour = hour_of(best);
    let fee = usd_of(FEES[best]);
    format!("Cheapest around {hour}, near {fee}.")
}

fn alert_words_of(limit: f64) -> String {
    let limit = usd_of(limit);
    format!("Tell me when a transfer costs under {limit}")
}

fn bar_view(index: usize, fee: f64, shown: RwSignal<usize>) -> impl IntoView {
    let fill_class = move || {
        let is_shown = index == shown.get();
        cn(&[BAR_FILL, fill_of(is_shown)])
    };
    view! {
        <button
            type="button"
            aria-label=bar_label_of(index)
            class=BAR
            on:mouseenter=move |_| shown.set(index)
            on:focus=move |_| shown.set(index)
            on:click=move |_| shown.set(index)
        >
            <span class=fill_class style=height_of(fee)></span>
        </button>
    }
}

#[component]
pub fn Crypto16() -> impl IntoView {
    let shown = RwSignal::new(NOW);
    let limit = RwSignal::new(0.6_f64);
    let is_watching = RwSignal::new(false);
    let switch_id = use_id();
    let label_for = switch_id.clone();
    let fee = Signal::derive(move || FEES[shown.get()]);
    let variant = Signal::derive(move || variant_of(fee.get()));
    let thumb = Signal::derive(move || vec![limit.get()]);
    let bars = FEES
        .into_iter()
        .enumerate()
        .map(move |(index, fee)| bar_view(index, fee, shown));
    let rows = ACTIONS.into_iter().map(move |action| {
        view! {
            <DetailRow label=action.name>
                {move || usd_of(fee.get() * action.weight)}
            </DetailRow>
        }
    });
    let change_limit = move |next: Vec<f64>| {
        let first = next.first().copied();
        limit.set(first.unwrap_or(0.6));
    };
    let action = move || {
        view! { <Badge variant=variant>{move || level_of(fee.get())}</Badge> }
    };

    view! {
        <Panel title="Network fees" hint="Tarnway, a simple transfer, today" action=action>
            <div class="flex items-baseline justify-between gap-3">
                <MotionNumber
                    value=fee
                    format=MONEY
                    class="text-3xl font-semibold tabular-nums"
                />
                <span class="text-muted-foreground text-xs tabular-nums">
                    {move || when_words_of(shown.get())}
                </span>
            </div>
            <div class="flex flex-col gap-1.5">
                <div
                    role="group"
                    aria-label="Fee every two hours"
                    class="flex h-24 items-end gap-1"
                    on:mouseleave=move |_| shown.set(NOW)
                >
                    {bars.collect_view()}
                </div>
                <div class="text-muted-foreground flex justify-between text-xs tabular-nums">
                    <span>"00:00"</span>
                    <span>"12:00"</span>
                    <span>"22:00"</span>
                </div>
            </div>
            <div class="flex flex-col gap-2">{rows.collect_view()}</div>
            <Callout>{advice()}</Callout>
            <div class="flex flex-col gap-3">
                <div class="flex items-center justify-between gap-3">
                    <Label attr:r#for=label_for class="leading-snug font-normal">
                        {move || alert_words_of(limit.get())}
                    </Label>
                    <Switch
                        id=switch_id
                        checked=is_watching
                        on_checked_change=move |next: bool| is_watching.set(next)
                    />
                </div>
                <Fold open=is_watching>
                    <div class="px-2 py-1.5">
                        <Slider
                            value=thumb
                            min=0.3
                            max=1.2
                            step=0.1
                            thumb_labels=vec!["Fee limit".to_string()]
                            on_value_change=change_limit
                        />
                    </div>
                </Fold>
            </div>
            <Illustrative text="Illustrative fees" />
        </Panel>
    }
}

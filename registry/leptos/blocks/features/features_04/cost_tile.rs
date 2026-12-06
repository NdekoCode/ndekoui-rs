use leptos::prelude::*;
use ndekoui_leptos::number_format::NumberFormatOptions;
use ndekoui_leptos::progress::number_text;

use crate::components::core::motion_number::MotionNumber;

use super::data::{BUDGET_USD, TILES};
use super::tile::Tile;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

#[component]
pub fn CostTile(cost: Signal<f64>) -> impl IntoView {
    let share = move || (cost.get() / BUDGET_USD).min(f64::from(1));
    let bar_style = move || format!("transform:scaleX({})", number_text(share()));
    let budget = "0.25";
    let copy = &TILES.cost;
    let cost_value = Signal::derive(move || cost.get());
    view! {
        <Tile copy=copy stage_class_name="gap-4">
            <div class="flex flex-col gap-1">
                <span class="text-muted-foreground text-xs">"Spent this run"</span>
                <MotionNumber
                    value=cost_value
                    prefix="$"
                    format=MONEY
                    class="text-4xl font-semibold"
                />
            </div>
            <div class="flex flex-col gap-1.5">
                <div
                    role="progressbar"
                    aria-label="Share of the budget spent"
                    aria-valuemin=0
                    aria-valuemax=100
                    aria-valuenow=move || number_text((share() * f64::from(100) + 0.5).floor())
                    class="bg-foreground/10 h-1.5 overflow-hidden rounded-full"
                >
                    <div
                        style=bar_style
                        class="bg-primary h-full w-full origin-left rounded-full transition-transform duration-500 ease-(--ease-out-strong) motion-reduce:transition-none"
                    />
                </div>
                <span class="text-muted-foreground text-xs tabular-nums">"Budget $" {budget}</span>
            </div>
        </Tile>
    }
}

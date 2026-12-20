use leptos::prelude::*;
use ndekoui_leptos::icons::GitBranchIcon;
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::format_tokens;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;

use super::data::{MODEL, REPOSITORY};

/// Under a dollar a cost keeps three decimals, as in the rest of the kit.
const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

/// The branch, the tokens, the cost and the model of the run. The count of
/// tokens is plain text: it changes with each step and has no digit to
/// roll in a figure such as 6.1k.
#[component]
pub fn StatusFooter(
    #[prop(into)] tokens: Signal<f64>,
    #[prop(into)] cost_usd: Signal<f64>,
) -> impl IntoView {
    let tokens_text = move || format_tokens(tokens.get());

    view! {
        <footer class="bg-foreground/[0.03] text-muted-foreground flex shrink-0 flex-wrap items-center gap-x-4 gap-y-1 px-4 py-2 text-xs">
            <span class="flex min-w-0 items-center gap-1.5">
                <GitBranchIcon class="size-3.5 shrink-0" />
                <span class="sr-only">"Branch"</span>
                <span class="text-foreground truncate font-mono">{REPOSITORY.branch}</span>
            </span>
            <span class="tabular-nums">
                <span class="text-foreground">{tokens_text}</span>
                " tokens"
            </span>
            <span class="flex items-center gap-1.5">
                <span class="sr-only">"Cost of this run"</span>
                <MotionNumber value=cost_usd format=COST_FORMAT class="text-foreground" />
                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
            </span>
            <span class="ms-auto flex items-center gap-1.5">
                <BrandTile brand=MODEL.brand />
                <span class="sr-only @sm:not-sr-only">{MODEL.name}</span>
            </span>
        </footer>
    }
}

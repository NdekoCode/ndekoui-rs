use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{TrendingDownIcon, TrendingUpIcon};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};

use super::data::{Customer, Result, Trend};

fn chip_text_of(result: &'static Result) -> String {
    format!("{}% {}", result.percent, result.label)
}

fn featured_tone_of(is_featured: bool) -> &'static str {
    if is_featured {
        return "ring-primary/50 bg-primary/[0.04] dark:bg-primary/[0.08]";
    }
    "ring-border bg-card hover:bg-foreground/[0.02] dark:bg-foreground/[0.04] dark:hover:bg-foreground/[0.06]"
}

#[component]
pub fn WallCard(
    customer: &'static Customer,
    is_featured: Signal<bool>,
    is_pressed: Signal<bool>,
    #[prop(into)] on_feature: Callback<&'static str>,
) -> impl IntoView {
    let is_up = customer.result.trend == Trend::Up;
    let seed = customer.person.name;
    let shows_trending_up_icon = is_up;
    let trending_up_icon = shows_trending_up_icon.then(|| {
        view! { <TrendingUpIcon /> }
    });
    let shows_trending_down_icon = !is_up;
    let trending_down_icon = shows_trending_down_icon.then(|| {
        view! { <TrendingDownIcon /> }
    });
    let text = chip_text_of(&customer.result);
    view! {
        <button
            type="button"
            aria-pressed=move || is_featured.get().to_string()
            on:click=move |_| on_feature.run(customer.id)
            class=move || cn(&["hairline-ring focus-visible:ring-ring focus-visible:ring-offset-background flex h-full w-full cursor-pointer flex-col items-start gap-4 rounded-xl p-4 text-start shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[background-color,box-shadow,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-2 focus-visible:ring-offset-2 active:scale-[0.97]", featured_tone_of(is_featured.get()), pressed_quiet_of(is_pressed.get())])
        >
            <span class="text-[13px] leading-5 text-pretty">{customer.short}</span>
            <span class="flex w-full min-w-0 items-center gap-2">
                <Avatar seed=seed class="size-6" />
                <span class="min-w-0 flex-1 truncate text-xs">
                    <span class="font-medium">{customer.person.name}</span>
                    <span class="text-muted-foreground">", " {customer.company}</span>
                </span>
            </span>
            <Badge variant=BadgeVariant::Success>
                {trending_up_icon}
                {trending_down_icon}
                <span class="tabular-nums">{text}</span>
            </Badge>
        </button>
    }
}

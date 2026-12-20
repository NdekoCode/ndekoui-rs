//! The setup steps of ndekoui's Carousel page, as
//! `app/docs/carousel/carousel-custom-indicator.tsx` draws them: numbered
//! buttons outside the carousel hold its position.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::carousel::{Carousel, CarouselContent, CarouselItem};

struct Step {
    title: &'static str,
    meta: &'static str,
    tile: &'static str,
}

const STEPS: [Step; 4] = [
    Step {
        title: "Connect your calendar",
        meta: "Two minutes",
        tile: "bg-primary/10",
    },
    Step {
        title: "Invite your team",
        meta: "Up to 10 members on the free plan",
        tile: "bg-success/10",
    },
    Step {
        title: "Create a first board",
        meta: "Start from a template",
        tile: "bg-warning/10",
    },
    Step {
        title: "Share the weekly view",
        meta: "Read only for guests",
        tile: "bg-info/10",
    },
];

const STEP_BUTTON: &str = "bg-foreground/[0.03] text-muted-foreground size-12 rounded-lg text-[13px] font-medium tabular-nums transition-colors";

fn step_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.08] text-foreground";
    }
    ""
}

fn item_of((step_index, step): (usize, &'static Step)) -> impl IntoView {
    let tile_class = cn(&[
        "flex aspect-square flex-col justify-end rounded-xl p-4",
        step.tile,
    ]);
    let number = step_index + 1;
    let count = STEPS.len();

    view! {
        <CarouselItem class="p-4">
            <div class=tile_class>
                <span class="text-muted-foreground text-xs tabular-nums">
                    "Step " {number} " of " {count}
                </span>
                <span class="text-foreground text-sm font-medium">{step.title}</span>
                <span class="text-muted-foreground text-xs">{step.meta}</span>
            </div>
        </CarouselItem>
    }
}

#[component]
pub fn CarouselCustomIndicator() -> impl IntoView {
    let index = RwSignal::new(0_usize);
    let button_of = move |step_index: usize| {
        let is_active = move || step_index == index.get();
        let button_class = move || cn(&[STEP_BUTTON, step_tone_of(is_active())]);
        let number = step_index + 1;

        view! {
            <button
                type="button"
                aria-label=format!("Go to step {number}")
                aria-current=move || is_active().to_string()
                on:click=move |_| index.set(step_index)
                class=button_class
            >
                {number}
            </button>
        }
    };

    view! {
        <div class="relative w-full max-w-xs py-8">
            <Carousel index=index on_index_change=move |next: usize| index.set(next)>
                <CarouselContent class="relative">
                    {STEPS.iter().enumerate().map(item_of).collect_view()}
                </CarouselContent>
            </Carousel>
            <div class="flex w-full justify-center space-x-3 px-4">
                {(0..STEPS.len()).map(button_of).collect_view()}
            </div>
        </div>
    }
}

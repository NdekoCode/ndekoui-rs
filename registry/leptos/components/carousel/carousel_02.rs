use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::carousel::{Carousel, CarouselArrows, CarouselContent, CarouselItem};

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-md rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PART: &str = "bg-foreground/10 h-1 flex-1 cursor-pointer overflow-hidden rounded-full outline-none focus-visible:ring-ring/40 focus-visible:ring-[3px]";

const PART_FILL: &str = "bg-primary block h-full origin-left transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

const TICK_MS: u64 = 1000;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    title: &'static str,
    text: &'static str,
    seconds: u32,
}

const STEPS: [Step; 4] = [
    Step {
        title: "Warm the pot",
        text: "Pour boiling water in the empty pot, swirl it, then throw it away.",
        seconds: 0,
    },
    Step {
        title: "Measure the leaves",
        text: "Two flat spoons of oolong for half a litre.",
        seconds: 0,
    },
    Step {
        title: "First steep",
        text: "Water at 90 degrees, lid on. Do not stir.",
        seconds: 45,
    },
    Step {
        title: "Second steep",
        text: "The same leaves again, a little longer this time.",
        seconds: 70,
    },
];

fn clock_of(seconds: u32) -> String {
    let minutes = seconds / 60;
    let rest = seconds % 60;
    format!("{minutes}:{rest:02}")
}

fn fill_style_of(index: usize, current: usize) -> &'static str {
    if index <= current {
        return "transform:scaleX(1)";
    }
    "transform:scaleX(0)"
}

fn timer_label_of(is_running: bool, left: u32) -> &'static str {
    if left == 0 {
        return "Start again";
    }
    if is_running {
        return "Pause";
    }
    "Start the timer"
}

#[component]
fn StepTimer(seconds: u32) -> impl IntoView {
    let left = RwSignal::new(seconds);
    let is_running = RwSignal::new(false);
    Effect::new(move |_| {
        let now = left.get();
        let is_ticking = is_running.get() && now > 0;
        if !is_ticking {
            return;
        }
        let timer = start_timeout(move || left.set(now - 1), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    let toggle = move |_: ev::MouseEvent| {
        if left.get_untracked() == 0 {
            left.set(seconds);
            is_running.set(true);
            return;
        }
        is_running.update(|running| *running = !*running);
    };
    let is_done = move || left.get() == 0;
    let is_ticking = move || is_running.get() && !is_done();
    view! {
        <div class="flex items-center gap-3">
            <span role="timer" class="text-2xl font-semibold tabular-nums">
                {move || clock_of(left.get())}
            </span>
            <Button variant=ButtonVariant::Outline on_click=toggle>
                <Show when=is_ticking fallback=|| view! { <PlayIcon /> }>
                    <PauseIcon />
                </Show>
                {move || timer_label_of(is_running.get(), left.get())}
            </Button>
            <p aria-live="polite" class="text-success-foreground text-xs">
                {move || is_done().then_some("Pour it now.")}
            </p>
        </div>
    }
}

#[component]
pub fn Carousel02() -> impl IntoView {
    let index = RwSignal::new(0_usize);
    let is_early = Signal::derive(move || index.get() + 1 < STEPS.len());
    let parts = STEPS.into_iter().enumerate().map(move |(position, step)| {
        view! {
            <button
                type="button"
                aria-label=format!("Go to {}", step.title)
                aria-current=move || (position == index.get()).then_some("step")
                class=PART
                on:click=move |_| index.set(position)
            >
                <span
                    class=PART_FILL
                    style=move || fill_style_of(position, index.get())
                ></span>
            </button>
        }
    });
    let slides = move || {
        let slides = STEPS.into_iter().map(|step| {
            let has_timer = step.seconds > 0;
            let timer = has_timer.then(|| view! { <StepTimer seconds=step.seconds /> });
            view! {
                <CarouselItem class="flex min-h-32 flex-col gap-2 pe-4">
                    <h4 class="text-lg font-semibold">{step.title}</h4>
                    <p class="text-muted-foreground text-[13px] leading-relaxed text-pretty">
                        {step.text}
                    </p>
                    {timer}
                </CarouselItem>
            }
        });
        slides.collect_view()
    };
    view! {
        <section aria-label="How to brew" class=CARD>
            <div class="flex items-center justify-between gap-3">
                <h3 class="text-sm font-medium">"Oolong, step by step"</h3>
                <span class="text-muted-foreground text-xs tabular-nums">
                    {move || format!("{} of {}", index.get() + 1, STEPS.len())}
                </span>
            </div>
            <div class="mt-3 flex gap-1">{parts.collect_view()}</div>
            <Carousel
                aria_label="Steps"
                class="mt-5"
                index=index
                on_index_change=move |next: usize| index.set(next)
            >
                <CarouselContent>{slides()}</CarouselContent>
                <div class="mt-4 flex items-center justify-between">
                    <CarouselArrows />
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=is_early
                        on_click=move |_: ev::MouseEvent| index.set(0)
                    >
                        "Brew another pot"
                    </Button>
                </div>
            </Carousel>
        </section>
    }
}

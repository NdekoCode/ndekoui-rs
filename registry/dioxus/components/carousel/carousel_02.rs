use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};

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
fn StepTimer(seconds: u32) -> Element {
    let mut left = use_signal(|| seconds);
    let mut is_running = use_signal(|| false);
    use_cleanup_effect(move || {
        let now = left();
        let is_ticking = is_running() && now > 0;
        if !is_ticking {
            return;
        }
        let timer = start_timeout(move || left.set(now - 1), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    let toggle = move |_: MouseEvent| {
        if left() == 0 {
            left.set(seconds);
            is_running.set(true);
            return;
        }
        is_running.toggle();
    };
    let is_done = left() == 0;
    let is_ticking = is_running() && !is_done;
    rsx! {
        div { class: "flex items-center gap-3",
            span { role: "timer", class: "text-2xl font-semibold tabular-nums", "{clock_of(left())}" }
            Button { variant: ButtonVariant::Outline, onclick: toggle,
                if is_ticking {
                    PauseIcon {}
                } else {
                    PlayIcon {}
                }
                "{timer_label_of(is_running(), left())}"
            }
            p { "aria-live": "polite", class: "text-success-foreground text-xs",
                if is_done {
                    "Pour it now."
                }
            }
        }
    }
}

#[component]
pub fn Carousel02() -> Element {
    let mut index = use_signal(|| 0_usize);
    let is_last = index() + 1 == STEPS.len();
    rsx! {
        section { aria_label: "How to brew", class: CARD,
            div { class: "flex items-center justify-between gap-3",
                h3 { class: "text-sm font-medium", "Oolong, step by step" }
                span { class: "text-muted-foreground text-xs tabular-nums", "{index() + 1} of {STEPS.len()}" }
            }
            div { class: "mt-3 flex gap-1",
                for (position , step) in STEPS.into_iter().enumerate() {
                    button {
                        key: "{step.title}",
                        r#type: "button",
                        aria_label: "Go to {step.title}",
                        aria_current: (position == index()).then_some("step"),
                        class: PART,
                        onclick: move |_| index.set(position),
                        span { class: PART_FILL, style: fill_style_of(position, index()) }
                    }
                }
            }
            Carousel {
                aria_label: "Steps",
                class: "mt-5",
                index: index(),
                on_index_change: move |next: usize| index.set(next),
                CarouselContent {
                    for step in STEPS {
                        CarouselItem { key: "{step.title}", class: "flex min-h-32 flex-col gap-2 pe-4",
                            h4 { class: "text-lg font-semibold", "{step.title}" }
                            p { class: "text-muted-foreground text-[13px] leading-relaxed text-pretty", "{step.text}" }
                            if step.seconds > 0 {
                                StepTimer { seconds: step.seconds }
                            }
                        }
                    }
                }
                div { class: "mt-4 flex items-center justify-between",
                    CarouselArrows {}
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: !is_last,
                        onclick: move |_| index.set(0),
                        "Brew another pot"
                    }
                }
            }
        }
    }
}

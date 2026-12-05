pub mod data;
pub mod grid_layer;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::{HERO, ORDER};
use self::grid_layer::GridLayer;

const SWAP_EVERY_MS: i32 = 1400;

/// A centred hero on a square grid where app tiles fade into its cells and out
/// again, never two neighbours at once, around a headline that keeps the page
/// colour.
#[component]
pub fn Heroes08() -> Element {
    let mut step = use_signal(|| 0);
    let advance = move || step.with_mut(|current| *current = (*current + 1) % ORDER.len() as i32);
    let start_over = move || step.set(0);
    let autoplay = use_autoplay(
        ORDER
            .iter()
            .map(|_| AutoplayStep::new(f64::from(SWAP_EVERY_MS), advance))
            .collect::<Vec<_>>(),
        AutoplayOptions::new()
            .loop_after(f64::from(0))
            .on_reset(start_over),
    );
    let step_2 = step();
    rsx! {
        section { class: "@container",
            div {
                "data-ndekoui-autoplay": autoplay.mark(),
                onmounted: move |event| autoplay.on_mounted(event),
                class: "relative isolate min-h-[36rem] overflow-hidden",
                GridLayer { step: step_2 }
                div { class: "relative mx-auto flex max-w-3xl flex-col items-center px-4 py-24 @2xl:py-32",
                    div { class: "bg-background flex flex-col items-center gap-6 rounded-2xl text-center shadow-[0_0_2.5rem_2rem_var(--background)]",
                        p { class: "text-primary-ink text-sm font-medium", "{HERO.eyebrow}" }
                        h1 { class: "text-4xl font-semibold text-balance @2xl:text-5xl",
                            "{HERO.title}"
                        }
                        p { class: "text-muted-foreground max-w-xl text-base text-pretty",
                            "{HERO.description}"
                        }
                        div { class: "flex flex-wrap justify-center gap-2 pt-1",
                            Button { size: ButtonSize::Lg, href: "#",
                                "{HERO.primary_action}"
                                ArrowRightIcon {
                                }
                            }
                            Button {
                                size: ButtonSize::Lg,
                                variant: ButtonVariant::Outline,
                                href: "#",
                                "{HERO.secondary_action}"
                            }
                        }
                    }
                }
            }
        }
    }
}

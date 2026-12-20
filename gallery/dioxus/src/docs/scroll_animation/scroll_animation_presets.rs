//! The three presets of ndekoui's Scroll Animation page, as
//! `app/docs/scroll-animation/scroll-animation-presets.tsx` draws them: a
//! text, a card and a picture that arrive one at a time.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_scroll_container;

use crate::components::core::scroll_animation::{ScrollAnimation, ScrollAnimationPreset};
use crate::components::ui::chip::Chip;

#[component]
fn PresetName(name: &'static str) -> Element {
    rsx! {
        span {
            class: "text-muted-foreground mb-3 block font-mono text-xs",
            {name}
        }
    }
}

#[component]
pub fn ScrollAnimationPresets() -> Element {
    let container_ref = use_scroll_container();

    rsx! {
        div {
            "data-ndekoui-scroll": container_ref.mark(),
            onmounted: move |event| container_ref.on_mounted(event),
            class: "relative h-[440px] w-full overflow-y-auto rounded-xl px-6 sm:px-10",
            div {
                class: "text-muted-foreground flex h-[440px] items-center justify-center text-[13px]",
                "Scroll down, one element arrives at a time"
            }
            div {
                class: "mx-auto max-w-md",
                PresetName {
                    name: "fade-up",
                }
                ScrollAnimation {
                    container_ref,
                    preset: ScrollAnimationPreset::FadeUp,
                    h3 {
                        class: "text-foreground text-xl font-semibold text-balance",
                        "Every pitch on one map"
                    }
                    p {
                        class: "text-muted-foreground mt-2 text-sm",
                        "Traders see where they stand on Saturday, who their neighbours are and whether the pitch is covered."
                    }
                }
            }
            div {
                class: "h-[320px]",
            }
            div {
                class: "mx-auto max-w-md",
                PresetName {
                    name: "scale-in",
                }
                ScrollAnimation {
                    container_ref,
                    preset: ScrollAnimationPreset::ScaleIn,
                    div {
                        class: "bg-card hairline-ring ring-border flex items-center justify-between gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                        div {
                            class: "flex flex-col gap-0.5",
                            span {
                                class: "text-foreground text-sm font-medium",
                                "Pitch 14"
                            }
                            span {
                                class: "text-muted-foreground text-xs",
                                "Covered, next to the bakery"
                            }
                        }
                        Chip {
                            color: "var(--success)",
                            "Confirmed"
                        }
                    }
                }
            }
            div {
                class: "h-[320px]",
            }
            div {
                class: "mx-auto max-w-md",
                PresetName {
                    name: "clip-reveal",
                }
                ScrollAnimation {
                    container_ref,
                    preset: ScrollAnimationPreset::ClipReveal,
                    img {
                        src: "/images/scenes/scene-05.svg",
                        alt: "",
                        width: "1200",
                        height: "800",
                        loading: "lazy",
                        decoding: "async",
                        class: "aspect-[3/2] w-full rounded-xl object-cover",
                    }
                }
            }
            div {
                class: "h-[200px]",
            }
        }
    }
}

use dioxus::prelude::*;

use crate::components::core::glow_effect::{GlowEffect, GlowEffectBlur, GlowEffectMode};
use crate::components::core::text_morph::{TextMorph, TextMorphAs};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const TOKEN_COLORS: [&str; 3] = ["var(--primary)", "var(--success)", "var(--warning)"];

const FADE: &str = "transition:opacity 200ms cubic-bezier(0.23, 1, 0.32, 1)";

fn label_of(is_visible: bool) -> String {
    if is_visible {
        return "Publishing...".to_string();
    }
    "Publish".to_string()
}

#[component]
pub fn GlowEffectCardMode() -> Element {
    let mut is_visible = use_signal(|| false);
    let mut is_mounted = use_signal(|| false);
    let mut glow_style = None;
    if is_mounted() {
        let opacity = u8::from(is_visible());
        glow_style = Some(format!("opacity:{opacity};{FADE}"));
    }
    let toggle = move |_| is_visible.toggle();
    let colors = TOKEN_COLORS.map(str::to_string).to_vec();

    rsx! {
        div { class: "relative h-[200px] w-[300px]",
            div {
                class: "pointer-events-none absolute inset-0",
                style: glow_style,
                onmounted: move |_| is_mounted.set(true),
                GlowEffect {
                    colors: colors,
                    mode: GlowEffectMode::ColorShift,
                    blur: GlowEffectBlur::Medium,
                    duration: 4.0,
                }
            }
            div { class: "bg-card hairline-ring ring-border relative flex h-full flex-col justify-between rounded-xl px-4 py-3",
                div { class: "flex flex-col",
                    span { class: "text-foreground text-sm font-medium", "Release notes 2.4" }
                    span { class: "text-muted-foreground text-xs", "Draft, edited 4 minutes ago" }
                }
                div { class: "flex justify-end",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: toggle,
                        TextMorph { r#as: TextMorphAs::Span, text: label_of(is_visible()) }
                    }
                }
            }
        }
    }
}

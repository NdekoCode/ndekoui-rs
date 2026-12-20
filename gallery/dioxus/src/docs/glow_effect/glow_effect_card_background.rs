//! The card of ndekoui's Glow Effect page, as
//! `app/docs/glow-effect/glow-effect-card-background.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::glow_effect::{GlowEffect, GlowEffectBlur, GlowEffectMode};
use crate::site::logo::NdekoUiLogo;

const TOKEN_COLORS: [&str; 3] = ["var(--info)", "var(--success)", "var(--warning)"];

#[component]
pub fn GlowEffectCardBackground() -> Element {
    let colors = TOKEN_COLORS.map(str::to_string).to_vec();

    rsx! {
        div { class: "relative h-44 w-64",
            GlowEffect {
                colors: colors,
                mode: GlowEffectMode::Static,
                blur: GlowEffectBlur::Medium,
            }
            div { class: "bg-card text-foreground hairline-ring ring-border relative flex h-44 w-64 flex-col rounded-xl p-4",
                span { class: "text-sm font-medium", "ndekoui" }
                span { class: "text-muted-foreground text-xs", "Motion components" }
                NdekoUiLogo { class: "absolute right-4 bottom-4 size-8" }
            }
        }
    }
}

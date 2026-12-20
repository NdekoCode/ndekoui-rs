//! The card of ndekoui's Glow Effect page, as
//! `app/docs/glow-effect/glow-effect-card-background.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::glow_effect::{GlowEffect, GlowEffectBlur, GlowEffectMode};
use crate::site::logo::NdekoUiLogo;

const TOKEN_COLORS: [&str; 3] = ["var(--info)", "var(--success)", "var(--warning)"];

#[component]
pub fn GlowEffectCardBackground() -> impl IntoView {
    let colors = TOKEN_COLORS.map(str::to_string);

    view! {
        <div class="relative h-44 w-64">
            <GlowEffect
                colors=colors
                mode=GlowEffectMode::Static
                blur=GlowEffectBlur::Medium
            />
            <div class="bg-card text-foreground hairline-ring ring-border relative flex h-44 w-64 flex-col rounded-xl p-4">
                <span class="text-sm font-medium">"ndekoui"</span>
                <span class="text-muted-foreground text-xs">"Motion components"</span>
                <NdekoUiLogo class="absolute right-4 bottom-4 size-8" />
            </div>
        </div>
    }
}

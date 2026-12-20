//! The glowing button of ndekoui's Glow Effect page, as
//! `app/docs/glow-effect/glow-effect-button.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::core::glow_effect::{GlowEffect, GlowEffectBlur, GlowEffectMode};
use crate::components::ui::button::Button;

const TOKEN_COLORS: [&str; 3] = ["var(--primary)", "var(--success)", "var(--warning)"];

#[component]
pub fn GlowEffectButton() -> Element {
    let colors = TOKEN_COLORS.map(str::to_string).to_vec();

    rsx! {
        div { class: "relative",
            GlowEffect {
                colors: colors,
                mode: GlowEffectMode::ColorShift,
                blur: GlowEffectBlur::Soft,
                duration: 3.0,
                scale: 0.9,
            }
            Button {
                "Browse the components "
                ArrowRightIcon {}
            }
        }
    }
}

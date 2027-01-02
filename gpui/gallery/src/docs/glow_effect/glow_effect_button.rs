use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::glow_effect::{GlowEffect, GlowEffectBlur, GlowEffectMode};
use crate::components::ui::button::Button;

fn glow_colors() -> Vec<Hsla> {
    let theme = theme();
    vec![theme.primary, theme.success, theme.warning]
}

pub struct GlowEffectButton {
    key: Key,
}

component!(GlowEffectButton);
ndekoui_gpui::default_new!(GlowEffectButton);

#[allow(dead_code)]
impl GlowEffectButton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for GlowEffectButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().relative())
            .child(
                GlowEffect::new()
                    .colors(glow_colors())
                    .mode(GlowEffectMode::ColorShift)
                    .blur(GlowEffectBlur::Soft)
                    .duration(3.0)
                    .scale(0.9),
            )
            .child(
                Button::new()
                    .child("Browse the components ")
                    .child(ArrowRightIcon::new()),
            )
    }
}

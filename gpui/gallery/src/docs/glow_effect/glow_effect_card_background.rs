use ndekoui_gpui::prelude::*;

use crate::components::core::glow_effect::{GlowEffect, GlowEffectBlur, GlowEffectMode};
use crate::docs::logo::NdekoUiLogo;

fn glow_colors() -> Vec<Hsla> {
    let theme = theme();
    vec![theme.info, theme.success, theme.warning]
}

pub struct GlowEffectCardBackground {
    key: Key,
}

component!(GlowEffectCardBackground);
ndekoui_gpui::default_new!(GlowEffectCardBackground);

#[allow(dead_code)]
impl GlowEffectCardBackground {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for GlowEffectCardBackground {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().relative().h(rems(11.0)).w_64())
            .child(
                GlowEffect::new()
                    .colors(glow_colors())
                    .mode(GlowEffectMode::Static)
                    .blur(GlowEffectBlur::Medium),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .text_color(theme().foreground)
                            .ring(theme().hairline, theme().border)
                            .relative()
                            .flex()
                            .h(rems(11.0))
                            .w_64()
                            .flex_col()
                            .rounded(theme().radius_xl)
                            .p_4(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("ndekoui"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Motion components"),
                    )
                    .child(
                        NdekoUiLogo::new()
                            .look(Look::new().absolute().right_4().bottom_4().size_8()),
                    ),
            )
    }
}

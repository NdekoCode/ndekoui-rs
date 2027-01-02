use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::glow_effect::{GlowEffect, GlowEffectBlur, GlowEffectMode};
use crate::components::core::text_morph::{TextMorph, TextMorphAs};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn glow_colors() -> Vec<Hsla> {
    let theme = theme();
    vec![theme.primary, theme.success, theme.warning]
}

fn fade_look(is_visible: bool) -> Look {
    let look = Look::new().transition(Moves::OPACITY, 200, Curve::Bezier(0.23, 1.0, 0.32, 1.0));
    if is_visible {
        return look.opacity(1.0);
    }
    look.opacity(0.0)
}

fn label_of(is_visible: bool) -> String {
    if is_visible {
        return "Publishing...".to_string();
    }
    "Publish".to_string()
}

pub struct GlowEffectCardMode {
    key: Key,
}

component!(GlowEffectCardMode);
ndekoui_gpui::default_new!(GlowEffectCardMode);

#[allow(dead_code)]
impl GlowEffectCardMode {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for GlowEffectCardMode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_visible = use_signal(window, cx, || false);
        let toggle = move |_| is_visible.toggle();

        div()
            .look(Look::new().relative().h(px(200.0)).w(px(300.0)))
            .child(
                html::tag()
                    .look(cn([
                        Look::new().pointer_events_none().absolute().inset_0(),
                        fade_look(is_visible()),
                    ]))
                    .child(
                        GlowEffect::new()
                            .colors(glow_colors())
                            .mode(GlowEffectMode::ColorShift)
                            .blur(GlowEffectBlur::Medium)
                            .duration(4.0),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .relative()
                            .flex()
                            .h_full()
                            .flex_col()
                            .justify_between()
                            .rounded(theme().radius_xl)
                            .px_4()
                            .py_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Release notes 2.4"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Draft, edited 4 minutes ago"),
                            ),
                    )
                    .child(
                        div().look(Look::new().flex().justify_end()).child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(toggle)
                                .child(
                                    TextMorph::new()
                                        .r#as(TextMorphAs::Span)
                                        .text(label_of(is_visible())),
                                ),
                        ),
                    ),
            )
    }
}

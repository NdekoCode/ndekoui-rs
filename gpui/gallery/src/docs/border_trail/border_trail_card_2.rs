use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::motion::CubicBezier;
use ndekoui_gpui::prelude::*;

use crate::components::core::border_trail::{BorderTrail, BorderTrailTransition};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const FADE_MS: u64 = 300;

const CHECK_LAPS: BorderTrailTransition = BorderTrailTransition {
    duration: 4.0,
    ease: CubicBezier::new(0.0, 0.5, 0.8, 0.5),
    repeat: Some(2),
};

fn trail_look() -> Look {
    Look::new()
        .gradient(
            270.0,
            &[
                (theme().success.opacity(0.2), 0.0),
                (theme().success, 0.5),
                (theme().success.opacity(0.2), 1.0),
            ],
        )
        .transition(Moves::OPACITY, 300, Curve::Default)
}

fn opacity_look_of(is_loading: bool) -> Look {
    if is_loading {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

pub struct BorderTrailCard2 {
    key: Key,
}

component!(BorderTrailCard2);
ndekoui_gpui::default_new!(BorderTrailCard2);

#[allow(dead_code)]
impl BorderTrailCard2 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BorderTrailCard2 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_loading = use_signal(window, cx, || false);
        let is_visible = use_signal(window, cx, || true);

        let finish = move |()| {
            is_loading.set(false);
            start_timeout(move || is_visible.set(false), FADE_MS);
        };

        let load = move |_| {
            is_loading.set(true);
            is_visible.set(true);
        };

        let opacity_look = opacity_look_of(is_loading());
        let own_trail_look = cn([trail_look(), opacity_look]);

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .relative()
                    .h(px(200.0))
                    .w(px(300.0))
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .when(is_visible(), |parent| {
                parent.child(
                    BorderTrail::new()
                        .look(own_trail_look)
                        .size(120.0)
                        .transition(CHECK_LAPS)
                        .on_animation_complete(finish),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().h_full().flex_col().justify_between())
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
                                    .child("Preview build"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Branch feat/onboarding-checklist"),
                            ),
                    )
                    .child(
                        div().look(Look::new().flex().justify_end()).child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(load)
                                .child("Run checks"),
                        ),
                    ),
            )
    }
}

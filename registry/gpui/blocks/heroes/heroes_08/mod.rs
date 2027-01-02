pub mod data;
pub mod grid_layer;

use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::{HERO, ORDER};
use self::grid_layer::GridLayer;

const SWAP_EVERY_MS: i32 = 1400;

pub struct Heroes08 {
    key: Key,
}

component!(Heroes08);
ndekoui_gpui::default_new!(Heroes08);

#[allow(dead_code)]
impl Heroes08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || 0);
        let advance = {
            let step = step.clone();
            move || step.with_mut(|current| *current = (*current + 1) % ORDER.len() as i32)
        };
        let start_over = {
            let step = step.clone();
            move || step.set(0)
        };
        let autoplay = use_autoplay(
            window,
            cx,
            ORDER
                .iter()
                .map(|_| AutoplayStep::new(f64::from(SWAP_EVERY_MS), advance))
                .collect::<Vec<_>>(),
            AutoplayOptions::new()
                .loop_after(f64::from(0))
                .on_reset(start_over),
        );
        let step_2 = step();
        div().look(Look::new().container()).child(
            div()
                .look(Look::new().relative().min_h(rems(36.0)).overflow_hidden())
                .child(GridLayer::new().step(step_2))
                .child(
                    div()
                        .look(
                            Look::new()
                                .relative()
                                .mx_auto()
                                .flex()
                                .max_w(rems(48.0))
                                .flex_col()
                                .items_center()
                                .px_4()
                                .py_24()
                                .at_container(px(672.0), |look| look.py_32()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().background)
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_6()
                                        .rounded(theme().radius_2xl)
                                        .text_center()
                                        .shadow_css(&[BoxShadow::new(
                                            px(0.0),
                                            px(0.0),
                                            theme().background,
                                        )
                                        .blur_radius(px(40.0))
                                        .spread_radius(px(32.0))]),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().primary_ink)
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(HERO.eyebrow),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(rems(2.25))
                                                .line_height(rems(2.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .balance()
                                                .at_container(px(672.0), |look| {
                                                    look.text_size(rems(3.0))
                                                        .line_height(relative(1.0))
                                                }),
                                        )
                                        .child(HERO.title),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .max_w(rems(36.0))
                                                .text_base()
                                                .line_height(rems(1.5)),
                                        )
                                        .child(HERO.description),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_wrap()
                                                .justify_center()
                                                .gap_2()
                                                .pt_1(),
                                        )
                                        .child(
                                            Button::new()
                                                .size(ButtonSize::Lg)
                                                .href("#")
                                                .child(HERO.primary_action)
                                                .child(ArrowRightIcon::new()),
                                        )
                                        .child(
                                            Button::new()
                                                .size(ButtonSize::Lg)
                                                .variant(ButtonVariant::Outline)
                                                .href("#")
                                                .child(HERO.secondary_action),
                                        ),
                                ),
                        ),
                )
                .child(autoplay.probe()),
        )
    }
}

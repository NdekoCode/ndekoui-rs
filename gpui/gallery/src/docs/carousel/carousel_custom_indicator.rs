use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::carousel::{Carousel, CarouselContent, CarouselItem};

#[derive(Clone)]
struct Step {
    title: &'static str,
    meta: &'static str,
    tile: fn() -> Look,
}

const STEPS: [Step; 4] = [
    Step {
        title: "Connect your calendar",
        meta: "Two minutes",
        tile: || Look::new().bg(theme().primary.opacity(0.1)),
    },
    Step {
        title: "Invite your team",
        meta: "Up to 10 members on the free plan",
        tile: || Look::new().bg(theme().success.opacity(0.1)),
    },
    Step {
        title: "Create a first board",
        meta: "Start from a template",
        tile: || Look::new().bg(theme().warning.opacity(0.1)),
    },
    Step {
        title: "Share the weekly view",
        meta: "Read only for guests",
        tile: || Look::new().bg(theme().info.opacity(0.1)),
    },
];

fn step_button_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .text_color(theme().muted_foreground)
        .size_12()
        .rounded(theme().radius_lg)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn step_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new()
            .bg(theme().foreground.opacity(0.08))
            .text_color(theme().foreground);
    }
    Look::new()
}

fn item_of((step_index, step): (usize, &Step)) -> AnyElement {
    let tile_look = cn([
        Look::new()
            .flex()
            .w_full()
            .aspect_square()
            .flex_col()
            .justify_end()
            .rounded(theme().radius_xl)
            .p_4(),
        (step.tile)(),
    ]);
    let number = step_index + 1;
    let count = STEPS.len();

    CarouselItem::new()
        .key(step.title)
        .look(Look::new().p_4())
        .child(
            div()
                .look(tile_look)
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0))
                                .tabular(),
                        )
                        .child(format!("Step {number} of {count}")),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(step.title),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(step.meta),
                ),
        )
        .into_any_element()
}

pub struct CarouselCustomIndicator {
    key: Key,
}

component!(CarouselCustomIndicator);
ndekoui_gpui::default_new!(CarouselCustomIndicator);

#[allow(dead_code)]
impl CarouselCustomIndicator {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CarouselCustomIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let index = use_signal(window, cx, || 0_usize);
        let button_of = |step_index: usize| {
            let is_active = step_index == index();
            let button_look = cn([step_button_look(), step_tone_of(is_active)]);
            let number = step_index + 1;
            html::button()
                .key(step_index)
                .look(button_look)
                .aria_label(format!("Go to step {number}"))
                .when(is_active, |parent| parent.aria_current(true))
                .on_click(move |_| index.set(step_index))
                .child(number.to_string())
                .into_any_element()
        };
        let buttons = (0..STEPS.len()).map(button_of);

        div()
            .look(Look::new().relative().w_full().max_w_80().py_8())
            .child(
                Carousel::new()
                    .index(index())
                    .on_index_change(move |next| index.set(next))
                    .child(
                        CarouselContent::new()
                            .look(Look::new().relative())
                            .children(STEPS.iter().enumerate().map(item_of)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .w_full()
                            .justify_center()
                            .gap_x_3()
                            .px_4(),
                    )
                    .children(buttons),
            )
    }
}

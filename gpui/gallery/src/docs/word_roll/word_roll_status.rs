use gpui::Role;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[derive(Clone)]
struct OrderStep {
    label: &'static str,
    tone: fn() -> Look,
}

const STEPS: [OrderStep; 5] = [
    OrderStep {
        label: "Order placed",
        tone: || Look::new().bg(theme().foreground.opacity(0.3)),
    },
    OrderStep {
        label: "Order packed",
        tone: || Look::new().bg(theme().foreground.opacity(0.3)),
    },
    OrderStep {
        label: "Order shipped",
        tone: || Look::new().bg(theme().info),
    },
    OrderStep {
        label: "Out for delivery",
        tone: || Look::new().bg(theme().info),
    },
    OrderStep {
        label: "Delivered",
        tone: || Look::new().bg(theme().success),
    },
];

const LAST_STEP: usize = STEPS.len() - 1;

const OPENING_STEP: usize = 1;

fn dot_look() -> Look {
    Look::new()
        .size_1p5()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn previous_step_of(step: usize) -> usize {
    step.saturating_sub(1)
}

fn next_step_of(step: usize) -> usize {
    let next = step + 1;
    next.min(LAST_STEP)
}

fn value_of(step: usize) -> f64 {
    step as f64
}

pub struct WordRollStatus {
    key: Key,
}

component!(WordRollStatus);
ndekoui_gpui::default_new!(WordRollStatus);

#[allow(dead_code)]
impl WordRollStatus {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WordRollStatus {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || OPENING_STEP);
        let shown_step = step();
        let current = &STEPS[shown_step];
        let is_first_step = shown_step == 0;
        let is_last_step = shown_step == LAST_STEP;
        let own_dot_look = cn([dot_look(), (current.tone)()]);
        let value = value_of(shown_step);

        let go_back = move |_| {
            let previous = previous_step_of(step());
            step.set(previous);
        };

        let go_forward = move |_| {
            let next = next_step_of(step());
            step.set(next);
        };

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w_80()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Walnut desk lamp"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .role(Role::Status)
                            .child(div().look(own_dot_look))
                            .child(WordRoll::new().text(current.label).value(value)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::IconSm)
                            .disabled(is_first_step)
                            .focusable_when_disabled(true)
                            .on_click(go_back)
                            .aria_label("Previous step")
                            .child(ChevronLeftIcon::new()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::IconSm)
                            .disabled(is_last_step)
                            .focusable_when_disabled(true)
                            .on_click(go_forward)
                            .aria_label("Next step")
                            .child(ChevronRightIcon::new()),
                    ),
            )
    }
}

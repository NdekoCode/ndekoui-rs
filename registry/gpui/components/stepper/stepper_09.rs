use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::stepper::{Stepper, StepperIndicator, StepperItem};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const FIRST_STEP: i32 = 1;

fn bar_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .w_full()
        .after(|look| {
            look.bg(theme().primary)
                .absolute()
                .inset_0()
                .origin(0.0, 0.5)
                .scale_x(0.0)
                .rounded_inherit()
                .transition(Moves::MOVE, 200, Curve::OutStrong)
        })
        .when_data("state=active", |look| {
            look.bg(theme().foreground.opacity(0.1))
                .after(|look| look.scale_x(1.0).transition_duration(300))
        })
        .when_data("state=completed", |look| {
            look.bg(theme().foreground.opacity(0.1))
                .after(|look| look.scale_x(1.0).transition_duration(300))
        })
}

pub struct Stepper09 {
    key: Key,
}

component!(Stepper09);
ndekoui_gpui::default_new!(Stepper09);

#[allow(dead_code)]
impl Stepper09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || {
            usize::try_from(FIRST_STEP).unwrap_or_default()
        });
        let is_first_step = step() as i32 == FIRST_STEP;
        let is_last_step = step() >= STEPS.len();
        let step_value = step();
        let text = STEPS.len();
        let step_value_2 = step() as f64;
        let text_2 = STEPS.len();
        let move_by = {
            let step = step.clone();
            move |step_count: i32| {
                let step_count_offset = isize::try_from(step_count).unwrap_or_default();
                step.with_mut(|current| {
                    *current = current.saturating_add_signed(step_count_offset);
                });
            }
        };
        div()
            .look(
                Look::new()
                    .mx_auto()
                    .flex()
                    .w_full()
                    .max_w(rems(36.0))
                    .flex_col()
                    .gap_8()
                    .text_center(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        Stepper::new()
                            .look(Look::new().overflow_hidden().rounded_full())
                            .value(step_value)
                            .children(STEPS.into_iter().map(|item| {
                                StepperItem::new()
                                    .key(item)
                                    .look(Look::new().flex_1())
                                    .step(item)
                                    .child(
                                        StepperIndicator::new()
                                            .look(cn([
                                                bar_look(),
                                                Look::new().h_2().rounded_none(),
                                            ]))
                                            .child(
                                                div()
                                                    .look(Look::new().sr_only())
                                                    .child(item.to_string()),
                                            ),
                                    )
                            })),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(format!("Step {} of {text}", step())),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_baseline())
                                    .data("aria-hidden", true)
                                    .child("Step\u{a0}")
                                    .child(MotionNumber::new().value(step_value_2))
                                    .child(format!("\u{a0}of {text_2}")),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().justify_center().gap_3())
                    .child(
                        Button::new()
                            .look(Look::new().w_32())
                            .variant(ButtonVariant::Outline)
                            .on_click({
                                let move_by = move_by.clone();
                                move |_| move_by(-1)
                            })
                            .disabled(is_first_step)
                            .focusable_when_disabled(true)
                            .child("Previous step"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_32())
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| move_by(1))
                            .disabled(is_last_step)
                            .focusable_when_disabled(true)
                            .child("Next step"),
                    ),
            )
    }
}

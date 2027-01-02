use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::stepper::{Stepper, StepperIndicator, StepperItem, StepperSeparator};

const STEPS: [usize; 4] = [1, 2, 3, 4];

const FIRST_STEP: i32 = 1;

fn connector_look() -> Look {
    Look::new()
        .relative()
        .group_data("step", "state=completed", |look| {
            look.bg(theme().foreground.opacity(0.1))
                .after(|look| look.scale_x(1.0).transition_duration(300))
        })
        .after(|look| {
            look.bg(theme().primary)
                .absolute()
                .inset_0()
                .origin(0.0, 0.5)
                .scale_x(0.0)
                .rounded_full()
                .transition(Moves::MOVE, 200, Curve::OutStrong)
        })
}

pub struct Stepper04 {
    key: Key,
}

component!(Stepper04);
ndekoui_gpui::default_new!(Stepper04);

#[allow(dead_code)]
impl Stepper04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_step = use_signal(window, cx, || 2);
        let is_first_step = current_step() as i32 == FIRST_STEP;
        let is_finished = current_step() > STEPS.len();
        let current_step_value = current_step();
        let go_to_previous_step = {
            let current_step = current_step.clone();
            move |_| current_step.with_mut(|current| *current -= 1)
        };
        let go_to_next_step = {
            let current_step = current_step.clone();
            move |_| current_step.with_mut(|current| *current += 1)
        };
        div()
            .look(
                Look::new()
                    .mx_auto()
                    .flex()
                    .w_full()
                    .max_w(rems(36.0))
                    .flex_col()
                    .gap_8(),
            )
            .child(
                Stepper::new()
                    .value(current_step_value)
                    .on_value_change(move |value: usize| current_step.set(value))
                    .children(STEPS.into_iter().map(|step| {
                        StepperItem::new()
                            .key(step)
                            .look(Look::new().not_last(|look| look.flex_1()))
                            .step(step)
                            .child(StepperIndicator::new())
                            .when(step < STEPS.len(), |parent| {
                                parent.child(StepperSeparator::new().look(connector_look()))
                            })
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().justify_center().gap_3())
                    .child(
                        Button::new()
                            .look(Look::new().w_32())
                            .variant(ButtonVariant::Outline)
                            .on_click(go_to_previous_step)
                            .disabled(is_first_step)
                            .focusable_when_disabled(true)
                            .child("Previous step"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_32())
                            .variant(ButtonVariant::Outline)
                            .on_click(go_to_next_step)
                            .disabled(is_finished)
                            .focusable_when_disabled(true)
                            .child("Next step"),
                    ),
            )
    }
}

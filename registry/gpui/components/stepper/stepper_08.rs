use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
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

pub struct Stepper08 {
    key: Key,
}

component!(Stepper08);
ndekoui_gpui::default_new!(Stepper08);

#[allow(dead_code)]
impl Stepper08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_step = use_signal(window, cx, || 2);
        let is_first_step = current_step() as i32 == FIRST_STEP;
        let is_last_step = current_step() == STEPS.len();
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
                    .items_center()
                    .gap_2(),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .on_click(go_to_previous_step)
                    .disabled(is_first_step)
                    .focusable_when_disabled(true)
                    .aria_label("Previous step")
                    .child(ChevronLeftIcon::new()),
            )
            .child(
                Stepper::new()
                    .look(Look::new().gap_1())
                    .value(current_step_value)
                    .on_value_change(move |value: usize| current_step.set(value))
                    .children(STEPS.into_iter().map(|step| {
                        StepperItem::new()
                            .key(step)
                            .look(Look::new().flex_1())
                            .step(step)
                            .child(
                                StepperIndicator::new()
                                    .look(cn([bar_look(), Look::new().h_1()]))
                                    .child(
                                        div().look(Look::new().sr_only()).child(step.to_string()),
                                    ),
                            )
                    })),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .on_click(go_to_next_step)
                    .disabled(is_last_step)
                    .focusable_when_disabled(true)
                    .aria_label("Next step")
                    .child(ChevronRightIcon::new()),
            )
    }
}

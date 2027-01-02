use ndekoui_gpui::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperSeparator, StepperTrigger,
};

const STEPS: [usize; 4] = [1, 2, 3, 4];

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

pub struct Stepper01 {
    key: Key,
}

component!(Stepper01);
ndekoui_gpui::default_new!(Stepper01);

#[allow(dead_code)]
impl Stepper01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Stepper::new()
            .look(Look::new().max_w(rems(36.0)))
            .default_value(2)
            .children(STEPS.into_iter().map(|step| {
                StepperItem::new()
                    .key(step)
                    .look(Look::new().not_last(|look| look.flex_1()))
                    .step(step)
                    .child(
                        StepperTrigger::new()
                            .child(StepperIndicator::new().child(step.to_string())),
                    )
                    .when(step < STEPS.len(), |parent| {
                        parent.child(StepperSeparator::new().look(connector_look()))
                    })
            }))
    }
}

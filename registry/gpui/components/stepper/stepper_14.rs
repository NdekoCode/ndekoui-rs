use ndekoui_gpui::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperOrientation, StepperSeparator, StepperTrigger,
};

const STEPS: [usize; 4] = [1, 2, 3, 4];

fn connector_look() -> Look {
    Look::new()
        .relative()
        .group_data("step", "state=completed", |look| {
            look.bg(theme().foreground.opacity(0.1))
                .after(|look| look.scale_y(1.0).transition_duration(300))
        })
        .after(|look| {
            look.bg(theme().primary)
                .absolute()
                .inset_0()
                .origin(0.5, 0.0)
                .scale_y(0.0)
                .rounded_full()
                .transition(Moves::MOVE, 200, Curve::OutStrong)
        })
}

pub struct Stepper14 {
    key: Key,
}

component!(Stepper14);
ndekoui_gpui::default_new!(Stepper14);

#[allow(dead_code)]
impl Stepper14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper14 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Stepper::new()
            .default_value(2)
            .orientation(StepperOrientation::Vertical)
            .children(STEPS.into_iter().map(|step| {
                StepperItem::new()
                    .key(step)
                    .look(Look::new().not_last(|look| look.flex_1()))
                    .step(step)
                    .child(StepperTrigger::new().child(StepperIndicator::new()))
                    .when(step < STEPS.len(), |parent| {
                        parent.child(StepperSeparator::new().look(connector_look()))
                    })
            }))
    }
}

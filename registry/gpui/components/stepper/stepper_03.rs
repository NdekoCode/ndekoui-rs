use ndekoui_gpui::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperSeparator, StepperTrigger,
};

const STEPS: [usize; 4] = [1, 2, 3, 4];

fn dot_look() -> Look {
    Look::new()
        .size_4()
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .when_data("state=active", |look| {
            look.ring(px(2.0), theme().primary)
                .bg(transparent_black())
                .ring_inset()
        })
        .descendants("span", |look| look.sr_only())
        .svg_look(|look| look.size_3())
}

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

pub struct Stepper03 {
    key: Key,
}

component!(Stepper03);
ndekoui_gpui::default_new!(Stepper03);

#[allow(dead_code)]
impl Stepper03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Stepper::new()
            .look(Look::new().max_w(rems(36.0)))
            .default_value(2)
            .children(STEPS.into_iter().map(|step| {
                StepperItem::new()
                    .key(step)
                    .look(Look::new().not_last(|look| look.flex_1()))
                    .step(step)
                    .child(StepperTrigger::new().child(StepperIndicator::new().look(dot_look())))
                    .when(step < STEPS.len(), |parent| {
                        parent.child(StepperSeparator::new().look(connector_look()))
                    })
            }))
    }
}

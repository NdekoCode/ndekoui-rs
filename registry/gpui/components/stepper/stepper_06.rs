use gpui::Role;
use ndekoui_gpui::icons::ShuffleIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperSeparator, StepperTrigger,
};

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

pub struct Stepper06 {
    key: Key,
}

component!(Stepper06);
ndekoui_gpui::default_new!(Stepper06);

#[allow(dead_code)]
impl Stepper06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Stepper::new()
            .look(Look::new().max_w(rems(36.0)))
            .default_value(2)
            .child(
                StepperItem::new()
                    .look(Look::new().not_last(|look| look.flex_1()))
                    .step(1)
                    .child(
                        StepperTrigger::new().child(
                            StepperIndicator::new().child(
                                Avatar::new()
                                    .look(Look::new().size_6())
                                    .seed("Mike Palmer")
                                    .role(Role::Image)
                                    .aria_label("Mike Palmer"),
                            ),
                        ),
                    )
                    .child(StepperSeparator::new().look(connector_look())),
            )
            .child(
                StepperItem::new()
                    .look(Look::new().not_last(|look| look.flex_1()))
                    .step(2)
                    .loading(true)
                    .child(StepperTrigger::new().child(StepperIndicator::new()))
                    .child(StepperSeparator::new().look(connector_look())),
            )
            .child(
                StepperItem::new()
                    .look(Look::new().not_last(|look| look.flex_1()))
                    .step(3)
                    .child(
                        StepperTrigger::new().child(
                            StepperIndicator::new()
                                .child(ShuffleIcon::new().look(Look::new().size_3p5()))
                                .child(div().look(Look::new().sr_only()).child("Shuffle")),
                        ),
                    ),
            )
    }
}

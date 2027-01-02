use ndekoui_gpui::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperSeparator, StepperTitle, StepperTrigger,
};

#[derive(Clone)]
struct Step {
    step: usize,
    title: &'static str,
}

const STEPS: [Step; 3] = [
    Step {
        step: 1,
        title: "Account",
    },
    Step {
        step: 2,
        title: "Workspace",
    },
    Step {
        step: 3,
        title: "Invite team",
    },
];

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

pub struct Stepper11 {
    key: Key,
}

component!(Stepper11);
ndekoui_gpui::default_new!(Stepper11);

#[allow(dead_code)]
impl Stepper11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Stepper::new()
            .look(Look::new().container())
            .default_value(2)
            .children(STEPS.iter().map(|row| {
                StepperItem::new()
                    .key(row.step)
                    .look(
                        Look::new()
                            .not_last(|look| look.flex_1())
                            .below_container(px(512.0), |look| look.items_start()),
                    )
                    .step(row.step)
                    .child(
                        StepperTrigger::new()
                            .look(
                                Look::new()
                                    .rounded(theme().radius_md)
                                    .below_container(px(512.0), |look| look.flex_col()),
                            )
                            .child(StepperIndicator::new())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_center()
                                            .at_container(px(512.0), |look| look.text_left()),
                                    )
                                    .child(StepperTitle::new().child(row.title)),
                            ),
                    )
                    .when(row.step < STEPS.len(), |parent| {
                        parent.child(
                            StepperSeparator::new().look(cn([
                                connector_look(),
                                Look::new()
                                    .below_container(px(512.0), |look| look.mt_3p5())
                                    .at_container(px(512.0), |look| look.mx_4()),
                            ])),
                        )
                    })
            }))
    }
}

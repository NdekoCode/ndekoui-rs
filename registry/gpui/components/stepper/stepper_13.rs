use ndekoui_gpui::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperDescription, StepperIndicator, StepperItem, StepperSeparator, StepperTitle,
    StepperTrigger,
};

#[derive(Clone)]
struct Step {
    step: usize,
    title: &'static str,
    description: &'static str,
}

const STEPS: [Step; 3] = [
    Step {
        step: 1,
        title: "Account",
        description: "Your name and email",
    },
    Step {
        step: 2,
        title: "Workspace",
        description: "Name and web address",
    },
    Step {
        step: 3,
        title: "Invite team",
        description: "Add a few teammates",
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

pub struct Stepper13 {
    key: Key,
}

component!(Stepper13);
ndekoui_gpui::default_new!(Stepper13);

#[allow(dead_code)]
impl Stepper13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper13 {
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
                            .below_container(px(576.0), |look| look.items_start()),
                    )
                    .step(row.step)
                    .child(
                        StepperTrigger::new()
                            .look(
                                Look::new()
                                    .gap_4()
                                    .rounded(theme().radius_md)
                                    .below_container(px(576.0), |look| look.flex_col()),
                            )
                            .child(StepperIndicator::new())
                            .child(
                                div()
                                    .look(
                                        Look::new().text_center().at_container(px(576.0), |look| {
                                            look.order(-1).text_left()
                                        }),
                                    )
                                    .child(StepperTitle::new().child(row.title))
                                    .child(
                                        StepperDescription::new()
                                            .look(
                                                Look::new().below_container(px(448.0), |look| {
                                                    look.hidden()
                                                }),
                                            )
                                            .child(row.description),
                                    ),
                            ),
                    )
                    .when(row.step < STEPS.len(), |parent| {
                        parent.child(
                            StepperSeparator::new().look(cn([
                                connector_look(),
                                Look::new()
                                    .below_container(px(576.0), |look| look.mt_3p5())
                                    .at_container(px(576.0), |look| look.mx_4()),
                            ])),
                        )
                    })
            }))
    }
}

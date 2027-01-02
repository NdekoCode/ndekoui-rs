use ndekoui_gpui::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperDescription, StepperIndicator, StepperItem, StepperSeparator, StepperTitle,
    StepperTrigger,
};

#[derive(Clone)]
struct OnboardingStep {
    step: usize,
    title: &'static str,
    description: &'static str,
}

const ONBOARDING_STEPS: [OnboardingStep; 4] = [
    OnboardingStep {
        step: 1,
        title: "Account",
        description: "Your name and email",
    },
    OnboardingStep {
        step: 2,
        title: "Workspace",
        description: "Name and web address",
    },
    OnboardingStep {
        step: 3,
        title: "Invite team",
        description: "Add a few teammates",
    },
    OnboardingStep {
        step: 4,
        title: "First project",
        description: "Pick a template",
    },
];

const LAST_STEP: usize = ONBOARDING_STEPS.len();

fn has_next_step(step: usize) -> bool {
    step < LAST_STEP
}

pub struct StepperDemo {
    key: Key,
}

component!(StepperDemo);
ndekoui_gpui::default_new!(StepperDemo);

#[allow(dead_code)]
impl StepperDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for StepperDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Stepper::new()
            .look(Look::new().container().w_full().max_w(rems(48.0)))
            .default_value(2)
            .children(ONBOARDING_STEPS.into_iter().map(|entry| {
                StepperItem::new()
                    .key(entry.step)
                    .look(
                        Look::new()
                            .not_last(|look| look.flex_1())
                            .below_container(px(576.0), |look| look.items_start()),
                    )
                    .step(entry.step)
                    .child(
                        StepperTrigger::new()
                            .look(
                                Look::new()
                                    .rounded(theme().radius_md)
                                    .below_container(px(576.0), |look| look.flex_col()),
                            )
                            .child(StepperIndicator::new())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_center()
                                            .at_container(px(576.0), |look| look.text_left()),
                                    )
                                    .child(StepperTitle::new().child(entry.title))
                                    .child(
                                        StepperDescription::new()
                                            .look(
                                                Look::new().below_container(px(448.0), |look| {
                                                    look.hidden()
                                                }),
                                            )
                                            .child(entry.description),
                                    ),
                            ),
                    )
                    .when(has_next_step(entry.step), |parent| {
                        parent.child(
                            StepperSeparator::new().look(
                                Look::new()
                                    .below_container(px(576.0), |look| look.mt_3p5())
                                    .at_container(px(576.0), |look| look.mx_4()),
                            ),
                        )
                    })
            }))
    }
}

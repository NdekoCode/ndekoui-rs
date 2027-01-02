use ndekoui_gpui::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperTitle, StepperTrigger,
};

#[derive(Clone)]
struct Step {
    step: usize,
    title: &'static str,
}

const STEPS: [Step; 4] = [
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
    Step {
        step: 4,
        title: "Choose plan",
    },
];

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

pub struct Stepper07 {
    key: Key,
}

component!(Stepper07);
ndekoui_gpui::default_new!(Stepper07);

#[allow(dead_code)]
impl Stepper07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Stepper::new()
            .look(Look::new().max_w(rems(36.0)).items_start().gap_4())
            .default_value(2)
            .children(STEPS.iter().map(|row| {
                StepperItem::new()
                    .key(row.step)
                    .look(Look::new().flex_1())
                    .step(row.step)
                    .child(
                        StepperTrigger::new()
                            .look(
                                Look::new()
                                    .w_full()
                                    .flex_col()
                                    .items_start()
                                    .gap_2()
                                    .rounded(theme().radius_md),
                            )
                            .child(
                                StepperIndicator::new()
                                    .look(cn([bar_look(), Look::new().h_1()]))
                                    .child(
                                        div()
                                            .look(Look::new().sr_only())
                                            .child(row.step.to_string()),
                                    ),
                            )
                            .child(StepperTitle::new().child(row.title)),
                    )
            }))
    }
}

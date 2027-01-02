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

fn separator_look() -> Look {
    Look::new()
        .absolute()
        .right_0()
        .top_3()
        .left(relative(0.5))
        .m_0()
        .ml(rems(0.875))
        .order(-1)
        .translate_y(relative(-0.5))
        .group_data("stepper", "orientation=horizontal", |look| {
            look.w_calc(1.0, px(-28.0)).flex_none()
        })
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

pub struct Stepper10 {
    key: Key,
}

component!(Stepper10);
ndekoui_gpui::default_new!(Stepper10);

#[allow(dead_code)]
impl Stepper10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper10 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Stepper::new()
            .default_value(2)
            .children(STEPS.iter().map(|row| {
                StepperItem::new()
                    .key(row.step)
                    .look(Look::new().relative().flex_1().flex_col())
                    .step(row.step)
                    .child(
                        StepperTrigger::new()
                            .look(
                                Look::new()
                                    .flex_col()
                                    .gap_3()
                                    .rounded(theme().radius_md)
                                    .text_center(),
                            )
                            .child(StepperIndicator::new())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_0p5().px_2())
                                    .child(StepperTitle::new().child(row.title))
                                    .child(StepperDescription::new().child(row.description)),
                            ),
                    )
                    .when(row.step < STEPS.len(), |parent| {
                        parent.child(
                            StepperSeparator::new().look(cn([connector_look(), separator_look()])),
                        )
                    })
            }))
    }
}

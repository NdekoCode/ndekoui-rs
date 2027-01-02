use ndekoui_gpui::prelude::*;

use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperOrientation, StepperSeparator, StepperTitle,
    StepperTrigger,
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

fn separator_look() -> Look {
    Look::new()
        .absolute()
        .bottom_0()
        .top(rems(1.625))
        .left_3()
        .order(-1)
        .m_0()
        .translate_x(relative(-0.5))
        .group_data("stepper", "orientation=horizontal", |look| {
            look.w_calc(1.0, px(-28.0)).flex_none()
        })
        .group_data("stepper", "orientation=vertical", |look| {
            look.h_calc(1.0, px(-28.0))
        })
}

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

pub struct Stepper16 {
    key: Key,
}

component!(Stepper16);
ndekoui_gpui::default_new!(Stepper16);

#[allow(dead_code)]
impl Stepper16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stepper16 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Stepper::new()
            .default_value(2)
            .orientation(StepperOrientation::Vertical)
            .children(STEPS.iter().map(|row| {
                StepperItem::new()
                    .key(row.step)
                    .look(
                        Look::new()
                            .relative()
                            .items_start()
                            .not_last(|look| look.flex_1()),
                    )
                    .step(row.step)
                    .child(
                        StepperTrigger::new()
                            .look(
                                Look::new()
                                    .items_start()
                                    .rounded(theme().radius_md)
                                    .pb_12()
                                    .last(|look| look.pb_0()),
                            )
                            .child(StepperIndicator::new())
                            .child(
                                div()
                                    .look(Look::new().mt_0p5().px_2().text_left())
                                    .child(StepperTitle::new().child(row.title)),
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

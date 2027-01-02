use ndekoui_gpui::icons::{
    BanIcon, CheckIcon, CircleDashedIcon, HandIcon, LoaderCircleIcon, PauseIcon,
};
use ndekoui_gpui::prelude::*;

use super::model::{RunState, StepState};

fn mark_look() -> Look {
    Look::new()
        .relative()
        .z(1)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
        .svg_look(|look| look.size_3p5())
}

fn turn_look() -> Look {
    Look::new()
        .animate(Animation::Spin)
        .motion_reduce(|look| look.animate(Animation::None))
}

fn look_of(state: StepState) -> Look {
    match state {
        StepState::Ahead | StepState::Skipped => Look::new()
            .bg(theme().foreground.opacity(0.05))
            .text_color(theme().muted_foreground),
        StepState::Active => Look::new()
            .bg(theme().primary.opacity(0.1))
            .text_color(theme().primary_ink),
        StepState::Waiting => Look::new()
            .bg(theme().warning.opacity(0.1))
            .text_color(theme().warning_foreground),
        StepState::Done => Look::new()
            .bg(theme().success.opacity(0.1))
            .text_color(theme().success_foreground),
    }
}

fn step_state_of(state: RunState) -> StepState {
    match state {
        RunState::Ready | RunState::Paused => StepState::Ahead,
        RunState::Running => StepState::Active,
        RunState::Waiting => StepState::Waiting,
        RunState::Stopped => StepState::Skipped,
        RunState::Done => StepState::Done,
    }
}

pub struct StepMark {
    key: Key,
    state: StepState,
    is_moving: bool,
}

component!(StepMark);

#[allow(dead_code)]
impl StepMark {
    #[track_caller]
    pub fn new(state: StepState) -> Self {
        Self {
            key: Key::here(),
            state,
            is_moving: false,
        }
    }

    pub fn is_moving(mut self, is_moving: bool) -> Self {
        self.is_moving = is_moving;
        self
    }
}

impl RenderOnce for StepMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state, is_moving, ..
        } = self;

        div()
            .look(cn([mark_look(), look_of(state)]))
            .data("aria-hidden", true)
            .child(match state {
                StepState::Ahead => CircleDashedIcon::new().into_any_element(),
                StepState::Active if is_moving => {
                    LoaderCircleIcon::new().look(turn_look()).into_any_element()
                }
                StepState::Active => PauseIcon::new().into_any_element(),
                StepState::Waiting => HandIcon::new().into_any_element(),
                StepState::Done => CheckIcon::new().into_any_element(),
                StepState::Skipped => BanIcon::new().into_any_element(),
            })
    }
}

pub struct RunMark {
    key: Key,
    state: RunState,
}

component!(RunMark);

#[allow(dead_code)]
impl RunMark {
    #[track_caller]
    pub fn new(state: RunState) -> Self {
        Self {
            key: Key::here(),
            state,
        }
    }
}

impl RenderOnce for RunMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { state, .. } = self;

        StepMark::new(step_state_of(state)).is_moving(true)
    }
}

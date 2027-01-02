use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{CheckIcon, CircleIcon, LoaderCircleIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::data::{ADDRESS_HOST, Way, filled_count_of, tasks_of};
use super::parts::StepTitle;
use super::session::Session;

fn task_state_of(index: usize, done: usize) -> &'static str {
    if index < done {
        return "done";
    }
    if index == done {
        return "running";
    }
    "waiting"
}

fn task_look_of(state: &str) -> Look {
    if state == "waiting" {
        return Look::new()
            .text_color(theme().muted_foreground)
            .flex()
            .items_center()
            .gap_3()
            .py_2p5()
            .text_size(px(13.0))
            .transition(Moves::COLORS, 200, Curve::Default);
    }
    Look::new()
        .text_color(theme().foreground)
        .flex()
        .items_center()
        .gap_3()
        .py_2p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn invited_line_of(count: usize) -> String {
    match count {
        0 => "Nobody is invited yet. You can do it from the member list.".to_string(),
        1 => "1 invitation is on its way.".to_string(),
        _ => format!("{count} invitations are on their way."),
    }
}

pub struct PreparingStep {
    key: Key,
    session: Session,
}

roots!(PreparingStep);

#[allow(dead_code)]
impl PreparingStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for PreparingStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        let tasks = tasks_of(session.way.cloned());
        let done = session.done_tasks.cloned();
        let count = tasks.len();
        let shown_done = done.min(count);
        let share = shown_done * 100 / count;
        Roots::new()
            .child(
                StepTitle::new()
                    .title("Getting things ready")
                    .takes_focus(true)
                    .child("This takes a few seconds."),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.08))
                            .h_1p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .role(Role::ProgressIndicator)
                    .aria_label("Workspace setup")
                    .aria_min_numeric_value(0f64)
                    .aria_max_numeric_value((count) as f64)
                    .aria_numeric_value((shown_done) as f64)
                    .child(
                        div().look(cn([
                            Look::new()
                                .bg(theme().primary)
                                .block()
                                .h_full()
                                .w_full()
                                .origin(0.0, 0.5)
                                .rounded_full()
                                .transition(Moves::MOVE, 500, Curve::OutStrong)
                                .motion_reduce(|look| look.no_transition()),
                            Look::new().scale_x(share as f32 / 100.0).scale_y(1.0),
                        ])),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .rounded(theme().radius_xl)
                            .px_4()
                            .py_2(),
                    )
                    .role(Role::List)
                    .children(tasks.iter().copied().enumerate().map(|(index, task)| {
                        div()
                            .id(task)
                            .look(task_look_of(task_state_of(index, done)))
                            .child(
                                Swap::new()
                                    .swap_key(task_state_of(index, done).to_string())
                                    .content({
                                        let done = done.clone();
                                        move || match task_state_of(index, done) {
                                            "done" => CheckIcon::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().success_foreground)
                                                        .size_4(),
                                                )
                                                .into_any_element(),
                                            "running" => LoaderCircleIcon::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().primary_ink)
                                                        .size_4()
                                                        .animate(Animation::Spin),
                                                )
                                                .into_any_element(),
                                            _ => CircleIcon::new()
                                                .look(Look::new().size_4().opacity(0.5))
                                                .into_any_element(),
                                        }
                                    }),
                            )
                            .child(task)
                    })),
            )
    }
}

pub struct DoneStep {
    key: Key,
    session: Session,
}

roots!(DoneStep);

#[allow(dead_code)]
impl DoneStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for DoneStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        let name = session.organisation_name();
        let slug = session.organisation_slug();
        let address = format!("{slug}.{ADDRESS_HOST}");
        let is_new = session.way.cloned() == Way::Create;
        let invited_count = filled_count_of(&session.invites.read());
        Roots::new()
            .child(StatusOrb::new().tone(StatusOrbTone::Success))
            .child(
                StepTitle::new()
                    .title(format!("{name} is open"))
                    .takes_focus(true)
                    .map(|parent| {
                        if is_new {
                            return parent.child(invited_line_of(invited_count));
                        }
                        parent.child("The team knows you are here.")
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .py_1p5()
                            .pr_2()
                            .pl_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0)),
                            )
                            .child(address.clone()),
                    )
                    .child(
                        CopyButton::new()
                            .text(address.clone())
                            .label("Copy the address"),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Lg)
                    .on_click(move |_| session.restart())
                    .child("Set up another organisation"),
            )
    }
}

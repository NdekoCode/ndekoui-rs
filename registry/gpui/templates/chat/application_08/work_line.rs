use gpui::Role;
use ndekoui_gpui::icons::CircleXIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{CallStatus, Timespan, elapsed_of, format_duration};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{PLAN, plan_seed_of};
use super::session::{PlanRun, Stage, StepStatus};

fn segment_look() -> Look {
    Look::new()
        .h_1()
        .min_w_0()
        .flex_1()
        .rounded_full()
        .transition(Moves::COLORS, 300, Curve::Default)
}

fn titles() -> Vec<String> {
    let titles = PLAN.iter().map(|seed| seed.title.to_string());
    titles.collect()
}

fn segment_tone_of(status: StepStatus) -> Look {
    match status {
        StepStatus::Upcoming => Look::new().bg(theme().foreground.opacity(0.1)),
        StepStatus::Running => Look::new()
            .bg(theme().primary.opacity(0.45))
            .animate(Animation::Pulse),
        StepStatus::Waiting => Look::new().bg(theme().warning),
        StepStatus::Done => Look::new().bg(theme().primary),
        StepStatus::Skipped => Look::new().bg(theme().foreground.opacity(0.1)),
    }
}

fn step_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "to do",
        StepStatus::Running => "running",
        StepStatus::Waiting => "waiting on you",
        StepStatus::Done => "done",
        StepStatus::Skipped => "skipped",
    }
}

fn current_run_of(plan: &[PlanRun]) -> Option<&PlanRun> {
    let live = plan.iter().find(|run| run.status == StepStatus::Running);
    if live.is_some() {
        return live;
    }
    plan.iter().find(|run| run.status == StepStatus::Waiting)
}

fn title_of(plan: &[PlanRun], stage: Stage, duration: &str) -> String {
    if stage == Stage::Done {
        return format!("Worked for {duration}");
    }
    if stage == Stage::Declined {
        return String::from("Run stopped at the request");
    }
    if stage == Stage::Stopped {
        return String::from("Stopped by you");
    }
    let current = current_run_of(plan);
    let Some(current) = current else {
        return String::from("Working");
    };
    plan_seed_of(current.id).title.to_string()
}

fn is_clock_running(stage: Stage) -> bool {
    let is_working = stage == Stage::Working;
    let is_answering = stage == Stage::Answering;
    is_working || is_answering
}

fn mark_of(stage: Stage) -> CallStatus {
    if stage == Stage::Asking {
        return CallStatus::Waiting;
    }
    if stage == Stage::Done {
        return CallStatus::Done;
    }
    CallStatus::Running
}

fn is_halted_in(stage: Stage) -> bool {
    let is_declined = stage == Stage::Declined;
    let is_stopped = stage == Stage::Stopped;
    is_declined || is_stopped
}

pub struct WorkLine {
    key: Key,
    plan: Vec<PlanRun>,
    stage: Stage,
    started_at: Option<f64>,
    ended_at: Option<f64>,
    can_show_details: bool,
    on_show_details: EventHandler<()>,
}

component!(WorkLine);

#[allow(dead_code)]
impl WorkLine {
    #[track_caller]
    pub fn new(plan: Vec<PlanRun>, stage: Stage) -> Self {
        Self {
            key: Key::here(),
            plan,
            stage,
            started_at: None,
            ended_at: None,
            can_show_details: false,
            on_show_details: Callback::new(|_| {}),
        }
    }

    pub fn started_at(mut self, started_at: f64) -> Self {
        self.started_at = Some(started_at);
        self
    }

    pub fn ended_at(mut self, ended_at: f64) -> Self {
        self.ended_at = Some(ended_at);
        self
    }

    pub fn can_show_details(mut self, can_show_details: bool) -> Self {
        self.can_show_details = can_show_details;
        self
    }

    pub fn on_show_details(mut self, on_show_details: impl Fn(()) + 'static) -> Self {
        self.on_show_details = Callback::new(on_show_details);
        self
    }
}

impl RenderOnce for WorkLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            plan,
            stage,
            started_at,
            ended_at,
            can_show_details,
            on_show_details,
            ..
        } = self;

        let span = Timespan {
            started_at,
            ended_at,
        };
        let end = ended_at.unwrap_or(0.0);
        let elapsed = elapsed_of(span, end);
        let duration = format_duration(elapsed);
        let title = title_of(&plan, stage, &duration);
        let is_halted = is_halted_in(stage);
        let is_waiting = stage == Stage::Asking;
        div()
            .look(Look::new().flex().flex_col().gap_2().px_1())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .gap_2()
                            .text_size(px(13.0)),
                    )
                    .when(!is_halted, |parent| {
                        parent.child(CallStatusMark::new().status(mark_of(stage)))
                    })
                    .when(is_halted, |parent| {
                        parent.child(
                            CircleXIcon::new().look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .size_4()
                                    .flex_shrink_0(),
                            ),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(WordRoll::new().text(title).labels(titles())),
                    )
                    .when(is_clock_running(stage), |parent| {
                        parent.child(
                            LiveDuration::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .w_10()
                                        .flex_shrink_0()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .item(span)
                                .is_running(true),
                        )
                    })
                    .when(is_waiting, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().warning_foreground)
                                        .flex_shrink_0()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Waiting on you"),
                        )
                    })
                    .when(can_show_details, |parent| {
                        parent.child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .ml_auto()
                                        .h_6()
                                        .flex_shrink_0()
                                        .px_2(),
                                )
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_show_details.call(()))
                                .child("Run details"),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_1())
                    .role(Role::List)
                    .aria_label("Steps of the run")
                    .children(plan.into_iter().map(|run| {
                        div()
                            .id(run.id.key())
                            .look(cn([segment_look(), segment_tone_of(run.status)]))
                            .child(div().look(Look::new().sr_only()).child(format!(
                                "{}, {}",
                                plan_seed_of(run.id).title,
                                step_word_of(run.status)
                            )))
                    })),
            )
    }
}

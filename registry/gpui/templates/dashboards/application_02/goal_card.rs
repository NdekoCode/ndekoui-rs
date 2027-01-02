use gpui::Role;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::wash::Wash;

use super::data::Sprint;
use super::health_figures::{Goal, GoalTone, percent_amount_of};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const MOVE_MS: u64 = 300;

const MARKER_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const MARKER_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const MARKER_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const MARKER_MOTION: PresenceMotion = PresenceMotion {
    initial: MARKER_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: MARKER_HIDDEN,
    transition: MARKER_IN,
    delay: 0.0,
    exit_transition: MARKER_OUT,
    exit_delay: 0.0,
};

fn verdict_tone_of(tone: GoalTone) -> Look {
    match tone {
        GoalTone::Good => Look::new().text_color(theme().success_foreground),
        GoalTone::Behind => Look::new().text_color(theme().warning_foreground),
        GoalTone::Neutral => Look::new().text_color(theme().foreground),
    }
}

fn task_word_of(count: u32) -> &'static str {
    if count == 1 {
        return "task";
    }
    "tasks"
}

fn value_text_of(goal: &Goal) -> String {
    let task_word = task_word_of(goal.planned);
    format!("{} of {} {task_word} done", goal.done, goal.planned)
}

fn fill_style_of(share: f64) -> Look {
    let hidden_share = 1.0 - share;
    Look::new()
        .translate_x(relative(-hidden_share as f32))
        .transition(Moves::MOVE, MOVE_MS, Curve::InOutStrong)
}

fn marker_position_of(share: f64) -> Look {
    Look::new().translate_x(relative(share as f32))
}

fn kept_share_of(current: Option<f64>, last: f64) -> f64 {
    let Some(current) = current else {
        return last;
    };
    current
}

struct GoalMeter {
    key: Key,
    goal: Goal,
}

component!(GoalMeter);

impl GoalMeter {
    #[track_caller]
    pub fn new(goal: Goal) -> Self {
        Self {
            key: Key::here(),
            goal,
        }
    }
}

impl RenderOnce for GoalMeter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { goal, .. } = self;

        let value_text = value_text_of(&goal);
        let fill_style = fill_style_of(goal.share);
        let has_marker = goal.expected_share.is_some();
        let marker = use_presence(window, cx, has_marker, MARKER_MOTION);
        let kept_marker_share = use_hook(window, cx, || CopyValue::new(0.0));
        let last_share = kept_marker_share.cloned();
        let marker_share = kept_share_of(goal.expected_share, last_share);
        kept_marker_share.set(marker_share);
        let position = marker_position_of(marker_share);
        let look = marker.look();
        let marker_style = cn([position, look]);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.08))
                    .relative()
                    .h_2()
                    .rounded_full(),
            )
            .role(Role::ProgressIndicator)
            .aria_label("Sprint progress")
            .aria_min_numeric_value(0f64)
            .aria_max_numeric_value((goal.planned) as f64)
            .aria_numeric_value((goal.done) as f64)
            .aria_value(value_text)
            .child(
                div()
                    .look(
                        Look::new()
                            .absolute()
                            .inset_0()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .child(
                        div().look(cn([
                            Look::new()
                                .bg(theme().primary)
                                .absolute()
                                .inset_0()
                                .rounded_full(),
                            fill_style,
                        ])),
                    ),
            )
            .when(marker.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .pointer_events_none()
                                .absolute()
                                .top_neg_1()
                                .bottom_neg_1()
                                .left_0()
                                .w_full(),
                            marker_style,
                        ]))
                        .data("aria-hidden", true)
                        .child(
                            div().look(
                                Look::new()
                                    .bg(theme().foreground)
                                    .ring(px(2.0), theme().card)
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left_0()
                                    .w_0p5()
                                    .translate_x(relative(-0.5))
                                    .rounded_full(),
                            ),
                        )
                        .carried(marker),
                )
            })
    }
}

pub struct GoalCard {
    key: Key,
    sprint: &'static Sprint,
    goal: Goal,
}

component!(GoalCard);

#[allow(dead_code)]
impl GoalCard {
    #[track_caller]
    pub fn new(sprint: &'static Sprint, goal: Goal) -> Self {
        Self {
            key: Key::here(),
            sprint,
            goal,
        }
    }
}

impl RenderOnce for GoalCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { sprint, goal, .. } = self;

        let share_amount = percent_amount_of(goal.share);
        let done = f64::from(goal.done);
        let planned = f64::from(goal.planned);
        let has_marker = goal.expected_share.is_some();
        let task_word = task_word_of(goal.planned);
        let label = format!("Sprint {} goal", sprint.number);
        let tone_look = verdict_tone_of(goal.tone);
        let verdict_look = cn([Look::new().font_weight(FontWeight::MEDIUM), tone_look]);
        div()
            .look(
                Look::new()
                    .surface_brand()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_5(),
            )
            .role(Role::Region)
            .aria_label(label.clone())
            .child(Wash::new())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Illustrative figures"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_base()
                            .line_height(rems(1.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .balance(),
                    )
                    .child(sprint.goal),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .justify_between()
                            .gap_x_6()
                            .gap_y_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_1p5())
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(done),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("of"),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .value(planned),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(format!("{task_word} done")),
                            ),
                    )
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(share_amount)
                            .suffix("%"),
                    ),
            )
            .child(GoalMeter::new(goal.clone()))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_4()
                            .gap_y_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(div().look(verdict_look).child(goal.verdict.clone()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5(),
                            )
                            .when(has_marker, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().foreground)
                                                .block()
                                                .h_2p5()
                                                .w_0p5()
                                                .rounded_full(),
                                        )
                                        .data("aria-hidden", true),
                                )
                            })
                            .child(goal.time_line.clone()),
                    ),
            )
    }
}

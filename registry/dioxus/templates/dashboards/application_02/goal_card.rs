use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::wash::Wash;

use super::data::Sprint;
use super::health_figures::{Goal, GoalTone, percent_amount_of};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const MOVE_TRANSITION: Transition = Transition::tween(0.3, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const MARKER_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const MARKER_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const MARKER_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

/// The marker fades in and out; reduced motion keeps the fade and only drops the slide.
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

fn verdict_tone_of(tone: GoalTone) -> &'static str {
    match tone {
        GoalTone::Good => "text-success-foreground",
        GoalTone::Behind => "text-warning-foreground",
        GoalTone::Neutral => "text-foreground",
    }
}

fn move_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MOVE_TRANSITION
}

fn task_word_of(count: u32) -> &'static str {
    if count == 1 {
        return "task";
    }
    "tasks"
}

fn percent_text_of(share: f64) -> String {
    let percent = share * 100.0;
    format!("{percent}%")
}

fn value_text_of(goal: &Goal) -> String {
    let task_word = task_word_of(goal.planned);
    format!("{} of {} {task_word} done", goal.done, goal.planned)
}

/// The fill slides in from the left, as motion writes `x`: `none` once it fills the meter.
fn fill_transform_of(share: f64) -> String {
    let hidden_share = 1.0 - share;
    if hidden_share == 0.0 {
        return "none".to_string();
    }
    let hidden_text = percent_text_of(hidden_share);
    format!("translateX(-{hidden_text})")
}

fn fill_style_of(share: f64, transition: Transition) -> String {
    let transform = fill_transform_of(share);
    let timing = transition.css_timing();
    let glide = timing.transition("transform");
    format!("transform:{transform};transition:{glide}")
}

/// Where the marker stands, as motion writes `x`: `none` at the start of the meter.
fn marker_position_of(share: f64) -> String {
    if share == 0.0 {
        return "transform:none".to_string();
    }
    let offset = percent_text_of(share);
    format!("transform:translateX({offset})")
}

/// A leaving marker stays where it stood, as motion keeps the last render of an element it plays out.
fn kept_share_of(current: Option<f64>, last: f64) -> f64 {
    let Some(current) = current else {
        return last;
    };
    current
}

/// Done against planned, with a marker where the team should be by today. Both slide into place.
#[component]
fn GoalMeter(goal: Goal, transition: Transition) -> Element {
    let value_text = value_text_of(&goal);
    let fill_style = fill_style_of(goal.share, transition);
    let has_marker = goal.expected_share.is_some();
    let marker = use_presence(has_marker, MARKER_MOTION);
    let mut kept_marker_share = use_hook(|| CopyValue::new(0.0));
    let last_share = kept_marker_share.cloned();
    let marker_share = kept_share_of(goal.expected_share, last_share);
    kept_marker_share.set(marker_share);
    let position = marker_position_of(marker_share);
    let look = marker.style();
    let marker_style = format!("{position};{look}");
    rsx! {
        div {
            role: "progressbar",
            "aria-label": "Sprint progress",
            "aria-valuemin": "0",
            "aria-valuemax": "{goal.planned}",
            "aria-valuenow": "{goal.done}",
            "aria-valuetext": value_text,
            class: "bg-foreground/[0.08] relative h-2 rounded-full",
            span { class: "absolute inset-0 overflow-hidden rounded-full",
                span {
                    class: "bg-primary absolute inset-0 rounded-full",
                    style: fill_style,
                }
            }
            if marker.is_mounted() {
                span {
                    "aria-hidden": "true",
                    class: "pointer-events-none absolute -inset-y-1 left-0 w-full",
                    style: marker_style,
                    "data-ndekoui-presence": marker.mark(),
                    onmounted: move |event| marker.on_mounted(event),
                    span { class: "bg-foreground ring-card absolute inset-y-0 left-0 w-0.5 -translate-x-1/2 rounded-full ring-2" }
                }
            }
        }
    }
}

/// The sprint goal: done against planned, the pace verdict, and the time left.
#[component]
pub fn GoalCard(sprint: &'static Sprint, goal: Goal) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = move_transition_of(should_reduce_motion());
    let share_amount = percent_amount_of(goal.share);
    let done = f64::from(goal.done);
    let planned = f64::from(goal.planned);
    let has_marker = goal.expected_share.is_some();
    let task_word = task_word_of(goal.planned);
    let label = format!("Sprint {} goal", sprint.number);
    let tone_class = verdict_tone_of(goal.tone);
    let verdict_class = cn(&["font-medium", tone_class]);
    rsx! {
        section {
            "aria-label": "{label}",
            class: "surface-brand relative isolate flex flex-col gap-4 rounded-xl p-5",
            Wash {}
            div { class: "flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1",
                p { class: "text-muted-foreground text-xs font-medium", "{label}" }
                span { class: "text-muted-foreground text-xs", "Illustrative figures" }
            }
            p { class: "text-base font-semibold text-balance", "{sprint.goal}" }
            div { class: "flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1",
                p { class: "flex items-baseline gap-1.5",
                    MotionNumber { value: done, class: "text-2xl font-semibold" }
                    span { class: "text-muted-foreground text-[13px]", "of" }
                    MotionNumber { value: planned, class: "text-[13px] font-medium" }
                    span { class: "text-muted-foreground text-[13px]", "{task_word} done" }
                }
                MotionNumber {
                    value: share_amount,
                    suffix: "%",
                    class: "text-lg font-semibold",
                }
            }
            GoalMeter { goal: goal.clone(), transition }
            div { class: "flex flex-wrap items-center justify-between gap-x-4 gap-y-1 text-xs",
                span { class: verdict_class, "{goal.verdict}" }
                span { class: "text-muted-foreground flex items-center gap-1.5",
                    if has_marker {
                        span {
                            "aria-hidden": "true",
                            class: "bg-foreground inline-block h-2.5 w-0.5 rounded-full",
                        }
                    }
                    "{goal.time_line}"
                }
            }
        }
    }
}

use leptos::prelude::*;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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
fn kept_share_of(current: Option<f64>, last: Option<&f64>) -> f64 {
    if let Some(current) = current {
        return current;
    }
    let kept = last.copied();
    kept.unwrap_or(0.0)
}

/// Done against planned, with a marker where the team should be by today. Both slide into place.
#[component]
fn GoalMeter(goal: Signal<Goal>, transition: Signal<Transition>) -> impl IntoView {
    let planned = move || goal.with(|current| current.planned.to_string());
    let done = move || goal.with(|current| current.done.to_string());
    let value_text = move || goal.with(value_text_of);
    let fill_style = move || {
        let share = goal.with(|current| current.share);
        let current_transition = transition.get();
        fill_style_of(share, current_transition)
    };
    let has_marker = Signal::derive(move || goal.with(|current| current.expected_share.is_some()));
    let marker = use_presence(has_marker, MARKER_MOTION);
    let marker_share = Memo::new(move |last: Option<&f64>| {
        let expected_share = goal.with(|current| current.expected_share);
        kept_share_of(expected_share, last)
    });
    let marker_style = move || {
        let share = marker_share.get();
        let position = marker_position_of(share);
        let look = marker.style();
        format!("{position};{look}")
    };
    view! {
        <div
            role="progressbar"
            aria-label="Sprint progress"
            aria-valuemin="0"
            aria-valuemax=planned
            aria-valuenow=done
            aria-valuetext=value_text
            class="bg-foreground/[0.08] relative h-2 rounded-full"
        >
            <span class="absolute inset-0 overflow-hidden rounded-full">
                <span class="bg-primary absolute inset-0 rounded-full" style=fill_style></span>
            </span>
            <Show when=move || marker.is_mounted()>
                <span
                    aria-hidden="true"
                    class="pointer-events-none absolute -inset-y-1 left-0 w-full"
                    style=marker_style
                    node_ref=marker.node()
                >
                    <span class="bg-foreground ring-card absolute inset-y-0 left-0 w-0.5 -translate-x-1/2 rounded-full ring-2"></span>
                </span>
            </Show>
        </div>
    }
}

/// The sprint goal: done against planned, the pace verdict, and the time left.
#[component]
pub fn GoalCard(
    #[prop(into)] sprint: Signal<&'static Sprint>,
    #[prop(into)] goal: Signal<Goal>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || move_transition_of(should_reduce_motion.get()));
    let share_amount =
        Signal::derive(move || goal.with(|current| percent_amount_of(current.share)));
    let done = Signal::derive(move || goal.with(|current| f64::from(current.done)));
    let planned = Signal::derive(move || goal.with(|current| f64::from(current.planned)));
    let has_marker = move || goal.with(|current| current.expected_share.is_some());
    let label = move || {
        let current = sprint.get();
        format!("Sprint {} goal", current.number)
    };
    let sprint_goal = move || {
        let current = sprint.get();
        current.goal
    };
    let done_text = move || {
        let task_word = goal.with(|current| task_word_of(current.planned));
        format!("{task_word} done")
    };
    let verdict_class = move || {
        let tone = goal.with(|current| current.tone);
        let tone_class = verdict_tone_of(tone);
        cn(&["font-medium", tone_class])
    };
    let verdict = move || goal.with(|current| current.verdict.clone());
    let time_line = move || goal.with(|current| current.time_line.clone());
    view! {
        <section
            aria-label=label
            class="surface-brand relative isolate flex flex-col gap-4 rounded-xl p-5"
        >
            <Wash />
            <div class="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
                <p class="text-muted-foreground text-xs font-medium">{label}</p>
                <span class="text-muted-foreground text-xs">"Illustrative figures"</span>
            </div>
            <p class="text-base font-semibold text-balance">{sprint_goal}</p>
            <div class="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1">
                <p class="flex items-baseline gap-1.5">
                    <MotionNumber value=done class="text-2xl font-semibold" />
                    <span class="text-muted-foreground text-[13px]">"of"</span>
                    <MotionNumber value=planned class="text-[13px] font-medium" />
                    <span class="text-muted-foreground text-[13px]">{done_text}</span>
                </p>
                <MotionNumber value=share_amount suffix="%" class="text-lg font-semibold" />
            </div>
            <GoalMeter goal=goal transition=transition />
            <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-1 text-xs">
                <span class=verdict_class>{verdict}</span>
                <span class="text-muted-foreground flex items-center gap-1.5">
                    <Show when=has_marker>
                        <span
                            aria-hidden="true"
                            class="bg-foreground inline-block h-2.5 w-0.5 rounded-full"
                        ></span>
                    </Show>
                    {time_line}
                </span>
            </div>
        </section>
    }
}

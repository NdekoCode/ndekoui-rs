use dioxus::prelude::*;

use self::parts::dates::day_label_of;
use self::parts::markers::{MARKER, MARKER_RAIL, MARKER_ROW};
use self::parts::step_state::{StepStateNote, current_step_of, step_state_of};
use crate::components::motion_word_roll::WordRoll;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;
use crate::components::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

struct OnboardingStep {
    day: &'static str,
    title: &'static str,
    detail: &'static str,
}

const FIRST_WEEK: [OnboardingStep; 4] = [
    OnboardingStep {
        day: "2026-11-09",
        title: "Laptop and accounts",
        detail: "Collect your laptop and sign in to mail, chat and the tracker.",
    },
    OnboardingStep {
        day: "2026-11-10",
        title: "Ship a small fix",
        detail: "Pick a starter issue and take it through review with your buddy.",
    },
    OnboardingStep {
        day: "2026-11-12",
        title: "Sit in on a client call",
        detail: "Join the Oatfield weekly and write up the notes.",
    },
    OnboardingStep {
        day: "2026-11-13",
        title: "First week review",
        detail: "Thirty minutes with your lead on what worked and what was missing.",
    },
];

const STEP_COUNT: u32 = 4;

const DONE_AT_START: u32 = 2;

const CIRCLE_LOOK: &str = concat!(
    "text-primary-foreground scale-90 group-aria-[current=step]/timeline-item:border-foreground/40 ",
    "group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:scale-100",
);

/// The stroke is one dash as long as the path: sliding it into place draws
/// the check, and it leaves faster than it came.
const CHECK_STROKE: &str = concat!(
    "opacity-0 transition-[stroke-dashoffset,opacity] duration-150 ease-(--ease-out-strong) [stroke-dasharray:1] [stroke-dashoffset:1] ",
    "group-data-completed/timeline-item:opacity-100 group-data-completed/timeline-item:delay-100 group-data-completed/timeline-item:duration-300 group-data-completed/timeline-item:[stroke-dashoffset:0]",
);

fn circle_classes() -> String {
    format!("{MARKER} {CIRCLE_LOOK}")
}

#[component]
fn DrawnCheck() -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 12 12",
            "aria-hidden": "true",
            class: "size-3.5",
            path {
                "d": "M2.75 6.25 5 8.5l4.25-4.75",
                "pathLength": "1",
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "1.75",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                class: CHECK_STROKE,
            }
        }
    }
}

fn progress_label_of(done_count: u32) -> String {
    format!("{done_count} of {STEP_COUNT} steps done")
}

fn action_label_of(is_complete: bool) -> &'static str {
    if is_complete {
        return "Start over";
    }
    "Mark next step done"
}

fn onboarding_step_of(
    onboarding_step: &'static OnboardingStep,
    step: u32,
    done_count: u32,
) -> Element {
    let state = step_state_of(step, done_count);
    let current = current_step_of(state);
    let day_label = day_label_of(onboarding_step.day);
    rsx! {
        TimelineItem {
            key: "{onboarding_step.title}",
            step,
            role: "listitem",
            aria_current: current,
            class: MARKER_ROW,
            TimelineHeader {
                TimelineIndicator { class: circle_classes(), DrawnCheck {} }
                TimelineSeparator { class: MARKER_RAIL }
                TimelineDate { "datetime": onboarding_step.day, class: "mt-1", "{day_label}" }
                TimelineTitle {
                    "{onboarding_step.title}"
                    StepStateNote { state }
                }
            }
            TimelineContent { "{onboarding_step.detail}" }
        }
    }
}

/// An onboarding checklist on a timeline: the button marks the next step
/// done, drawing its check, and the count and the button's label roll.
#[component]
pub fn Timeline05() -> Element {
    let mut done_count = use_signal(|| DONE_AT_START);
    let mut notice = use_signal(String::new);
    let count = done_count();
    let is_complete = count == STEP_COUNT;
    let progress_label = progress_label_of(count);
    let action_label = action_label_of(is_complete);
    let done_value = f64::from(count);
    let advance = move |_: MouseEvent| {
        if is_complete {
            done_count.set(0);
            notice.set("Checklist cleared".to_string());
            return;
        }
        let index = count as usize;
        let finished = &FIRST_WEEK[index];
        let next_count = count + 1;
        let next_progress = progress_label_of(next_count);
        done_count.set(next_count);
        notice.set(format!("{} done. {next_progress}", finished.title));
    };
    rsx! {
        div { class: "relative flex w-full max-w-md flex-col gap-4",
            Timeline {
                value: count,
                role: "list",
                aria_label: "Your first week at Mossline",
                class: "[--marker:1.5rem]",
                for (onboarding_step, step) in FIRST_WEEK.iter().zip(1u32..) {
                    {onboarding_step_of(onboarding_step, step, count)}
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-x-3 gap-y-2",
                p { class: "text-muted-foreground text-xs tabular-nums",
                    WordRoll { text: progress_label, value: done_value }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: advance,
                    WordRoll { text: action_label }
                }
            }
            LiveRegion { message: notice() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

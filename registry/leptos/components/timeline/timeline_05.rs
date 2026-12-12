use leptos::ev;
use leptos::prelude::*;

use super::parts::dates::day_label_of;
use super::parts::markers::{MARKER, MARKER_RAIL, MARKER_ROW};
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::timeline::{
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
fn DrawnCheck() -> impl IntoView {
    view! {
        <svg viewBox="0 0 12 12" aria-hidden="true" class="size-3.5">
            <path
                d="M2.75 6.25 5 8.5l4.25-4.75"
                pathLength="1"
                fill="none"
                stroke="currentColor"
                stroke-width="1.75"
                stroke-linecap="round"
                stroke-linejoin="round"
                class=CHECK_STROKE
            />
        </svg>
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
    done_count: RwSignal<u32>,
) -> impl IntoView + use<> {
    let state = Signal::derive(move || step_state_of(step, done_count.get()));
    let current = move || current_step_of(state.get());
    let day = onboarding_step.day;
    let day_label = day_label_of(day);
    let title = onboarding_step.title;
    let detail = onboarding_step.detail;
    view! {
        <TimelineItem
            step=step
            attr:role="listitem"
            attr:aria-current=current
            class=MARKER_ROW
        >
            <TimelineHeader>
                <TimelineIndicator class=circle_classes()>
                    <DrawnCheck />
                </TimelineIndicator>
                <TimelineSeparator class=MARKER_RAIL />
                <TimelineDate attr:datetime=day class="mt-1">
                    {day_label}
                </TimelineDate>
                <TimelineTitle>
                    {title}
                    <StepStateNote state=state />
                </TimelineTitle>
            </TimelineHeader>
            <TimelineContent>{detail}</TimelineContent>
        </TimelineItem>
    }
}

/// An onboarding checklist on a timeline: the button marks the next step
/// done, drawing its check, and the count and the button's label roll.
#[component]
pub fn Timeline05() -> impl IntoView {
    let done_count = RwSignal::new(DONE_AT_START);
    let notice = RwSignal::new(String::new());
    let is_complete = Signal::derive(move || done_count.get() == STEP_COUNT);
    let progress_label = Signal::derive(move || progress_label_of(done_count.get()));
    let action_label = Signal::derive(move || action_label_of(is_complete.get()).to_string());
    let done_value = Signal::derive(move || f64::from(done_count.get()));
    let timeline_value = Signal::derive(move || done_count.get());
    let advance = move |_: ev::MouseEvent| {
        if is_complete.get_untracked() {
            done_count.set(0);
            notice.set("Checklist cleared".to_string());
            return;
        }
        let count = done_count.get_untracked();
        let index = count as usize;
        let finished = &FIRST_WEEK[index];
        let next_count = count + 1;
        let next_progress = progress_label_of(next_count);
        done_count.set(next_count);
        notice.set(format!("{} done. {next_progress}", finished.title));
    };
    let onboarding_steps = move || {
        let onboarding_steps = FIRST_WEEK.iter().zip(1u32..);
        let onboarding_steps = onboarding_steps
            .map(|(onboarding_step, step)| onboarding_step_of(onboarding_step, step, done_count));
        onboarding_steps.collect_view()
    };
    view! {
        <div class="relative flex w-full max-w-md flex-col gap-4">
            <Timeline
                value=timeline_value
                attr:role="list"
                attr:aria-label="Your first week at Mossline"
                class="[--marker:1.5rem]"
            >
                {onboarding_steps}
            </Timeline>
            <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
                <p class="text-muted-foreground text-xs tabular-nums">
                    <WordRoll text=progress_label value=done_value />
                </p>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=advance
                >
                    <WordRoll text=action_label />
                </Button>
            </div>
            <LiveRegion message=notice />
        </div>
    }
}

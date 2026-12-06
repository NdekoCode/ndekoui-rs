use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{HourglassIcon, LoaderIcon, MinusIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};

use super::data::{PLAN_STEPS, TILES};
use super::session::PlanStatus;
use super::tile::Tile;

fn status_word_entry_of(plan_status: PlanStatus) -> &'static str {
    match plan_status {
        PlanStatus::Upcoming => "Upcoming",
        PlanStatus::Running => "Running",
        PlanStatus::Waiting => "Waiting for you",
        PlanStatus::Done => "Done",
        PlanStatus::Skipped => "Skipped",
    }
}

fn lifted_of(status: PlanStatus) -> Option<&'static str> {
    let is_active = status == PlanStatus::Running || status == PlanStatus::Waiting;
    if is_active {
        return Some("bg-card shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.06]");
    }
    None
}

fn muted_of(status: PlanStatus) -> Option<&'static str> {
    let is_quiet = status == PlanStatus::Upcoming || status == PlanStatus::Skipped;
    if is_quiet {
        return Some("text-muted-foreground");
    }
    None
}

fn plan_status_text(plan_status: PlanStatus) -> &'static str {
    match plan_status {
        PlanStatus::Upcoming => "upcoming",
        PlanStatus::Running => "running",
        PlanStatus::Waiting => "waiting",
        PlanStatus::Done => "done",
        PlanStatus::Skipped => "skipped",
    }
}

fn title_of(
    (index, title): (i32, &'static str),
    steps: Signal<Vec<PlanStatus>>,
) -> impl IntoView + use<> {
    let status = move || steps.get()[usize::try_from(index).unwrap_or_default()];
    let swap_key = Signal::derive(move || plan_status_text(status()).to_string());
    let status_2 = Signal::derive(status);
    view! {
        <li
            class=move || cn(&["flex h-8 items-center gap-2.5 rounded-lg px-2 text-[13px] transition-[background-color,box-shadow] duration-200", lifted_of(status()).unwrap_or_default()])
        >
            <span class="flex size-[18px] shrink-0 items-center justify-center">
                <Swap swap_key=swap_key>
                    <StepGlyph status=status_2 />
                </Swap>
            </span>
            <span
                class=move || cn(&["min-w-0 flex-1 truncate transition-colors duration-200", muted_of(status()).unwrap_or_default()])
            >
                <span class="sr-only">{move || status_word_entry_of(status())} ": "</span>
                {title}
            </span>
        </li>
    }
}

#[component]
fn StepGlyph(status: Signal<PlanStatus>) -> impl IntoView {
    move || {
        if status.get() == PlanStatus::Done {
            return view! { <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw /> }.into_any();
        }
        if status.get() == PlanStatus::Running {
            return view! { <LoaderIcon class="text-muted-foreground size-4 animate-spin" /> }
                .into_any();
        }
        if status.get() == PlanStatus::Waiting {
            return view! { <HourglassIcon class="text-warning-foreground size-4" /> }.into_any();
        }
        if status.get() == PlanStatus::Skipped {
            return view! { <MinusIcon class="text-muted-foreground size-4" /> }.into_any();
        }
        view! { <span class="hairline-ring ring-foreground/25 size-3.5 rounded-full" /> }.into_any()
    }
}

#[component]
pub fn PlanTile(steps: Signal<Vec<PlanStatus>>, done_count: Signal<i32>) -> impl IntoView {
    let plan_steps = (0..)
        .zip(PLAN_STEPS.iter().copied())
        .map(|entry| title_of(entry, steps));
    let plan_steps = plan_steps.collect_view();
    let copy = &TILES.plan;
    let done_count_value = Signal::derive(move || f64::from(done_count.get()));
    let text = PLAN_STEPS.len();
    view! {
        <Tile copy=copy>
            <div class="flex flex-col gap-2">
                <p
                    class="text-muted-foreground flex items-baseline gap-1 px-2 text-xs tabular-nums"
                >
                    <MotionNumber value=done_count_value />
                    <span>"of " {text} " done"</span>
                </p>
                <ol aria-label="Plan" class="flex flex-col gap-0.5">{plan_steps}</ol>
            </div>
        </Tile>
    }
}

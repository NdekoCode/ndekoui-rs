use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CircleXIcon;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{CallStatus, Timespan, elapsed_of, format_duration};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{PLAN, StepId, plan_seed_of};
use super::session::{PlanRun, Stage, StepStatus};

const SEGMENT: &str = "h-1 min-w-0 flex-1 rounded-full transition-colors duration-300";

fn titles() -> Vec<String> {
    let titles = PLAN.iter().map(|seed| seed.title.to_string());
    titles.collect()
}

fn segment_tone_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "bg-foreground/10",
        StepStatus::Running => "bg-primary/45 animate-pulse",
        StepStatus::Waiting => "bg-warning",
        StepStatus::Done => "bg-primary",
        StepStatus::Skipped => "bg-foreground/10",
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

fn status_in(plan: &[PlanRun], id: StepId) -> StepStatus {
    let run = plan.iter().find(|run| run.id == id);
    let status = run.map(|run| run.status);
    status.unwrap_or(StepStatus::Upcoming)
}

/// One segment of the run's bar, which keeps its element as its step moves
/// on, so its colour fades from one status to the next.
#[component]
fn Segment(id: StepId, plan: Signal<Vec<PlanRun>>) -> impl IntoView {
    let status = Signal::derive(move || plan.with(|plan| status_in(plan, id)));
    let class = move || cn(&[SEGMENT, segment_tone_of(status.get())]);
    let title = plan_seed_of(id).title;
    view! {
        <li class=class>
            <span class="sr-only">
                {title} ", " {move || step_word_of(status.get())}
            </span>
        </li>
    }
}

/// The run in one line under the thought: the step it is on, how long it
/// has worked, and a bar with one segment per step.
#[component]
pub fn WorkLine(
    #[prop(into)] plan: Signal<Vec<PlanRun>>,
    #[prop(into)] stage: Signal<Stage>,
    #[prop(into)] started_at: Signal<Option<f64>>,
    #[prop(into)] ended_at: Signal<Option<f64>>,
    /// False while the details are already on screen.
    #[prop(into)]
    can_show_details: Signal<bool>,
    on_show_details: Callback<()>,
) -> impl IntoView {
    let span = Signal::derive(move || Timespan {
        started_at: started_at.get(),
        ended_at: ended_at.get(),
    });
    let title = Signal::derive(move || {
        let end = ended_at.get().unwrap_or(0.0);
        let elapsed = elapsed_of(span.get(), end);
        let duration = format_duration(elapsed);
        plan.with(|plan| title_of(plan, stage.get(), &duration))
    });
    let is_halted = Signal::derive(move || is_halted_in(stage.get()));
    let mark = Signal::derive(move || mark_of(stage.get()));
    let step_ids = move || plan.with(|plan| plan.iter().map(|run| run.id).collect::<Vec<_>>());
    view! {
        <div class="flex flex-col gap-2 px-1">
            <div class="flex h-7 items-center gap-2 text-[13px]">
                <Show
                    when=move || is_halted.get()
                    fallback=move || view! { <CallStatusMark status=mark /> }
                >
                    <CircleXIcon class="text-muted-foreground size-4 shrink-0" />
                </Show>
                <span class="min-w-0 truncate font-medium">
                    <WordRoll text=title labels=titles() />
                </span>
                <Show when=move || is_clock_running(stage.get())>
                    <LiveDuration
                        item=span
                        is_running=true
                        class="text-muted-foreground w-10 shrink-0 text-xs"
                    />
                </Show>
                <Show when=move || stage.get() == Stage::Asking>
                    <span class="text-warning-foreground shrink-0 text-xs">"Waiting on you"</span>
                </Show>
                <Show when=move || can_show_details.get()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_| on_show_details.run(())
                        class="text-muted-foreground ms-auto h-6 shrink-0 px-2"
                    >
                        "Run details"
                    </Button>
                </Show>
            </div>
            <ol aria-label="Steps of the run" class="flex gap-1">
                <For each=step_ids key=|id| id.key() let:id>
                    <Segment id=id plan=plan />
                </For>
            </ol>
        </div>
    }
}

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleCheckIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::agent_run::{
    CallStatus, PlanStep, StepStatus, ToolCall, series_color_of,
};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::wash::Wash;

use super::data::{AGENT_SEED, AGENT_SERIES, ModelId, model_of};
use super::run::{Run, RunTask, calls_of, is_run_done, plan_of, result_of, run_times_of, tasks_of};

const DURATION: &str = "text-muted-foreground w-12 shrink-0 text-end text-xs";

const LAND: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

/// motion's default `easeOut`, which the quick exit takes.
const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT);

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

/// The result settles from a slightly larger size.
const LANDING: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(1.04),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: HIDDEN,
    transition: LAND,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

/// Reduced motion keeps the fade.
const FADING_IN: PresenceMotion = PresenceMotion {
    initial: HIDDEN,
    animate: SHOWN,
    exit: HIDDEN,
    transition: LAND,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn landing_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADING_IN;
    }
    LANDING
}

fn run_word_of(is_done: bool) -> &'static str {
    if is_done {
        return "Done";
    }
    "Running"
}

const fn step_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "Upcoming",
        StepStatus::Running => "Running",
        StepStatus::Done => "Done",
        StepStatus::Failed => "Failed",
        StepStatus::Skipped => "Skipped",
    }
}

fn step_ink_of(status: StepStatus) -> &'static str {
    if status == StepStatus::Upcoming {
        return "text-muted-foreground";
    }
    "text-foreground"
}

fn glyph_view_of(status: StepStatus, starts_at_rest: bool) -> AnyView {
    if status == StepStatus::Done {
        let check = view! {
            <DrawnCheck
                tone=DrawnCheckTone::Success
                entrance=DrawnCheckEntrance::Draw
                pace=DrawnCheckPace::Calm
                starts_at_rest=starts_at_rest
            />
        };
        return check.into_any();
    }
    if status == StepStatus::Running {
        let loader = view! { <LoaderIcon class="text-primary-ink size-4 animate-spin" /> };
        return loader.into_any();
    }
    let ring =
        view! { <span class="hairline-ring ring-foreground/25 size-3.5 rounded-full"></span> };
    ring.into_any()
}

/// A step of the plan. Its mark swaps as it runs; a step done when the row
/// first draws shows its check at once.
#[component]
fn PlanRow(step: Signal<PlanStep>) -> impl IntoView {
    // Effects run after mount, and never on the server.
    let has_rendered = StoredValue::new(false);
    Effect::new(move |_| has_rendered.set_value(true));
    let status = Memo::new(move |_| step.with(|step| step.status));
    let swap_key = Signal::derive(move || {
        let current = status.get();
        let name = current.name();
        name.to_string()
    });
    let glyph = move || {
        let starts_at_rest = !has_rendered.get_value();
        glyph_view_of(status.get(), starts_at_rest)
    };
    let title_class = move || {
        let ink = step_ink_of(status.get());
        cn(&[
            "min-w-0 flex-1 truncate transition-colors duration-200",
            ink,
        ])
    };
    let word = move || step_word_of(status.get());
    let title = move || step.with(|step| step.title.clone());
    view! {
        <li class="flex h-7 items-center gap-2.5 text-[13px]">
            <span class="flex size-[18px] shrink-0 items-center justify-center">
                <Swap swap_key=swap_key>{glyph}</Swap>
            </span>
            <span class=title_class>
                <span class="sr-only">{word}": "</span>
                {title}
            </span>
        </li>
    }
}

/// What the call found unfolds under it once it is done. The time sits in
/// a box of its own width.
#[component]
fn CallRow(call: Signal<ToolCall>, task: RunTask) -> impl IntoView {
    let status = Memo::new(move |_| call.with(|call| call.status));
    let is_running = Signal::derive(move || status.get() == CallStatus::Running);
    let is_done = Signal::derive(move || status.get() == CallStatus::Done);
    let has_started = Memo::new(move |_| call.with(|call| call.started_at.is_some()));
    let item = Signal::derive(move || call.with(ToolCall::timespan));
    let label = move || call.with(|call| call.label.clone());
    view! {
        <li class="flex items-start gap-2.5">
            <BrandTile brand=task.tool.brand size=BrandTileSize::Lg />
            <div class="flex min-w-0 flex-1 flex-col">
                <p class="py-1 text-[13px] leading-5 text-pretty">{label}</p>
                <Fold open=is_done>
                    <p class="text-muted-foreground pb-0.5 text-xs text-pretty">
                        {task.task.finding}
                    </p>
                </Fold>
            </div>
            <span class="flex h-7 shrink-0 items-center gap-2">
                <span class=DURATION>
                    <Show when=move || has_started.get()>
                        <LiveDuration item=item is_running=is_running />
                    </Show>
                </span>
                <CallStatusMark status=status />
            </span>
        </li>
    }
}

/// What the run hands back, landing under the tray once the run is over.
#[component]
fn ResultCard(
    run: Signal<Run>,
    #[prop(into)] is_done: Signal<bool>,
    on_run_again: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || landing_of(should_reduce_motion.get()));
    let card = use_presence(is_done, motion);
    let result = move || run.with(result_of);
    let run_again = move |_: ev::MouseEvent| on_run_again.run(());
    view! {
        <Show when=move || card.is_mounted()>
            <section
                aria-label="Result of the first run"
                class="bg-success/10 flex flex-col gap-2 rounded-lg p-3.5"
                style=move || card.style()
                node_ref=card.node()
            >
                <div class="flex items-center gap-2">
                    <CircleCheckIcon class="text-success-foreground size-4 shrink-0" />
                    <h3 class="min-w-0 flex-1 truncate text-[13px] font-medium">
                        "First job done"
                    </h3>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        attr:data-run-again="true"
                        on_click=run_again
                        class="-my-1 -me-1.5"
                    >
                        <RotateCcwIcon />
                        "Run again"
                    </Button>
                </div>
                <p class="text-[13px] leading-relaxed text-pretty">{result}</p>
            </section>
        </Show>
    }
}

fn step_at(plan: &[PlanStep], index: usize) -> PlanStep {
    let step = plan.get(index);
    step.cloned().unwrap_or_default()
}

fn call_at(calls: &[ToolCall], index: usize) -> ToolCall {
    let call = calls.get(index);
    call.cloned().unwrap_or_default()
}

/// The first job of the agent as it happens: the plan ticks, two tools are
/// called and the result lands under them. The tray wears the ink of a run
/// in progress while it lasts.
#[component]
pub fn FirstRun(
    run: Signal<Run>,
    agent_name: Signal<String>,
    model: Signal<ModelId>,
    on_run_again: Callback<()>,
) -> impl IntoView {
    let is_done = Memo::new(move |_| run.with(is_run_done));
    let is_running = Signal::derive(move || !is_done.get());
    let plan = Memo::new(move |_| run.with(plan_of));
    let calls = Memo::new(move |_| run.with(calls_of));
    let call_count = Memo::new(move |_| calls.with(Vec::len));
    let times = Signal::derive(move || run.with(run_times_of));
    let run_word = Signal::derive(move || {
        let word = run_word_of(is_done.get());
        word.to_string()
    });
    let name = move || {
        agent_name.with(|name| {
            let trimmed = name.trim();
            trimmed.to_string()
        })
    };
    let picked_brand = Signal::derive(move || {
        let picked = model_of(model.get());
        picked.brand
    });
    let picked_name = move || {
        let picked = model_of(model.get());
        picked.name
    };
    let plan_rows = move || {
        let count = plan.with_untracked(Vec::len);
        let mut rows = Vec::new();
        for index in 0..count {
            let step = Signal::derive(move || plan.with(|plan| step_at(plan, index)));
            rows.push(view! { <PlanRow step=step /> });
        }
        rows
    };
    let call_rows = move || {
        let count = call_count.get();
        let tasks = run.with_untracked(|run| tasks_of(&run.tools));
        let mut rows = Vec::new();
        for index in 0..count {
            let task = tasks.get(index);
            let Some(&task) = task else {
                continue;
            };
            let call = Signal::derive(move || calls.with(|calls| call_at(calls, index)));
            rows.push(view! { <CallRow call=call task=task /> });
        }
        rows
    };
    view! {
        <div class="flex flex-col gap-3">
            <div class="bg-foreground/[0.04] relative isolate flex flex-col gap-3 rounded-lg p-3">
                <Wash color="var(--info)" is_shown=is_running />
                <div class="flex items-center gap-2.5">
                    <MeshTile
                        seed=AGENT_SEED
                        color=series_color_of(AGENT_SERIES)
                        size=MeshTileSize::Lg
                    />
                    <div class="flex min-w-0 flex-1 flex-col">
                        <p class="truncate text-[13px] font-medium">{name}</p>
                        <p class="text-muted-foreground flex min-w-0 items-center gap-1.5 text-xs">
                            <BrandTile brand=picked_brand size=BrandTileSize::Sm />
                            <span class="truncate">{picked_name}</span>
                        </p>
                    </div>
                    <div class="flex shrink-0 flex-col items-end text-xs">
                        <Swap swap_key=run_word class="font-medium">
                            {move || run_word.get()}
                        </Swap>
                        <LiveDuration
                            item=times
                            is_running=is_running
                            class="text-muted-foreground w-12 text-end"
                        />
                    </div>
                </div>
                <ol aria-label="Plan" class="flex flex-col">
                    {plan_rows}
                </ol>
                <ul aria-label="Tool calls" class="flex flex-col gap-2">
                    {call_rows}
                </ul>
            </div>
            <ResultCard run=run is_done=is_done on_run_again=on_run_again />
        </div>
    }
}

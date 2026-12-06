use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronRightIcon;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::checkbox::Checkbox;

use super::parts::motion_parts::{RollingCount, height_presence_of};
use super::parts::subtask_parts::StrikeTitle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Step {
    id: &'static str,
    title: &'static str,
    is_done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Phase {
    id: &'static str,
    title: &'static str,
    steps: Vec<Step>,
}

const TOGGLE: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "size-3.5 transition-transform duration-200 ease-(--ease-out-strong)";

const KEYCAP: &str = "keycap-3d text-muted-foreground inline-flex h-5 shrink-0 items-center rounded-[5px] px-1.5 text-[11px] font-medium tabular-nums";

const STEP_LABEL: &str =
    "hover:bg-foreground/[0.03] flex h-8 cursor-pointer items-center gap-3 rounded-lg ps-9 pe-2";

fn step_of(id: &'static str, title: &'static str, is_done: bool) -> Step {
    Step { id, title, is_done }
}

fn first_phases() -> Vec<Phase> {
    vec![
        Phase {
            id: "design",
            title: "Design the export",
            steps: vec![
                step_of("d1", "Pick the columns finance needs", true),
                step_of("d2", "Agree on the file name pattern", true),
            ],
        },
        Phase {
            id: "build",
            title: "Build the export",
            steps: vec![
                step_of("b1", "CSV writer with escaped fields", true),
                step_of("b2", "Totals row at the end", false),
                step_of("b3", "Dates in the account time zone", false),
            ],
        },
        Phase {
            id: "ship",
            title: "Ship it",
            steps: vec![
                step_of("s1", "Download button on the invoices page", false),
                step_of("s2", "Note in the changelog", false),
            ],
        },
    ]
}

fn done_count_of(steps: &[Step]) -> usize {
    steps.iter().filter(|step| step.is_done).count()
}

fn stepped(step: &Step, step_id: &str, is_done: bool) -> Step {
    if step.id != step_id {
        return *step;
    }
    Step { is_done, ..*step }
}

fn with_step(phase: &Phase, step_id: &str, is_done: bool) -> Phase {
    let steps = phase
        .steps
        .iter()
        .map(|step| stepped(step, step_id, is_done));
    Phase {
        steps: steps.collect(),
        ..phase.clone()
    }
}

fn with_all_steps(phase: &Phase, is_done: bool) -> Phase {
    let steps = phase.steps.iter().map(|step| Step { is_done, ..*step });
    Phase {
        steps: steps.collect(),
        ..phase.clone()
    }
}

fn replaced(phases: &[Phase], next: &Phase) -> Vec<Phase> {
    let all = phases.iter().map(|phase| {
        if phase.id != next.id {
            return phase.clone();
        }
        next.clone()
    });
    all.collect()
}

fn all_steps_of(phases: &[Phase]) -> Vec<Step> {
    let steps = phases.iter().flat_map(|phase| phase.steps.iter().copied());
    steps.collect()
}

fn is_partly_done_of(done_count: usize, total: usize) -> bool {
    let has_some_done = done_count > 0;
    let is_all_done = done_count == total;
    has_some_done && !is_all_done
}

fn chevron_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[CHEVRON, "rotate-90"]);
    }
    cn(&[CHEVRON])
}

fn open_label_of(title: &str) -> String {
    format!("Show the steps of {title}")
}

fn phase_in(phases: &[Phase], phase_id: &str) -> Option<Phase> {
    let mut candidates = phases.iter();
    let found = candidates.find(|phase| phase.id == phase_id);
    found.cloned()
}

fn step_done_in(phase: &Phase, step_id: &str) -> bool {
    let mut candidates = phase.steps.iter();
    let found = candidates.find(|step| step.id == step_id);
    found.is_some_and(|step| step.is_done)
}

#[component]
fn StepRow(
    step: Step,
    #[prop(into)] phase: Signal<Phase>,
    on_change: Callback<(String, bool)>,
) -> impl IntoView {
    let is_done = Signal::derive(move || phase.with(|shown| step_done_in(shown, step.id)));
    let change = move |next: bool| on_change.run((step.id.to_string(), next));
    view! {
        <li>
            <label class=STEP_LABEL>
                <Checkbox checked=is_done on_checked_change=change />
                <StrikeTitle title=step.title.to_string() is_done=is_done />
            </label>
        </li>
    }
}

#[component]
fn PhaseBlock(
    phase: Phase,
    #[prop(into)] phases: Signal<Vec<Phase>>,
    on_change: Callback<Phase>,
) -> impl IntoView {
    let first = phase.clone();
    // A row keeps its first phase: read it anew from the list.
    let current = Memo::new(move |_| {
        let found = phases.with(|all| phase_in(all, first.id));
        found.unwrap_or_else(|| first.clone())
    });
    let is_open = RwSignal::new(true);
    let steps_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let steps = use_presence(is_open, motion);
    let done_count = Signal::derive(move || current.with(|shown| done_count_of(&shown.steps)));
    let total = Signal::derive(move || current.with(|shown| shown.steps.len()));
    let is_all_done = Signal::derive(move || done_count.get() == total.get());
    let is_partly_done = Signal::derive(move || is_partly_done_of(done_count.get(), total.get()));
    let chevron_class = Signal::derive(move || chevron_class_of(is_open.get()));
    let expanded = move || is_open.get().to_string();
    let first_steps = StoredValue::new(phase.steps.clone());
    let toggle_open = move |_| is_open.update(|open| *open = !*open);
    let change_all = move |is_done: bool| {
        let next = current.with_untracked(|shown| with_all_steps(shown, is_done));
        on_change.run(next);
    };
    let change_step = Callback::new(move |(step_id, is_done): (String, bool)| {
        let next = current.with_untracked(|shown| with_step(shown, &step_id, is_done));
        on_change.run(next);
    });
    view! {
        <li>
            <div class="flex h-9 items-center gap-1 rounded-lg pe-2">
                <button
                    type="button"
                    aria-expanded=expanded
                    aria-controls=steps_id.clone()
                    aria-label=open_label_of(phase.title)
                    on:click=toggle_open
                    class=TOGGLE
                >
                    <ChevronRightIcon class=chevron_class />
                </button>
                <label class="flex min-w-0 flex-1 cursor-pointer items-center gap-3 self-stretch">
                    <Checkbox
                        checked=is_all_done
                        indeterminate=is_partly_done
                        on_checked_change=change_all
                    />
                    <StrikeTitle title=phase.title.to_string() is_done=is_all_done class="font-medium" />
                </label>
                <span class=KEYCAP>
                    <RollingCount value=done_count />
                    "/"
                    {move || total.get()}
                </span>
            </div>
            <div id=steps_id>
                <Show when=move || steps.is_mounted()>
                    <ul class="overflow-hidden" style=move || steps.style() node_ref=steps.node()>
                        <For each=move || first_steps.get_value() key=|step| step.id let:step>
                            <StepRow step=step phase=current on_change=change_step />
                        </For>
                    </ul>
                </Show>
            </div>
        </li>
    }
}

/// Sub-tasks in phases: a phase opens to its steps, and its own box checks
/// them all at once, half checked while only some are done.
#[component]
pub fn Subtask05() -> impl IntoView {
    let phases = RwSignal::new(first_phases());
    let all_steps = Memo::new(move |_| phases.with(|all| all_steps_of(all)));
    let done_count = Signal::derive(move || all_steps.with(|steps| done_count_of(steps)));
    let step_count = move || all_steps.with(Vec::len);
    let change_phase = Callback::new(move |next: Phase| {
        phases.update(|current| *current = replaced(current, &next));
    });
    view! {
        <section aria-label="Nested sub-tasks" class="w-full max-w-md">
            <header class="flex items-baseline justify-between gap-3 px-2">
                <h3 class="text-sm font-medium">"Sub-tasks"</h3>
                <p class="text-muted-foreground text-xs">
                    <RollingCount value=done_count />
                    " of "
                    {step_count}
                    " steps done"
                </p>
            </header>
            <ul class="mt-2 flex flex-col gap-1">
                <For each=move || phases.get() key=|phase| phase.id let:phase>
                    <PhaseBlock phase=phase phases=phases on_change=change_phase />
                </For>
            </ul>
        </section>
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronRightIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::checkbox::Checkbox;

use self::parts::motion_parts::{RollingCount, height_presence_of};
use self::parts::subtask_parts::StrikeTitle;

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

#[component]
fn StepRow(step: Step, on_change: EventHandler<bool>) -> Element {
    rsx! {
        li {
            label { class: STEP_LABEL,
                Checkbox {
                    checked: step.is_done,
                    on_checked_change: move |is_done: bool| on_change.call(is_done),
                }
                StrikeTitle { title: step.title, is_done: step.is_done }
            }
        }
    }
}

#[component]
fn PhaseBlock(phase: Phase, on_change: EventHandler<Phase>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut is_open = use_signal(|| true);
    let steps_id = use_id();
    let open = is_open();
    let motion = height_presence_of(should_reduce_motion());
    let steps = use_presence(open, motion);
    let done_count = done_count_of(&phase.steps);
    let total = phase.steps.len();
    let is_all_done = done_count == total;
    let is_partly_done = is_partly_done_of(done_count, total);
    let all_changed = phase.clone();
    rsx! {
        li {
            div { class: "flex h-9 items-center gap-1 rounded-lg pe-2",
                button {
                    r#type: "button",
                    aria_expanded: open.to_string(),
                    aria_controls: "{steps_id}",
                    aria_label: open_label_of(phase.title),
                    onclick: move |_| is_open.set(!open),
                    class: TOGGLE,
                    ChevronRightIcon { class: chevron_class_of(open) }
                }
                label { class: "flex min-w-0 flex-1 cursor-pointer items-center gap-3 self-stretch",
                    Checkbox {
                        checked: is_all_done,
                        indeterminate: is_partly_done,
                        on_checked_change: move |is_done: bool| {
                            let next = with_all_steps(&all_changed, is_done);
                            on_change.call(next);
                        },
                    }
                    StrikeTitle {
                        title: phase.title,
                        is_done: is_all_done,
                        class: "font-medium",
                    }
                }
                span { class: KEYCAP,
                    RollingCount { value: done_count }
                    "/{total}"
                }
            }
            div { id: "{steps_id}",
                if steps.is_mounted() {
                    ul {
                        class: "overflow-hidden",
                        style: steps.style(),
                        "data-ndekoui-presence": steps.mark(),
                        onmounted: move |event| steps.on_mounted(event),
                        for step in phase.steps.clone() {
                            StepRow {
                                key: "{step.id}",
                                step,
                                on_change: {
                                    let changed = phase.clone();
                                    move |is_done: bool| {
                                        let next = with_step(&changed, step.id, is_done);
                                        on_change.call(next);
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Sub-tasks in phases: a phase opens to its steps, and its own box checks
/// them all at once, half checked while only some are done.
#[component]
pub fn Subtask05() -> Element {
    let mut phases = use_signal(first_phases);
    let shown = phases();
    let all_steps = all_steps_of(&shown);
    let done_count = done_count_of(&all_steps);
    let step_count = all_steps.len();
    rsx! {
        section { aria_label: "Nested sub-tasks", class: "w-full max-w-md",
            header { class: "flex items-baseline justify-between gap-3 px-2",
                h3 { class: "text-sm font-medium", "Sub-tasks" }
                p { class: "text-muted-foreground text-xs",
                    RollingCount { value: done_count }
                    " of {step_count} steps done"
                }
            }
            ul { class: "mt-2 flex flex-col gap-1",
                for phase in shown {
                    PhaseBlock {
                        key: "{phase.id}",
                        phase,
                        on_change: move |next: Phase| {
                            let replaced_phases = replaced(&phases.peek(), &next);
                            phases.set(replaced_phases);
                        },
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

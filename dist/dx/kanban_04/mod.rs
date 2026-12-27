use dioxus::prelude::*;
use ndekoui_dioxus::icons::CalendarIcon;

use crate::components::kanban_04::parts::board::{KanbanBoard, KanbanZone, LANE, LANES};
use crate::components::kanban_04::parts::lane_head::LaneHead;
use crate::components::kanban_04::parts::moves::{Zone, cards_in, sent_to, zone_holding};
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::sheet::{
    Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle,
};
use crate::components::textarea::Textarea;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const STEP: &str = "hover:bg-foreground/[0.04] flex min-h-9 cursor-pointer items-center gap-2.5 rounded-md px-2 text-[13px] transition-colors duration-150";

const STEP_DONE: &str = "text-muted-foreground line-through";

#[derive(Clone, Debug, PartialEq)]
struct Step {
    text: &'static str,
    is_done: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Task {
    id: &'static str,
    title: &'static str,
    who: &'static str,
    due: &'static str,
    steps: Vec<Step>,
    note: String,
}

const STAGES: [(&str, &str, &str); 3] = [
    ("plan", "To plan", "var(--series-3)"),
    ("doing", "Under way", "var(--series-1)"),
    ("done", "Done", "var(--series-2)"),
];

fn task(
    id: &'static str,
    title: &'static str,
    who: &'static str,
    due: &'static str,
    done: &[&'static str],
    open: &[&'static str],
) -> Task {
    let done = done.iter().copied().map(|text| Step {
        text,
        is_done: true,
    });
    let open = open.iter().copied().map(|text| Step {
        text,
        is_done: false,
    });
    Task {
        id,
        title,
        who,
        due,
        steps: done.chain(open).collect(),
        note: String::new(),
    }
}

fn first_tasks() -> Vec<Task> {
    vec![
        task(
            "open-1",
            "Kiln demonstration",
            "Nora Beck",
            "12 May",
            &["Book the small kiln", "Ask Jon to help"],
            &["Glaze six test bowls"],
        ),
        task(
            "open-2",
            "Signs for the street",
            "Theo Marsh",
            "9 May",
            &["Measure the gate"],
            &["Draw the arrow sign", "Print two copies"],
        ),
        task(
            "open-3",
            "Clay table for children",
            "Lou Ferrand",
            "12 May",
            &[],
            &["Order 20 kg of clay", "Find low chairs", "Cover the floor"],
        ),
        task(
            "open-4",
            "Tea and cake",
            "Nora Beck",
            "11 May",
            &["Ask the bakery", "Count the cups"],
            &[],
        ),
    ]
}

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("plan", &["open-3"]),
        Zone::new("doing", &["open-1", "open-2"]),
        Zone::new("done", &["open-4"]),
    ]
}

fn title_of(tasks: &[Task], id: &str) -> String {
    let found = tasks.iter().find(|task| task.id == id);
    found.map(|task| task.title.to_string()).unwrap_or_default()
}

fn stage_label_of(id: &str) -> String {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1.to_string()).unwrap_or_default()
}

fn is_done_zone(zones: &[Zone], id: &str) -> bool {
    let index = zone_holding(zones, id);
    index.is_some_and(|index| zones[index].id == "done")
}

fn done_count_of(task: &Task) -> usize {
    task.steps.iter().filter(|step| step.is_done).count()
}

fn steps_text_of(task: &Task) -> String {
    let done = done_count_of(task);
    let whole = task.steps.len();
    format!("{done} of {whole} steps")
}

fn bar_style_of(task: &Task) -> String {
    let done = done_count_of(task) as f64;
    let whole = task.steps.len().max(1) as f64;
    let share = done / whole;
    format!("transform:scaleX({share})")
}

fn step_tone_of(is_done: bool) -> &'static str {
    if is_done {
        return STEP_DONE;
    }
    ""
}

fn toggled(tasks: &mut [Task], id: &str, index: usize) {
    let Some(task) = tasks.iter_mut().find(|task| task.id == id) else {
        return;
    };
    let step = &mut task.steps[index];
    step.is_done = !step.is_done;
}

fn noted(tasks: &mut [Task], id: &str, note: String) {
    let found = tasks.iter_mut().find(|task| task.id == id);
    if let Some(task) = found {
        task.note = note;
    }
}

#[component]
fn TaskFace(task: Task) -> Element {
    rsx! {
        p { class: "font-medium text-pretty", "{task.title}" }
        p { class: "text-muted-foreground mt-1 flex items-center gap-1.5 text-xs",
            Avatar { seed: task.who, class: "size-5" }
            span { class: "min-w-0 truncate", "{task.who}" }
            CalendarIcon { class: "ms-auto size-3 shrink-0" }
            span { class: "shrink-0 tabular-nums", "{task.due}" }
        }
    }
}

#[component]
fn TaskSheet(
    task: Task,
    is_finished: bool,
    on_toggle: EventHandler<usize>,
    on_note: EventHandler<String>,
    on_finish: EventHandler<()>,
) -> Element {
    let is_complete = done_count_of(&task) == task.steps.len();
    rsx! {
        SheetHeader {
            SheetTitle { "{task.title}" }
            SheetDescription { "{task.who}, due {task.due}. {steps_text_of(&task)}." }
        }
        div { class: "flex flex-col gap-5",
            ul { aria_label: "Steps", class: "-mx-2 flex flex-col",
                for (index , step) in task.steps.iter().enumerate() {
                    li { key: "{step.text}",
                        label { class: STEP,
                            Checkbox {
                                checked: step.is_done,
                                on_checked_change: move |_: bool| on_toggle.call(index),
                            }
                            span { class: step_tone_of(step.is_done), "{step.text}" }
                        }
                    }
                }
            }
            label { class: "flex flex-col gap-1.5 text-[13px] font-medium",
                "Note"
                Textarea {
                    value: task.note.clone(),
                    placeholder: "What the next person should know",
                    on_value_change: move |next: String| on_note.call(next),
                }
            }
        }
        SheetFooter {
            if is_finished {
                p { class: "text-success-foreground text-[13px]", "This task is in Done." }
            } else {
                Button { disabled: !is_complete, onclick: move |_| on_finish.call(()), "Move to Done" }
            }
        }
    }
}

#[component]
pub fn Kanban04() -> Element {
    let mut zones = use_signal(first_zones);
    let mut tasks = use_signal(first_tasks);
    let mut opened = use_signal(|| None::<String>);
    let mut is_open = use_signal(|| false);
    let label_of = use_callback(move |id: String| title_of(&tasks.read(), &id));
    let zone_label_of = use_callback(|id: String| stage_label_of(&id));
    let face = use_callback(move |id: String| {
        let task = tasks.read().iter().find(|task| task.id == id).cloned();
        rsx! {
            if let Some(task) = task {
                TaskFace { task }
            }
        }
    });
    let tools = use_callback(move |id: String| {
        let task = tasks.read().iter().find(|task| task.id == id).cloned();
        let Some(task) = task else {
            return rsx! {};
        };
        rsx! {
            div { class: "flex items-center gap-2 ps-2.5 pe-1 pb-1",
                span { "aria-hidden": "true", class: "bg-foreground/10 h-1 w-10 overflow-hidden rounded-full",
                    span {
                        style: bar_style_of(&task),
                        class: "bg-primary block h-full origin-left transition-transform duration-200 motion-reduce:transition-none",
                    }
                }
                span { class: "text-muted-foreground text-xs tabular-nums", "{steps_text_of(&task)}" }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "ms-auto",
                    aria_label: "Open {task.title}",
                    onclick: move |_| {
                        opened.set(Some(id.clone()));
                        is_open.set(true);
                    },
                    "Open"
                }
            }
        }
    });
    let shown_id = opened().unwrap_or_default();
    let shown = tasks
        .read()
        .iter()
        .find(|task| task.id == shown_id)
        .cloned();
    let is_finished = is_done_zone(&zones.read(), &shown_id);
    rsx! {
        section { aria_label: "Open day board", class: FRAME,
            h3 { class: "px-1 text-sm font-medium", "Pottery open day" }
            KanbanBoard { zones, label_of, zone_label_of, face, tools,
                div { class: LANES,
                    for (id , title , color) in STAGES {
                        KanbanZone {
                            key: "{id}",
                            id,
                            empty: "Drop a task here",
                            class: LANE,
                            header: rsx! {
                                LaneHead { title, color, count: cards_in(&zones.read(), id).len() }
                            },
                        }
                    }
                }
            }
            Sheet { open: is_open(), on_open_change: move |next: bool| is_open.set(next),
                SheetContent {
                    if let Some(task) = shown {
                        TaskSheet {
                            task,
                            is_finished,
                            on_toggle: move |index: usize| {
                                let id = opened.peek().clone().unwrap_or_default();
                                toggled(&mut tasks.write(), &id, index);
                            },
                            on_note: move |note: String| {
                                let id = opened.peek().clone().unwrap_or_default();
                                noted(&mut tasks.write(), &id, note);
                            },
                            on_finish: move |_: ()| {
                                let id = opened.peek().clone().unwrap_or_default();
                                let next = sent_to(&zones.peek(), &id, "done");
                                zones.set(next);
                                is_open.set(false);
                            },
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

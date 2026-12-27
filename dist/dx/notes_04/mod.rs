use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronRightIcon, PlusIcon, XIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::progress::Progress;

use self::parts::library::{CARD, ENTER};

const ROW: &str = "group flex min-h-9 items-center gap-2.5 rounded-md px-2 transition-colors duration-150 hover:bg-foreground/[0.03]";

const TASK_TEXT: &str = "min-w-0 flex-1 bg-transparent py-1.5 text-[13px] outline-none data-done:text-muted-foreground data-done:line-through";

const REMOVE: &str = "text-muted-foreground opacity-0 transition-opacity duration-150 group-hover:opacity-100 focus-visible:opacity-100 pointer-coarse:opacity-100";

const FOLD: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex cursor-pointer items-center gap-1.5 rounded-md px-2 py-1 text-xs tabular-nums outline-none transition-colors focus-visible:ring-[3px] [&_svg]:size-3.5 [&_svg]:transition-transform [&_svg]:duration-150 data-panel-open:[&_svg]:rotate-90";

#[derive(Clone, Debug, PartialEq)]
struct Task {
    id: u32,
    text: String,
    is_done: bool,
}

fn first_tasks() -> Vec<Task> {
    let texts = [
        ("Passports and the printed tickets", true),
        ("Charger, the long cable", false),
        ("Rain jacket", false),
        ("Snacks for the train", true),
        ("Leave the spare key with Mira", false),
    ];
    let numbered = texts.into_iter().zip(1..);
    numbered
        .map(|((text, is_done), id)| Task {
            id,
            text: text.to_string(),
            is_done,
        })
        .collect()
}

fn next_id_of(tasks: &[Task]) -> u32 {
    let highest = tasks.iter().map(|task| task.id).max();
    highest.unwrap_or(0) + 1
}

fn with_state(tasks: &[Task], is_done: bool) -> Vec<Task> {
    let kept = tasks.iter().filter(|task| task.is_done == is_done);
    kept.cloned().collect()
}

fn add_task(tasks: &mut Vec<Task>, text: &str) {
    let id = next_id_of(tasks);
    tasks.push(Task {
        id,
        text: text.trim().to_string(),
        is_done: false,
    });
}

fn toggle_task(tasks: &mut [Task], id: u32) {
    let found = tasks.iter_mut().find(|task| task.id == id);
    if let Some(task) = found {
        task.is_done = !task.is_done;
    }
}

fn rename_task(tasks: &mut [Task], id: u32, text: String) {
    let found = tasks.iter_mut().find(|task| task.id == id);
    if let Some(task) = found {
        task.text = text;
    }
}

#[component]
fn TaskRow(
    task: Task,
    on_toggle: EventHandler<u32>,
    on_rename: EventHandler<(u32, String)>,
    on_remove: EventHandler<u32>,
) -> Element {
    let id = task.id;
    rsx! {
        li { class: cn(&[ROW, ENTER]),
            Checkbox {
                checked: task.is_done,
                aria_label: "Done: {task.text}",
                on_checked_change: move |_| on_toggle.call(id),
            }
            input {
                class: TASK_TEXT,
                "data-done": task.is_done.then_some("true"),
                aria_label: "Item text",
                value: task.text.clone(),
                oninput: move |event| on_rename.call((id, event.value())),
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: REMOVE,
                aria_label: "Remove {task.text}",
                onclick: move |_| on_remove.call(id),
                XIcon {}
            }
        }
    }
}

#[component]
pub fn Notes04() -> Element {
    let mut tasks = use_signal(first_tasks);
    let mut draft = use_signal(String::new);
    let open_tasks = with_state(&tasks.read(), false);
    let done_tasks = with_state(&tasks.read(), true);
    let total = open_tasks.len() + done_tasks.len();
    let done = done_tasks.len();
    let has_done = done > 0;
    let is_finished = has_done && open_tasks.is_empty();
    let cannot_add = draft.read().trim().is_empty();
    let toggle = move |id: u32| toggle_task(&mut tasks.write(), id);
    let rename = move |(id, text): (u32, String)| rename_task(&mut tasks.write(), id, text);
    let remove = move |id: u32| tasks.write().retain(|task| task.id != id);
    let add = move |event: FormEvent| {
        event.prevent_default();
        let text = draft.take();
        if text.trim().is_empty() {
            return;
        }
        add_task(&mut tasks.write(), &text);
    };
    rsx! {
        section { aria_label: "Checklist note", class: cn(&[CARD, "flex w-full max-w-sm flex-col gap-3 p-3"]),
            header { class: "flex flex-col gap-2.5 px-2 pt-2",
                div { class: "flex items-baseline justify-between gap-3",
                    h3 { class: "truncate text-sm font-medium", "Weekend in the hills" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{done} of {total}" }
                }
                Progress { value: done as f64, max: total.max(1) as f64, aria_label: "Items done" }
            }
            ul { class: "flex flex-col",
                for task in open_tasks {
                    TaskRow {
                        key: "{task.id}",
                        task,
                        on_toggle: toggle,
                        on_rename: rename,
                        on_remove: remove,
                    }
                }
            }
            if total == 0 {
                p { class: "text-muted-foreground px-2 text-[13px]", "Nothing on the list yet. Add the first item below." }
            }
            if is_finished {
                p { role: "status", class: cn(&[ENTER, "text-success-foreground px-2 text-[13px]"]), "Everything is packed." }
            }
            form { onsubmit: add, class: "flex items-center gap-2.5 px-2",
                PlusIcon { class: "text-muted-foreground size-4 shrink-0" }
                input {
                    class: "min-w-0 flex-1 bg-transparent py-1.5 text-[13px] outline-none placeholder:text-muted-foreground",
                    aria_label: "New item",
                    placeholder: "Add an item",
                    value: draft(),
                    oninput: move |event| draft.set(event.value()),
                }
                Button {
                    r#type: "submit",
                    variant: ButtonVariant::Secondary,
                    size: ButtonSize::Sm,
                    disabled: cannot_add,
                    "Add"
                }
            }
            if has_done {
                Collapsible { default_open: true,
                    div { class: "flex items-center justify-between",
                        CollapsibleTrigger { class: FOLD,
                            ChevronRightIcon {}
                            "Done, {done}"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "text-muted-foreground",
                            onclick: move |_| tasks.write().retain(|task| !task.is_done),
                            "Clear done"
                        }
                    }
                    CollapsibleContent {
                        ul { class: "flex flex-col",
                            for task in done_tasks {
                                TaskRow {
                                    key: "{task.id}",
                                    task,
                                    on_toggle: toggle,
                                    on_rename: rename,
                                    on_remove: remove,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

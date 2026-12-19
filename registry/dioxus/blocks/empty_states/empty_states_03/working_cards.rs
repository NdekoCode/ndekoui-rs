use dioxus::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::checkbox::Checkbox;

use super::dashboard_card::DashboardCard;
use super::data::{OPEN_TASKS, OpenTask, Person, TEAM, TeamMember};
use super::people::person_of;

const TASK_TITLE: &str = "min-w-0 flex-1 truncate text-[13px]";

const DONE_TASK_TITLE: &str =
    "min-w-0 flex-1 truncate text-[13px] text-muted-foreground line-through";

const NO_FOCUS: &str = "No task in progress";

fn with_done(tasks: &[OpenTask], task_id: &str, is_done: bool) -> Vec<OpenTask> {
    let updated = tasks.iter().map(|task| {
        if task.id != task_id {
            return *task;
        }
        OpenTask { is_done, ..*task }
    });
    updated.collect()
}

fn open_count_of(tasks: &[OpenTask]) -> usize {
    let open = tasks.iter().filter(|task| !task.is_done);
    open.count()
}

fn task_title_class_of(is_done: bool) -> &'static str {
    if is_done {
        return DONE_TASK_TITLE;
    }
    TASK_TITLE
}

/// A person's avatar at the size of a dashboard row.
#[component]
pub fn PersonAvatar(person: &'static Person) -> Element {
    rsx! {
        Avatar { class: "size-6 text-[10px]", seed: person.name }
    }
}

/// The tasks still open for the viewer, each ticked off in place.
#[component]
pub fn OpenTasksCard() -> Element {
    let mut tasks = use_signal(|| OPEN_TASKS.to_vec());
    let open_count = open_count_of(&tasks.read());
    let open_count_value = open_count as f64;
    let shown = tasks();
    rsx! {
        DashboardCard {
            title: "Your open tasks",
            meta: rsx! {
                span { class: "inline-flex items-center gap-1 tabular-nums",
                    MotionNumber { value: open_count_value }
                    " open"
                }
            },
            ul { class: "-mx-1.5 flex flex-col",
                for task in shown {
                    li { key: "{task.id}",
                        label { class: "hover:bg-foreground/[0.03] flex h-9 cursor-pointer items-center gap-2.5 rounded-md px-1.5",
                            Checkbox {
                                checked: task.is_done,
                                on_checked_change: move |checked: bool| {
                                    tasks.with_mut(|current| *current = with_done(current, task.id, checked));
                                },
                            }
                            span { class: "text-muted-foreground w-16 shrink-0 text-xs tabular-nums",
                                "{task.key}"
                            }
                            span { class: task_title_class_of(task.is_done), "{task.title}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TeamRow(member: &'static TeamMember) -> Element {
    let person = person_of(member.person_id);
    let focus = member.focus.unwrap_or(NO_FOCUS);
    rsx! {
        li { class: "flex items-center gap-2.5",
            PersonAvatar { person }
            div { class: "min-w-0 flex-1",
                p { class: "truncate text-[13px]", "{person.name}" }
                p { class: "text-muted-foreground truncate text-xs", "{focus}" }
            }
        }
    }
}

/// What each teammate is working on now.
#[component]
pub fn TeamCard() -> Element {
    rsx! {
        DashboardCard { title: "Team", meta: rsx! { "Working on now" },
            ul { class: "flex flex-col gap-3",
                for member in TEAM.iter() {
                    TeamRow { key: "{member.person_id}", member }
                }
            }
        }
    }
}

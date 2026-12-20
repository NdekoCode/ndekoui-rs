use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::checkbox::Checkbox;

use super::data::task_of;

const ROW: &str = "hover:bg-foreground/[0.04] flex cursor-pointer items-start gap-2.5 rounded-md px-2 py-2 transition-[background-color,scale] duration-150";

const TITLE: &str = "text-[13px] transition-colors duration-200";

fn done_class_of(is_done: bool) -> &'static str {
    if is_done {
        return "text-muted-foreground line-through decoration-foreground/30";
    }
    ""
}

fn task_id_of(id: &&'static str) -> &'static str {
    id
}

fn task_press_of(id: &str) -> String {
    format!("task-{id}")
}

fn is_task_pressed(pressed: Option<&str>, id: &str) -> bool {
    let press = task_press_of(id);
    pressed == Some(press.as_str())
}

/// One task: a checkbox, its title, struck through once done, and when it is due.
#[component]
fn TaskRow(
    id: &'static str,
    is_done: bool,
    is_pressed: bool,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    let task = task_of(id);
    let row_class = cn(&[ROW, pressed_quiet_of(is_pressed)]);
    let title_class = cn(&[TITLE, done_class_of(is_done)]);
    rsx! {
        label { class: row_class,
            Checkbox {
                checked: is_done,
                on_checked_change: move |_: bool| on_toggle.call(id),
                aria_label: task.title,
                class: "mt-0.5",
            }
            span { class: "flex min-w-0 flex-1 flex-col leading-snug",
                span { class: title_class, "{task.title}" }
                span { class: "text-muted-foreground text-xs", "{task.due}" }
            }
        }
    }
}

/// A task row that folds in when the agent adds a task.
#[component]
fn TaskItem(
    id: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_done: bool,
    is_pressed: bool,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            TaskRow {
                id,
                is_done,
                is_pressed,
                on_toggle,
            }
        }
    }
}

/// The person's tasks, with how many are left. A task the agent adds folds in at the top.
#[component]
pub fn TodoList(
    task_ids: Vec<&'static str>,
    done_task_ids: Vec<&'static str>,
    open_count: usize,
    #[props(!optional)] pressed: Option<&'static str>,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    let title_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let list = use_presence_list(&task_ids, task_id_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        section {
            "data-section": "tasks",
            "aria-labelledby": "{title_id}",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex scroll-mt-4 flex-col gap-2 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex items-baseline gap-2",
                h2 { id: "{title_id}", class: "text-sm font-medium", "To do" }
                p { class: "text-muted-foreground flex items-baseline gap-1 text-xs",
                    MotionNumber { value: open_count as f64 }
                    span { "left" }
                }
            }
            ul { class: "-mx-2 flex flex-col",
                for row in rows {
                    TaskItem {
                        key: "{row.key}",
                        id: row.item,
                        presence: row.presence,
                        motion,
                        is_done: done_task_ids.contains(&row.item),
                        is_pressed: is_task_pressed(pressed, row.item),
                        on_toggle,
                    }
                }
            }
        }
    }
}

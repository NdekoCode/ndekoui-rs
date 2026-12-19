use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::kbd::Kbd;

use super::data::Subtask;
use super::motion_parts::height_presence_of;
use super::work_glyphs::{PersonAvatar, StrikeTitle};
use super::work_model::{key_of, person_of};

const ROW: &str =
    "hover:bg-foreground/[0.03] flex h-9 cursor-pointer items-center gap-3 rounded-lg px-2";

const ADD_FORM: &str = "hairline-border border-foreground/20 focus-within:border-foreground/35 flex h-9 items-center gap-3 rounded-lg border-dashed ps-2 pe-1.5 transition-colors";

const TITLE_INPUT: &str = "placeholder:text-muted-foreground/75 h-8 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]";

fn kbd_class_of(can_add: bool) -> String {
    if can_add {
        return cn(&["transition-opacity duration-150"]);
    }
    cn(&["transition-opacity duration-150", "opacity-0"])
}

fn subtask_key_of(subtask: &Subtask) -> String {
    subtask.id.clone()
}

/// A sub-task: a press anywhere on the row checks it.
#[component]
fn SubtaskRow(
    subtask: Subtask,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_toggle: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let key = key_of(subtask.number);
    let toggled_id = subtask.id.clone();
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            label { class: ROW,
                Checkbox {
                    checked: subtask.is_done,
                    on_checked_change: move |_| on_toggle.call(toggled_id.clone()),
                }
                span { class: "text-muted-foreground hidden w-16 shrink-0 text-xs tabular-nums sm:inline",
                    "{key}"
                }
                StrikeTitle {
                    title: subtask.title.clone(),
                    is_done: subtask.is_done,
                    class: "flex-1",
                }
                if let Some(assignee_id) = subtask.assignee_id {
                    PersonAvatar {
                        person: person_of(assignee_id),
                        class: "size-5 text-[9px]",
                    }
                }
            }
        }
    }
}

/// The task's sub-tasks, each opening and closing in place, with a dashed
/// line to add one.
#[component]
pub fn SubtaskPanel(
    subtasks: Vec<Subtask>,
    on_toggle: EventHandler<String>,
    on_add: EventHandler<String>,
) -> Element {
    let mut title = use_signal(String::new);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let typed = title();
    let can_add = !typed.trim().is_empty();
    let list = use_presence_list(&subtasks, subtask_key_of, PresenceMode::Sync);
    let rows = list.rows();
    let add = move |event: FormEvent| {
        event.prevent_default();
        let trimmed = title.peek().trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        on_add.call(trimmed);
        title.set(String::new());
    };
    let handle_key_down = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            title.set(String::new());
        }
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            ul {
                for row in rows {
                    SubtaskRow {
                        key: "{row.key}",
                        subtask: row.item,
                        presence: row.presence,
                        motion,
                        on_toggle,
                    }
                }
            }
            form { onsubmit: add, class: ADD_FORM,
                PlusIcon { class: "text-muted-foreground size-4 shrink-0" }
                input {
                    value: "{typed}",
                    oninput: move |event| title.set(event.value()),
                    onkeydown: handle_key_down,
                    aria_label: "New sub-task title",
                    placeholder: "Add a sub-task",
                    class: TITLE_INPUT,
                }
                Kbd { aria_hidden: "true", class: kbd_class_of(can_add), "Enter" }
                button { r#type: "submit", class: "sr-only", "Add sub-task" }
            }
        }
    }
}

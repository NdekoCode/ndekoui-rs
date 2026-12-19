use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CalendarIcon, FeatherIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::{rise_presence_of, row_presence_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{CALL_TITLE, Note, Owner, Todo, summary_text_of};
use super::session::{DoneBy, DoneByMap};

const PAGE: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-w-0 flex-1 flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:p-6";

const PILL: &str =
    "bg-foreground/[0.05] inline-flex h-6 shrink-0 items-center gap-1.5 rounded-full px-2 text-xs";

const TODO_TEXT: &str = "text-[13px] leading-[1.375rem] transition-colors duration-200";

const CHECKBOX: &str = "focus-visible:ring-ring/40 mt-0.5 flex size-[18px] shrink-0 cursor-pointer items-center justify-center rounded-full outline-none focus-visible:ring-[3px] active:scale-[0.97]";

const UNDO: &str = "text-primary-ink focus-visible:ring-ring/25 cursor-pointer rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]";

/// A to-do as the list shows it: the to-do and who ticked it, if anyone.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TodoItem {
    todo: Todo,
    done_by: Option<DoneBy>,
}

fn todo_items_of(todos: &[Todo], done_by: &DoneByMap) -> Vec<TodoItem> {
    let items = todos.iter().map(|todo| TodoItem {
        todo: *todo,
        done_by: done_by.get(todo.id).copied(),
    });
    items.collect()
}

fn key_of_note(note: &Note) -> &'static str {
    note.id
}

fn key_of_todo(item: &TodoItem) -> &'static str {
    item.todo.id
}

fn todo_text_of(is_done: bool) -> &'static str {
    if is_done {
        return "text-muted-foreground line-through";
    }
    "text-foreground"
}

fn mode_word_of(is_ended: bool) -> &'static str {
    if is_ended {
        return "Summary of the call";
    }
    "Live notes"
}

/// The assistant's mark, or the owner's avatar.
#[component]
fn OwnerMark(owner: Owner) -> Element {
    if owner.is_assistant {
        return rsx! {
            span {
                "aria-hidden": "true",
                class: "gem-plate inline-flex size-4 items-center justify-center rounded-full [--gem:var(--primary)]",
                FeatherIcon { class: "size-2.5" }
            }
        };
    }
    rsx! {
        Avatar { class: "size-4", seed: owner.name }
    }
}

#[component]
fn EmptyLine(text: &'static str) -> Element {
    rsx! {
        p { class: "text-muted-foreground py-1.5 text-[13px]", "{text}" }
    }
}

/// A note written down, opening in when it comes.
#[component]
fn NoteRow(note: Note, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let text = note.text;

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            p { class: "flex gap-2.5 py-1.5 text-[13px] leading-snug",
                span {
                    "aria-hidden": "true",
                    class: "bg-foreground/40 mt-[7px] size-1 shrink-0 rounded-full",
                }
                "{text}"
            }
        }
    }
}

/// A to-do with its owner and date: ticked by the person, or by the
/// assistant with a way to undo it.
#[component]
fn TodoRow(
    item: TodoItem,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let todo = item.todo;
    let is_done = item.done_by.is_some();
    let is_by_assistant = item.done_by == Some(DoneBy::Assistant);
    let checked = is_done.to_string();
    let text_class = cn(&[TODO_TEXT, todo_text_of(is_done)]);
    let due_class = cn(&[PILL, "text-muted-foreground tabular-nums"]);
    let text = todo.text;
    let owner_name = todo.owner.name;
    let due = todo.due;
    let toggle = move |_: MouseEvent| on_toggle.call(todo.id);

    rsx! {
        li {
            class: "-mx-1 overflow-hidden px-1",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex flex-wrap items-start gap-x-2.5 gap-y-1 py-1.5",
                button {
                    r#type: "button",
                    role: "checkbox",
                    aria_checked: checked,
                    aria_label: text,
                    onclick: toggle,
                    class: CHECKBOX,
                    if is_done {
                        DrawnCheck { entrance: DrawnCheckEntrance::Draw }
                    }
                    if !is_done {
                        span { class: "hairline-ring ring-foreground/30 hover:ring-foreground/60 size-[18px] rounded-full transition-shadow duration-150" }
                    }
                }
                div { class: "flex min-w-40 flex-1 flex-col",
                    span { class: text_class, "{text}" }
                    Fold { open: is_by_assistant,
                        span { class: "text-muted-foreground flex h-6 items-center gap-2 text-xs",
                            "Done by assistant"
                            button {
                                r#type: "button",
                                onclick: toggle,
                                class: UNDO,
                                "Undo"
                            }
                        }
                    }
                }
                div { class: "flex items-center gap-1.5 ps-7 @md:ps-0",
                    span { class: PILL,
                        OwnerMark { owner: todo.owner }
                        "{owner_name}"
                    }
                    span { class: due_class,
                        CalendarIcon { class: "size-3" }
                        "{due}"
                    }
                }
            }
        }
    }
}

/// The page the assistant writes during the call: notes and to-dos as
/// they are said, then, once the call has ended, a summary to copy or
/// share.
#[component]
pub fn NotesPage(
    notes: &'static [Note],
    todos: &'static [Todo],
    done_by: DoneByMap,
    is_ended: bool,
    share: MorphState,
    on_toggle_todo: EventHandler<&'static str>,
    on_share: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let rise_motion = rise_presence_of(should_reduce_motion());
    let mode_word = mode_word_of(is_ended);
    let has_notes = !notes.is_empty();
    let has_todos = !todos.is_empty();
    let todo_items = todo_items_of(todos, &done_by);
    let note_list = use_presence_list(notes, key_of_note, PresenceMode::Sync);
    let todo_list = use_presence_list(&todo_items, key_of_todo, PresenceMode::Sync);
    let note_rows = note_list.rows();
    let todo_rows = todo_list.rows();
    let actions = use_presence(is_ended, rise_motion);
    let summary = summary_text_of(notes, todos);

    rsx! {
        section { aria_label: "Notes", class: PAGE,
            header { class: "flex min-h-9 flex-wrap items-center justify-between gap-2",
                div { class: "flex flex-col",
                    h2 { class: "text-lg leading-tight font-semibold", "{CALL_TITLE}" }
                    Swap {
                        swap_key: mode_word,
                        class: "text-muted-foreground text-xs",
                        "{mode_word}"
                    }
                }
                if actions.is_mounted() {
                    div {
                        class: "flex items-center gap-1.5",
                        style: actions.style(),
                        "data-ndekoui-presence": actions.mark(),
                        onmounted: move |event| actions.on_mounted(event),
                        CopyButton { text: summary, label: "Copy the summary" }
                        MorphButton {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            state: share,
                            labels: MorphLabels::new("Share with the team", "Sharing", "Shared"),
                            onclick: move |_| on_share.call(()),
                        }
                    }
                }
            }

            div { class: "flex flex-col gap-1",
                h3 { class: "text-muted-foreground text-xs", "Notes" }
                if !has_notes {
                    EmptyLine { text: "Notes are written here as they are said" }
                }
                ul { class: "flex flex-col",
                    for row in note_rows {
                        NoteRow {
                            key: "{row.key}",
                            note: row.item,
                            presence: row.presence,
                            motion: row_motion,
                        }
                    }
                }
            }

            div { class: "flex flex-col gap-1",
                h3 { class: "text-muted-foreground text-xs", "To-dos" }
                if !has_todos {
                    EmptyLine { text: "To-dos get an owner and a date when they come up" }
                }
                ul { class: "flex flex-col",
                    for row in todo_rows {
                        TodoRow {
                            key: "{row.key}",
                            item: row.item,
                            presence: row.presence,
                            motion: row_motion,
                            on_toggle: on_toggle_todo,
                        }
                    }
                }
            }
        }
    }
}

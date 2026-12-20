use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{PresenceMotion, use_presence};

use crate::components::ui::kbd::Kbd;

use super::data::{IssueTypeId, StatusId};
use super::task_glyphs::{IssueTypeGem, StatusGlyph};
use super::task_grid::{DRAFT_TITLE_CELL, ID_CELL, PRIORITY_CELL, ROW_CLASS, TASK_GRID};
use super::task_model::status_of;

const TITLE_INPUT: &str = "placeholder:text-muted-foreground/75 h-7 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]";

fn new_task_label_of(status: StatusId) -> String {
    let name = status_of(status).name;
    format!("New task in {name}")
}

/// The row a new task's title is typed in, under the group it goes to. It
/// opens while `is_drafting` holds and closes once it no longer does.
#[component]
pub fn DraftRow(
    status: StatusId,
    is_drafting: bool,
    motion: PresenceMotion,
    on_create: EventHandler<String>,
    on_cancel: EventHandler<()>,
) -> Element {
    let presence = use_presence(is_drafting, motion);
    let mut title = use_signal(String::new);
    if !presence.is_mounted() {
        return rsx! {};
    }
    let submit = move || {
        let trimmed = title.peek().trim().to_string();
        if trimmed.is_empty() {
            on_cancel.call(());
            return;
        }
        on_create.call(trimmed);
    };
    let handle_key_down = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Enter {
            event.prevent_default();
            submit();
            return;
        }
        if key == Key::Escape {
            event.prevent_default();
            on_cancel.call(());
        }
    };
    let handle_blur = move |_| {
        let is_empty = title.peek().trim().is_empty();
        if is_empty {
            on_cancel.call(());
        }
    };
    // A new draft starts empty, with the caret in its field.
    let start_draft = move |event: MountedEvent| {
        title.set(String::new());
        spawn(async move {
            let _ = event.set_focus(true).await;
        });
    };
    let row_class = cn(&[TASK_GRID, ROW_CLASS, "bg-primary/[0.04]"]);
    let id_class = cn(&[ID_CELL, "text-muted-foreground text-xs"]);
    let title_class = cn(&["flex min-w-0 items-center gap-2", DRAFT_TITLE_CELL]);
    rsx! {
        div {
            role: "row",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            class: row_class,
            div { role: "cell" }
            div { role: "cell", class: PRIORITY_CELL }
            div { role: "cell", class: id_class, "New" }
            div {
                role: "cell",
                class: "flex size-7 items-center justify-center",
                StatusGlyph { status }
            }
            div { role: "cell", class: title_class,
                IssueTypeGem { kind: IssueTypeId::Task }
                input {
                    value: "{title}",
                    oninput: move |event| title.set(event.value()),
                    onkeydown: handle_key_down,
                    onblur: handle_blur,
                    onmounted: start_draft,
                    aria_label: new_task_label_of(status),
                    placeholder: "Task title",
                    class: TITLE_INPUT,
                }
                Kbd { class: "hidden sm:inline-flex", "Enter" }
            }
        }
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FolderIcon, TrashIcon};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::motion_parts::height_presence_of;

#[derive(Clone, PartialEq)]
pub struct Project {
    pub id: String,
    pub name: String,
}

/// Moves the focus to the field that just mounted, as the draft's effect
/// does in React.
fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

#[component]
fn ProjectTile() -> Element {
    rsx! {
        span { class: "keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md",
            FolderIcon { class: "size-3.5" }
        }
    }
}

/// One project of the list, opening into its place and closing when deleted.
#[component]
pub fn ProjectRow(
    project: Project,
    presence: PresenceRow,
    on_delete: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let delete_label = format!("Delete {}", project.name);
    let project_id = project.id.clone();
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex h-14 items-center gap-3 ps-3 pe-2",
                ProjectTile {}
                div { class: "min-w-0 flex-1",
                    p { class: "truncate text-[13px] font-medium", "{project.name}" }
                    p { class: "text-muted-foreground text-xs", "No tasks yet" }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: delete_label,
                    onclick: move |_| on_delete.call(project_id.clone()),
                    class: "text-muted-foreground",
                    TrashIcon {}
                }
            }
        }
    }
}

/// The row a new project is named in: it takes the focus when it opens,
/// Enter creates the project and Escape drops it.
#[component]
pub fn DraftProjectRow(
    presence: PresenceRow,
    on_create: EventHandler<String>,
    on_cancel: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let mut name = use_signal(String::new);
    let trimmed = name.read().trim().to_string();
    let can_create = !trimmed.is_empty();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let trimmed = name.peek().trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        on_create.call(trimmed);
    };
    let cancel_on_escape = move |event: KeyboardEvent| {
        if event.key() != Key::Escape {
            return;
        }
        event.prevent_default();
        on_cancel.call(());
    };
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            form {
                onsubmit: submit,
                class: "flex min-h-14 flex-wrap items-center gap-x-3 gap-y-2 px-3 py-2.5",
                ProjectTile {}
                Input {
                    value: "{name}",
                    on_value_change: move |text: String| name.set(text),
                    onkeydown: cancel_on_escape,
                    onmounted: focus_mounted,
                    aria_label: "Project name",
                    placeholder: "Project name",
                    class: "min-w-0 flex-1 basis-40",
                }
                div { class: "ms-auto flex items-center gap-1",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_cancel.call(()),
                        "Cancel"
                    }
                    Button {
                        r#type: "submit",
                        size: ButtonSize::Sm,
                        disabled: !can_create,
                        "Create"
                    }
                }
            }
        }
    }
}

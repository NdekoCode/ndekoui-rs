use leptos::prelude::*;
use ndekoui_leptos::icons::{FolderIcon, TrashIcon};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::motion_parts::height_presence_of;

#[derive(Clone, PartialEq)]
pub struct Project {
    pub id: String,
    pub name: String,
}

#[component]
fn ProjectTile() -> impl IntoView {
    view! {
        <span class="keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md">
            <FolderIcon class="size-3.5" />
        </span>
    }
}

/// One project of the list, opening into its place and closing when deleted.
#[component]
pub fn ProjectRow(
    project: Project,
    presence: PresenceRow,
    on_delete: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let delete_label = format!("Delete {}", project.name);
    let project_id = project.id;
    let delete = move |_: leptos::ev::MouseEvent| on_delete.run(project_id.clone());
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex h-14 items-center gap-3 ps-3 pe-2">
                <ProjectTile />
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] font-medium">{project.name}</p>
                    <p class="text-muted-foreground text-xs">"No tasks yet"</p>
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=delete_label
                    on_click=delete
                    class="text-muted-foreground"
                >
                    <TrashIcon />
                </Button>
            </div>
        </li>
    }
}

/// The row a new project is named in: it takes the focus when it opens,
/// Enter creates the project and Escape drops it.
#[component]
pub fn DraftProjectRow(
    presence: PresenceRow,
    on_create: Callback<String>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let name = RwSignal::new(String::new());
    let can_create = Memo::new(move |_| name.with(|name| !name.trim().is_empty()));
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(input) = input_ref.get() else {
            return;
        };
        let _ = input.focus();
    });
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let trimmed = name.with_untracked(|name| name.trim().to_string());
        if trimmed.is_empty() {
            return;
        }
        on_create.run(trimmed);
    };
    let cancel_on_escape = move |event: leptos::ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_cancel.run(());
    };
    let value = Signal::derive(move || name.get());
    let change_name = move |text: String| name.set(text);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <form
                on:submit=submit
                class="flex min-h-14 flex-wrap items-center gap-x-3 gap-y-2 px-3 py-2.5"
            >
                <ProjectTile />
                <Input
                    node_ref=input_ref
                    value=value
                    on_value_change=change_name
                    on:keydown=cancel_on_escape
                    attr:aria-label="Project name"
                    attr:placeholder="Project name"
                    class="min-w-0 flex-1 basis-40"
                />
                <div class="ms-auto flex items-center gap-1">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_| on_cancel.run(())
                    >
                        "Cancel"
                    </Button>
                    <Button r#type="submit" size=ButtonSize::Sm disabled=move || !can_create.get()>
                        "Create"
                    </Button>
                </div>
            </form>
        </li>
    }
}

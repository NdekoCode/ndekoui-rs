use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, ChevronsUpDownIcon, PlusIcon};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::animated_size::{AnimatedSize, SizeAxis};
use crate::components::auth_card::{ErrorPresence, SubmitButton};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher_05::parts::workspace::{
    SWITCH_CHEVRON, SWITCH_TRIGGER, WorkspaceFace, count_text,
};

const FIRST_WORKSPACES: [&str; 3] = ["Halden", "Harbor Freight Co", "Side projects"];

const WORK_MS: u64 = 900;

const MAX_LETTERS: usize = 30;

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-8 w-full items-center gap-2.5 rounded-md px-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-4 [&_svg]:shrink-0";

const FORM: &str = "flex flex-col gap-3 p-2 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-x-2 starting:opacity-0 motion-reduce:transition-none";

fn problem_of(name: &str, workspaces: &[String]) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Some("Give the workspace a name".to_string());
    }
    if trimmed.chars().count() > MAX_LETTERS {
        return Some("Use 30 letters or fewer".to_string());
    }
    let wanted = trimmed.to_lowercase();
    let is_taken = workspaces.iter().any(|name| name.to_lowercase() == wanted);
    if is_taken {
        return Some("You already have a workspace with this name".to_string());
    }
    None
}

async fn focus_field(event: MountedEvent) {
    let _ = event.set_focus(true).await;
}

#[component]
fn CreateForm(
    workspaces: Vec<String>,
    on_create: EventHandler<String>,
    on_cancel: EventHandler<()>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut is_working = use_signal(|| false);
    use_cleanup_effect(move || {
        if !is_working() {
            return;
        }
        let finish = move || {
            let created = name.peek().trim().to_string();
            on_create.call(created);
        };
        let timer = start_timeout(finish, WORK_MS);
        on_cleanup(move || timer.clear());
    });
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if is_working() {
            return;
        }
        let problem = problem_of(&name.peek(), &workspaces);
        let is_ready = problem.is_none();
        error.set(problem);
        is_working.set(is_ready);
    };
    rsx! {
        form { novalidate: true, onsubmit: submit, class: FORM,
            Field { invalid: error.read().is_some(), class: "gap-0",
                FieldLabel { class: "mb-1.5", "Name of the workspace" }
                Input {
                    placeholder: "Autumn fair",
                    autocomplete: "off",
                    disabled: is_working(),
                    value: name(),
                    on_value_change: move |text: String| {
                        name.set(text);
                        error.set(None);
                    },
                    onmounted: move |event: MountedEvent| {
                        spawn(focus_field(event));
                    },
                }
                ErrorPresence { error: error() }
            }
            div { class: "grid grid-cols-2 gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    disabled: is_working(),
                    onclick: move |_| on_cancel.call(()),
                    "Back"
                }
                SubmitButton { label: "Create", working_label: "Creating", is_working: is_working() }
            }
        }
    }
}

#[component]
pub fn WorkspaceSwitcher05() -> Element {
    let mut workspaces = use_signal(|| FIRST_WORKSPACES.map(String::from).to_vec());
    let mut chosen = use_signal(|| FIRST_WORKSPACES[0].to_string());
    let mut is_open = use_signal(|| false);
    let mut is_creating = use_signal(|| false);
    let hint = count_text(workspaces.read().len() as u32, "workspace", "workspaces");
    let follow_open = move |(next, _): (bool, OpenChangeReason)| {
        is_open.set(next);
        if next {
            is_creating.set(false);
        }
    };
    let create = move |name: String| {
        workspaces.write().push(name.clone());
        chosen.set(name);
        is_creating.set(false);
        is_open.set(false);
        toast::success("Workspace created", ToastOptions::new());
    };
    rsx! {
        div { class: "w-full max-w-72",
            Popover { open: is_open(), on_open_change: follow_open,
                PopoverTrigger { class: SWITCH_TRIGGER,
                    WorkspaceFace { name: chosen(), hint }
                    ChevronsUpDownIcon { class: SWITCH_CHEVRON }
                }
                PopoverContent { align: Align::Start, class: "w-72 p-1",
                    AnimatedSize { axis: SizeAxis::Height,
                        if is_creating() {
                            CreateForm {
                                workspaces: workspaces(),
                                on_create: create,
                                on_cancel: move |()| is_creating.set(false),
                            }
                        } else {
                            div { class: "flex flex-col gap-px",
                                for name in workspaces() {
                                    button {
                                        key: "{name}",
                                        r#type: "button",
                                        class: ROW,
                                        aria_pressed: (chosen() == name).to_string(),
                                        onclick: {
                                            let name = name.clone();
                                            move |_| {
                                                chosen.set(name.clone());
                                                is_open.set(false);
                                            }
                                        },
                                        MeshTile { seed: name.clone(), size: MeshTileSize::Sm, class: "size-5 rounded-sm" }
                                        span { class: "min-w-0 flex-1 truncate", "{name}" }
                                        if chosen() == name {
                                            CheckIcon {}
                                        }
                                    }
                                }
                                button {
                                    r#type: "button",
                                    class: ROW,
                                    onclick: move |_| is_creating.set(true),
                                    PlusIcon { class: "text-muted-foreground mx-0.5" }
                                    "New workspace"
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

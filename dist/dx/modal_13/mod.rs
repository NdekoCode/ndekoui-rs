use std::borrow::Cow;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CircleCheckIcon, ClockIcon, CreditCardIcon, DownloadIcon, FolderIcon, LayersIcon,
    RotateCcwIcon, Trash2Icon, UsersIcon,
};
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chip::Chip;
use crate::components::input::Input;

use self::parts::action_button::{ActionButton, ActionLabels, ActionState, use_timed_action};
use self::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use self::parts::motion::row_variants_of;
use self::parts::people::WORKSPACE_NAME;
use self::parts::swap::Swap;

struct Consequence {
    id: &'static str,
    glyph: fn(&'static str) -> Element,
    text: &'static str,
}

fn folder_glyph(class: &'static str) -> Element {
    rsx! {
        FolderIcon { class }
    }
}

fn users_glyph(class: &'static str) -> Element {
    rsx! {
        UsersIcon { class }
    }
}

fn clock_glyph(class: &'static str) -> Element {
    rsx! {
        ClockIcon { class }
    }
}

fn credit_card_glyph(class: &'static str) -> Element {
    rsx! {
        CreditCardIcon { class }
    }
}

const CONSEQUENCES: [Consequence; 4] = [
    Consequence {
        id: "projects",
        glyph: folder_glyph,
        text: "12 projects and their 1,240 tasks are deleted",
    },
    Consequence {
        id: "members",
        glyph: users_glyph,
        text: "18 members lose access at once",
    },
    Consequence {
        id: "time",
        glyph: clock_glyph,
        text: "Time logs, timesheets and reports are erased",
    },
    Consequence {
        id: "billing",
        glyph: credit_card_glyph,
        text: "The Team plan stops at the end of the billing period",
    },
];

const DELETE_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Delete workspace"),
    working: Cow::Borrowed("Deleting"),
    done: Cow::Borrowed("Deleted"),
};

const EXPORT_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Export the data first"),
    working: Cow::Borrowed("Preparing the export"),
    done: Cow::Borrowed("Export sent by e-mail"),
};

const WORKSPACE_GEM: &str = "--gem:var(--primary)";

const CONSEQUENCE_GLYPH: &str = "text-destructive-ink/80 mt-0.5 size-4 shrink-0";

fn shown_state_of(state: ActionState, is_deleted: bool) -> ActionState {
    if is_deleted {
        return ActionState::Done;
    }
    state
}

#[component]
fn WorkspaceCard() -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-border flex items-center gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            span {
                style: WORKSPACE_GEM,
                class: "gem-plate flex size-10 shrink-0 items-center justify-center rounded-lg",
                LayersIcon { class: "size-5", stroke_width: 2.0 }
            }
            div { class: "flex min-w-0 flex-col gap-0.5",
                div { class: "flex items-center gap-2",
                    p { class: "truncate text-sm font-medium", "{WORKSPACE_NAME}" }
                    Chip { color: "var(--primary)", "Team plan" }
                }
                p { class: "text-muted-foreground truncate text-xs tabular-nums",
                    "18 members · 12 projects · since March 2024"
                }
            }
        }
    }
}

#[component]
fn ConsequenceList() -> Element {
    rsx! {
        ul {
            aria_label: "What deleting does",
            class: "bg-destructive/[0.05] flex flex-col gap-2.5 rounded-xl p-3.5",
            for consequence in CONSEQUENCES.iter() {
                li {
                    key: "{consequence.id}",
                    class: "flex items-start gap-2.5 text-[13px]",
                    {(consequence.glyph)(CONSEQUENCE_GLYPH)}
                    "{consequence.text}"
                }
            }
        }
    }
}

#[component]
fn DeleteWorkspaceContent() -> Element {
    let mut typed_name = use_signal(String::new);
    let mut is_deleted = use_signal(|| false);
    let deletion = use_timed_action();
    let exporting = use_timed_action();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = row_variants_of(should_reduce_motion());
    let field_id = use_id();
    let hint_id = use_id();
    let is_match = typed_name.read().trim() == WORKSPACE_NAME;
    let match_key = is_match.to_string();
    let is_idle = deletion.state() == ActionState::Idle;
    let is_delete_disabled = is_idle && !is_match;
    let is_locked = deletion.is_busy() || is_deleted();
    let shown_state = shown_state_of(deletion.state(), is_deleted());
    let deleted = use_presence(is_deleted(), row_variants);
    let change_typed_name = move |value: String| typed_name.set(value);
    let mark_deleted = move || is_deleted.set(true);
    let delete_workspace = move |event: FormEvent| {
        event.prevent_default();
        let is_still_there = !*is_deleted.peek();
        let can_delete = is_match && is_still_there;
        if !can_delete {
            return;
        }
        deletion.run(mark_deleted);
    };
    let export_data = move |_| exporting.run(|| {});
    let restore = move |_| {
        is_deleted.set(false);
        typed_name.set(String::new());
    };
    let title = format!("Delete the {WORKSPACE_NAME} workspace");
    let deleted_text =
        format!("{WORKSPACE_NAME} is deleted. It stays restorable from Settings until 5 December");
    rsx! {
        form { onsubmit: delete_workspace, class: "flex flex-col gap-4",
            ModalHeader {
                ModalTitle { "{title}" }
                ModalDescription {
                    "It goes for everyone in it. Owners can restore it for 30 days, then it is gone for good"
                }
            }
            WorkspaceCard {}
            ConsequenceList {}
            ActionButton {
                r#type: "button",
                variant: ButtonVariant::Link,
                size: ButtonSize::Sm,
                state: exporting.state(),
                labels: EXPORT_LABELS,
                idle_icon: rsx! {
                    DownloadIcon {}
                },
                onclick: export_data,
                class: "-ml-1 self-start px-1",
            }
            div { class: "flex flex-col gap-1.5",
                label { r#for: "{field_id}", class: "text-[13px]",
                    "Type "
                    span { class: "font-medium", "{WORKSPACE_NAME}" }
                    " to confirm"
                }
                div { class: "relative",
                    Input {
                        id: "{field_id}",
                        autocomplete: "off",
                        "spellcheck": "false",
                        value: "{typed_name}",
                        disabled: is_locked,
                        aria_describedby: "{hint_id}",
                        placeholder: WORKSPACE_NAME,
                        on_value_change: change_typed_name,
                        class: "pr-9",
                    }
                    Swap {
                        swap_key: match_key,
                        class: "pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2",
                        if is_match {
                            CircleCheckIcon { class: "text-success-foreground size-4" }
                        }
                    }
                }
                p { id: "{hint_id}", class: "text-muted-foreground text-xs",
                    "The name is case sensitive"
                }
            }
            if deleted.is_mounted() {
                div {
                    style: deleted.style(),
                    "data-ndekoui-presence": deleted.mark(),
                    onmounted: move |event| deleted.on_mounted(event),
                    div { class: "bg-foreground/[0.03] flex items-center gap-3 rounded-xl p-3",
                        p { class: "min-w-0 flex-1 text-[13px]", "{deleted_text}" }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: restore,
                            RotateCcwIcon {}
                            "Restore"
                        }
                    }
                }
            }
            ModalFooter {
                ModalCloseButton { r#type: "button", variant: ButtonVariant::Ghost, "Cancel" }
                ActionButton {
                    r#type: "submit",
                    variant: ButtonVariant::Destructive,
                    state: shown_state,
                    labels: DELETE_LABELS,
                    idle_icon: rsx! {
                        Trash2Icon {}
                    },
                    disabled: is_delete_disabled,
                }
            }
        }
    }
}

fn delete_workspace(_: ()) -> Element {
    rsx! {
        DeleteWorkspaceContent {}
    }
}

/// Deleting a workspace: what goes with it, an export first, and its name
/// typed to confirm, with a way to restore it after.
#[component]
pub fn Modal13() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open delete workspace",
            size: ModalSize::Md,
            content: delete_workspace,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

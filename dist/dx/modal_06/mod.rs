use std::borrow::Cow;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{InfoIcon, RotateCcwIcon, SendIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chip::Chip;
use crate::components::input::Input;
use crate::components::switch::Switch;

use self::parts::action_button::{ActionButton, ActionLabels, use_timed_action};
use self::parts::choice_segments::{ChoiceSegments, SegmentOption};
use self::parts::invite_emails::is_email;
use self::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use self::parts::motion::SwapKind;
use self::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum PermissionId {
    Create,
    Edit,
    Delete,
    Invite,
    Reports,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Permissions {
    create: bool,
    edit: bool,
    delete: bool,
    invite: bool,
    reports: bool,
}

impl Permissions {
    fn allows(&self, id: PermissionId) -> bool {
        match id {
            PermissionId::Create => self.create,
            PermissionId::Edit => self.edit,
            PermissionId::Delete => self.delete,
            PermissionId::Invite => self.invite,
            PermissionId::Reports => self.reports,
        }
    }

    fn set(&mut self, id: PermissionId, checked: bool) {
        let slot = match id {
            PermissionId::Create => &mut self.create,
            PermissionId::Edit => &mut self.edit,
            PermissionId::Delete => &mut self.delete,
            PermissionId::Invite => &mut self.invite,
            PermissionId::Reports => &mut self.reports,
        };
        *slot = checked;
    }
}

struct Permission {
    id: PermissionId,
    label: &'static str,
    line: &'static str,
}

const ROLE_OPTIONS: [SegmentOption; 3] = [
    SegmentOption {
        value: "admin",
        label: "Admin",
        icon: None,
    },
    SegmentOption {
        value: "editor",
        label: "Editor",
        icon: None,
    },
    SegmentOption {
        value: "viewer",
        label: "Viewer",
        icon: None,
    },
];

const PERMISSIONS: [Permission; 5] = [
    Permission {
        id: PermissionId::Create,
        label: "Create tasks",
        line: "Adds tasks and sub-tasks to any project",
    },
    Permission {
        id: PermissionId::Edit,
        label: "Edit the tasks of others",
        line: "Changes their status, dates and assignees",
    },
    Permission {
        id: PermissionId::Delete,
        label: "Delete tasks",
        line: "Removes tasks for good, with their time",
    },
    Permission {
        id: PermissionId::Invite,
        label: "Invite people",
        line: "Sends invitations to the workspace",
    },
    Permission {
        id: PermissionId::Reports,
        label: "See reports",
        line: "Opens the time and payment reports",
    },
];

const ADMIN_PRESET: Permissions = Permissions {
    create: true,
    edit: true,
    delete: true,
    invite: true,
    reports: true,
};

const EDITOR_PRESET: Permissions = Permissions {
    create: true,
    edit: true,
    delete: false,
    invite: false,
    reports: true,
};

const VIEWER_PRESET: Permissions = Permissions {
    create: false,
    edit: false,
    delete: false,
    invite: false,
    reports: true,
};

const SEND_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Send invitation"),
    working: Cow::Borrowed("Sending"),
    done: Cow::Borrowed("Sent"),
};

const FIRST_HINT: &str = "They get an e-mail invitation to join";

const INVALID_HINT: &str = "Enter an address like name@company.com";

const HINT: &str = "flex items-center gap-1.5 text-xs";

fn preset_of(role: &str) -> Permissions {
    match role {
        "admin" => ADMIN_PRESET,
        "editor" => EDITOR_PRESET,
        _ => VIEWER_PRESET,
    }
}

fn role_label_of(role: &'static str) -> &'static str {
    let mut options = ROLE_OPTIONS.iter();
    let option = options.find(|candidate| candidate.value == role);
    option.map_or(role, |option| option.label)
}

fn differs_from_preset(permissions: &Permissions, role: &str) -> bool {
    *permissions != preset_of(role)
}

fn hint_tone_of(has_error: bool) -> &'static str {
    if has_error {
        return "text-destructive-ink";
    }
    "text-muted-foreground"
}

fn normalized_of(email: &str) -> String {
    let trimmed = email.trim();
    trimmed.to_lowercase()
}

#[component]
fn PermissionRow(
    label: &'static str,
    line: &'static str,
    checked: bool,
    on_checked_change: EventHandler<bool>,
) -> Element {
    let switch_id = use_id();
    rsx! {
        div { class: "flex items-center justify-between gap-4 py-1.5",
            div { class: "flex min-w-0 flex-col gap-0.5",
                label { r#for: "{switch_id}", class: "text-[13px] font-medium", "{label}" }
                p { class: "text-muted-foreground text-xs", "{line}" }
            }
            Switch { id: "{switch_id}", checked, on_checked_change }
        }
    }
}

#[component]
fn ManageAccess() -> Element {
    let mut email = use_signal(String::new);
    let mut role = use_signal(|| "editor");
    let mut permissions = use_signal(|| EDITOR_PRESET);
    let mut error = use_signal(|| None::<&'static str>);
    let mut sent_line = use_signal(|| None::<String>);
    let action = use_timed_action();
    let email_id = use_id();
    let hint_id = use_id();
    let current_role = role();
    let current_permissions = permissions();
    let role_label = role_label_of(current_role);
    let is_custom = differs_from_preset(&current_permissions, current_role);
    let shown_error = error();
    let has_error = shown_error.is_some();
    let shown_sent_line = sent_line();
    let has_sent_line = shown_sent_line.is_some();
    let hint = shown_error.unwrap_or(FIRST_HINT);
    let permissions_key = is_custom.to_string();
    let sent_key = shown_sent_line.clone().unwrap_or_default();
    let sent_text = shown_sent_line.unwrap_or_default();
    let hint_class = cn(&[HINT, hint_tone_of(has_error)]);
    let reset_label = format!("Reset to {role_label}");
    let role_line = format!("Set by the {role_label} role");
    let change_email = move |next_email: String| {
        email.set(next_email);
        error.set(None);
    };
    let change_role = move |next_role: &'static str| {
        role.set(next_role);
        permissions.set(preset_of(next_role));
    };
    let reset_permissions = move |_| {
        let picked_role = *role.peek();
        permissions.set(preset_of(picked_role));
    };
    let send = move |event: FormEvent| {
        event.prevent_default();
        let address = normalized_of(&email.peek());
        if !is_email(&address) {
            error.set(Some(INVALID_HINT));
            return;
        }
        let line = format!("Invitation sent to {address} as {role_label}");
        action.run(move || {
            sent_line.set(Some(line));
            email.set(String::new());
        });
    };
    rsx! {
        form { onsubmit: send, class: "flex flex-col gap-5", novalidate: true,
            ModalHeader {
                ModalTitle { "Manage access" }
                ModalDescription { "Invite someone and choose exactly what they can do" }
            }
            div { class: "flex flex-col gap-1.5",
                label { r#for: "{email_id}", class: "text-[13px] font-medium", "E-mail address" }
                Input {
                    id: "{email_id}",
                    r#type: "email",
                    autocomplete: "off",
                    placeholder: "name@company.com",
                    value: "{email}",
                    aria_invalid: has_error.to_string(),
                    aria_describedby: "{hint_id}",
                    on_value_change: change_email,
                }
                p { id: "{hint_id}", class: hint_class,
                    InfoIcon { class: "size-3.5 shrink-0" }
                    Swap { swap_key: hint, kind: SwapKind::Label, "{hint}" }
                }
            }
            div { class: "flex flex-col gap-2",
                span { class: "text-[13px] font-medium", "Role" }
                ChoiceSegments {
                    label: "Role",
                    value: current_role,
                    options: ROLE_OPTIONS,
                    on_value_change: change_role,
                }
            }
            div { class: "flex flex-col gap-1",
                div { class: "flex min-h-7 items-center justify-between gap-3",
                    span { class: "text-[13px] font-medium", "Permissions" }
                    Swap { swap_key: permissions_key, kind: SwapKind::Label,
                        if is_custom {
                            span { class: "flex items-center gap-1",
                                Chip { color: "var(--warning)", "Custom" }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: reset_permissions,
                                    class: "text-muted-foreground",
                                    RotateCcwIcon {}
                                    "{reset_label}"
                                }
                            }
                        }
                        if !is_custom {
                            span { class: "text-muted-foreground text-xs", "{role_line}" }
                        }
                    }
                }
                for permission in PERMISSIONS.iter() {
                    PermissionRow {
                        key: "{permission.label}",
                        label: permission.label,
                        line: permission.line,
                        checked: current_permissions.allows(permission.id),
                        on_checked_change: move |is_checked: bool| {
                            permissions.write().set(permission.id, is_checked);
                        },
                    }
                }
            }
            AnimatedSize {
                if has_sent_line {
                    Swap {
                        swap_key: sent_key,
                        kind: SwapKind::Label,
                        class: "text-muted-foreground flex min-w-0 text-xs",
                        content_class: "max-w-full min-w-0 whitespace-normal",
                        "{sent_text}"
                    }
                }
            }
            ModalFooter {
                ModalCloseButton { variant: ButtonVariant::Ghost, "Cancel" }
                ActionButton {
                    r#type: "submit",
                    state: action.state(),
                    idle_icon: rsx! {
                        SendIcon {}
                    },
                    labels: SEND_LABELS,
                }
            }
        }
    }
}

fn manage_access(_: ()) -> Element {
    rsx! {
        ManageAccess {}
    }
}

/// Inviting someone with a role whose permissions can be changed one by
/// one, with a way back to the role's own.
#[component]
pub fn Modal06() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open the access dialog",
            size: ModalSize::Md,
            content: manage_access,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

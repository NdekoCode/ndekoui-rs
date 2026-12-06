use std::borrow::Cow;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{InfoIcon, RotateCcwIcon, SendIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::input::Input;
use crate::components::ui::switch::Switch;

use super::parts::action_button::{ActionButton, ActionLabels, use_timed_action};
use super::parts::choice_segments::{ChoiceSegments, SegmentOption};
use super::parts::invite_emails::is_email;
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::SwapKind;
use super::parts::swap::Swap;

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
    #[prop(into)] checked: Signal<bool>,
    #[prop(into)] on_checked_change: Callback<bool>,
) -> impl IntoView {
    let switch_id = use_id();
    let label_for = switch_id.clone();
    view! {
        <div class="flex items-center justify-between gap-4 py-1.5">
            <div class="flex min-w-0 flex-col gap-0.5">
                <label for=label_for class="text-[13px] font-medium">
                    {label}
                </label>
                <p class="text-muted-foreground text-xs">{line}</p>
            </div>
            <Switch id=switch_id checked=checked on_checked_change=on_checked_change />
        </div>
    }
}

fn permission_row_of(
    permission: &'static Permission,
    permissions: RwSignal<Permissions>,
) -> impl IntoView {
    let id = permission.id;
    let checked = Signal::derive(move || permissions.with(|current| current.allows(id)));
    let change_this = move |is_checked: bool| {
        permissions.update(|current| current.set(id, is_checked));
    };
    view! {
        <PermissionRow
            label=permission.label
            line=permission.line
            checked=checked
            on_checked_change=change_this
        />
    }
}

#[component]
fn ManageAccess() -> impl IntoView {
    let email = RwSignal::new(String::new());
    let role = RwSignal::new("editor");
    let permissions = RwSignal::new(EDITOR_PRESET);
    let error = RwSignal::new(None::<&'static str>);
    let sent_line = RwSignal::new(None::<String>);
    let action = use_timed_action();
    let email_id = use_id();
    let hint_id = use_id();
    let label_for = email_id.clone();
    let described_by = hint_id.clone();
    let role_label = Signal::derive(move || role_label_of(role.get()));
    let is_custom = Signal::derive(move || {
        let current_role = role.get();
        permissions.with(|current| differs_from_preset(current, current_role))
    });
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let has_sent_line = move || sent_line.with(Option::is_some);
    let hint = Signal::derive(move || {
        let shown_hint = error.get();
        shown_hint.unwrap_or(FIRST_HINT).to_string()
    });
    let permissions_key = Signal::derive(move || is_custom.get().to_string());
    let sent_key = Signal::derive(move || sent_line.get().unwrap_or_default());
    let hint_class = move || cn(&[HINT, hint_tone_of(has_error.get())]);
    let is_invalid = move || has_error.get().to_string();
    let reset_label = move || format!("Reset to {}", role_label.get());
    let role_line = move || format!("Set by the {} role", role_label.get());
    let value = Signal::derive(move || email.get());
    let change_email = move |next_email: String| {
        email.set(next_email);
        error.set(None);
    };
    let change_role = move |next_role: &'static str| {
        role.set(next_role);
        permissions.set(preset_of(next_role));
    };
    let reset_permissions = move |_| {
        let current_role = role.get_untracked();
        permissions.set(preset_of(current_role));
    };
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let address = email.with_untracked(|typed| normalized_of(typed));
        if !is_email(&address) {
            error.set(Some(INVALID_HINT));
            return;
        }
        let label = role_label.get_untracked();
        let line = format!("Invitation sent to {address} as {label}");
        action.run(move || {
            sent_line.set(Some(line));
            email.set(String::new());
        });
    };
    view! {
        <form on:submit=send class="flex flex-col gap-5" novalidate=true>
            <ModalHeader>
                <ModalTitle>"Manage access"</ModalTitle>
                <ModalDescription>"Invite someone and choose exactly what they can do"</ModalDescription>
            </ModalHeader>
            <div class="flex flex-col gap-1.5">
                <label for=label_for class="text-[13px] font-medium">
                    "E-mail address"
                </label>
                <Input
                    id=email_id
                    attr:r#type="email"
                    attr:autocomplete="off"
                    attr:placeholder="name@company.com"
                    value=value
                    attr:aria-invalid=is_invalid
                    aria_describedby=described_by
                    on_value_change=change_email
                />
                <p id=hint_id class=hint_class>
                    <InfoIcon class="size-3.5 shrink-0" />
                    <Swap swap_key=hint kind=SwapKind::Label>
                        {move || hint.get()}
                    </Swap>
                </p>
            </div>
            <div class="flex flex-col gap-2">
                <span class="text-[13px] font-medium">"Role"</span>
                <ChoiceSegments
                    label="Role"
                    value=role
                    options=ROLE_OPTIONS
                    on_value_change=change_role
                />
            </div>
            <div class="flex flex-col gap-1">
                <div class="flex min-h-7 items-center justify-between gap-3">
                    <span class="text-[13px] font-medium">"Permissions"</span>
                    <Swap swap_key=permissions_key kind=SwapKind::Label>
                        <Show
                            when=move || is_custom.get()
                            fallback=move || {
                                view! { <span class="text-muted-foreground text-xs">{role_line}</span> }
                            }
                        >
                            <span class="flex items-center gap-1">
                                <Chip color="var(--warning)">"Custom"</Chip>
                                <Button
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::Sm
                                    on_click=reset_permissions
                                    class="text-muted-foreground"
                                >
                                    <RotateCcwIcon />
                                    {reset_label}
                                </Button>
                            </span>
                        </Show>
                    </Swap>
                </div>
                <For each=move || PERMISSIONS.iter() key=|permission| permission.id let:permission>
                    {permission_row_of(permission, permissions)}
                </For>
            </div>
            <AnimatedSize>
                <Show when=has_sent_line>
                    <Swap
                        swap_key=sent_key
                        kind=SwapKind::Label
                        class="text-muted-foreground flex min-w-0 text-xs"
                        content_class="max-w-full min-w-0 whitespace-normal"
                    >
                        {move || sent_line.get()}
                    </Swap>
                </Show>
            </AnimatedSize>
            <ModalFooter>
                <ModalCloseButton variant=ButtonVariant::Ghost>"Cancel"</ModalCloseButton>
                <ActionButton
                    r#type="submit"
                    state=action.state()
                    idle_icon=|| view! { <SendIcon /> }
                    labels=SEND_LABELS
                />
            </ModalFooter>
        </form>
    }
}

/// Inviting someone with a role whose permissions can be changed one by
/// one, with a way back to the role's own.
#[component]
pub fn Modal06() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open the access dialog" size=ModalSize::Md>
            <ManageAccess />
        </ModalPreview>
    }
}

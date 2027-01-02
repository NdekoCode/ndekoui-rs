use std::borrow::Cow;

use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{InfoIcon, RotateCcwIcon, SendIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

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

#[derive(Clone)]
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

fn hint_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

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

fn hint_tone_of(has_error: bool) -> Look {
    if has_error {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn normalized_of(email: &str) -> String {
    let trimmed = email.trim();
    trimmed.to_lowercase()
}

struct PermissionRow {
    key: Key,
    label: &'static str,
    line: &'static str,
    checked: bool,
    on_checked_change: EventHandler<bool>,
}

component!(PermissionRow);

impl PermissionRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            line: "",
            checked: false,
            on_checked_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn on_checked_change(mut self, on_checked_change: impl Fn(bool) + 'static) -> Self {
        self.on_checked_change = Callback::new(on_checked_change);
        self
    }
}

impl RenderOnce for PermissionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            line,
            checked,
            on_checked_change,
            ..
        } = self;

        let switch_id = use_id(window, cx);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .py_1p5(),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .r#for(switch_id.clone())
                            .child(label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(line),
                    ),
            )
            .child(
                Switch::new()
                    .id(switch_id)
                    .checked(checked)
                    .on_checked_change(move |event| on_checked_change.call(event)),
            )
    }
}

struct ManageAccess {
    key: Key,
}

component!(ManageAccess);

impl ManageAccess {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ManageAccess {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let email = use_signal(window, cx, String::new);
        let role = use_signal(window, cx, || "editor");
        let permissions = use_signal(window, cx, || EDITOR_PRESET);
        let error = use_signal(window, cx, || None::<&'static str>);
        let sent_line = use_signal(window, cx, || None::<String>);
        let action = use_timed_action(window, cx);
        let email_id = use_id(window, cx);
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
        let own_hint_look = cn([hint_look(), hint_tone_of(has_error)]);
        let reset_label = format!("Reset to {role_label}");
        let role_line = format!("Set by the {role_label} role");
        let change_email = {
            let email = email.clone();
            let error = error.clone();
            move |next_email: String| {
                email.set(next_email);
                error.set(None);
            }
        };
        let change_role = {
            let permissions = permissions.clone();
            let role = role.clone();
            move |next_role: &'static str| {
                role.set(next_role);
                permissions.set(preset_of(next_role));
            }
        };
        let reset_permissions = {
            let permissions = permissions.clone();
            move |_| {
                let picked_role = *role.peek();
                permissions.set(preset_of(picked_role));
            }
        };
        let send = {
            let action = action.clone();
            let email = email.clone();
            move |_: FormEvent| {
                prevent_default();
                let address = normalized_of(&email.peek());
                if !is_email(&address) {
                    error.set(Some(INVALID_HINT));
                    return;
                }
                let line = format!("Invitation sent to {address} as {role_label}");
                action.run({
                    let email = email.clone();
                    let sent_line = sent_line.clone();
                    move || {
                        sent_line.set(Some(line));
                        email.set(String::new());
                    }
                });
            }
        };
        control::form(
            send,
            div()
                .look(Look::new().flex().flex_col().gap_5())
                .child(
                    ModalHeader::new()
                        .child(ModalTitle::new().child("Manage access"))
                        .child(
                            ModalDescription::new()
                                .child("Invite someone and choose exactly what they can do"),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            html::label()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .r#for(email_id.clone())
                                .child("E-mail address"),
                        )
                        .child(
                            Input::new()
                                .id(email_id)
                                .r#type("email")
                                .placeholder("name@company.com")
                                .value(email.to_string())
                                .aria_invalid(has_error)
                                .on_value_change(change_email),
                        )
                        .child(
                            div()
                                .look(own_hint_look)
                                .child(InfoIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
                                .child(
                                    Swap::new()
                                        .swap_key(hint)
                                        .kind(SwapKind::Label)
                                        .content(move || hint),
                                ),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Role"),
                        )
                        .child(
                            ChoiceSegments::new(ROLE_OPTIONS)
                                .label("Role")
                                .value(current_role)
                                .on_value_change(change_role),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_h_7()
                                        .items_center()
                                        .justify_between()
                                        .gap_3(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Permissions"),
                                )
                                .child(
                                    Swap::new()
                                        .swap_key(permissions_key)
                                        .kind(SwapKind::Label)
                                        .content(move || {
                                            Roots::new()
                                                .when(is_custom, |parent| {
                                                    parent.child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .items_center()
                                                                    .gap_1(),
                                                            )
                                                            .child(
                                                                Chip::new()
                                                                    .color(theme().warning)
                                                                    .child("Custom"),
                                                            )
                                                            .child(
                                                                Button::new()
                                                                    .look(Look::new().text_color(
                                                                        theme().muted_foreground,
                                                                    ))
                                                                    .variant(ButtonVariant::Ghost)
                                                                    .size(ButtonSize::Sm)
                                                                    .on_click(
                                                                        reset_permissions.clone(),
                                                                    )
                                                                    .child(RotateCcwIcon::new())
                                                                    .child(reset_label.clone()),
                                                            ),
                                                    )
                                                })
                                                .when(!is_custom, |parent| {
                                                    parent.child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(role_line.clone()),
                                                    )
                                                })
                                        }),
                                ),
                        )
                        .children(PERMISSIONS.iter().map(|permission| {
                            PermissionRow::new()
                                .key(permission.label)
                                .label(permission.label)
                                .line(permission.line)
                                .checked(current_permissions.allows(permission.id))
                                .on_checked_change({
                                    let permissions = permissions.clone();
                                    move |is_checked: bool| {
                                        permissions.write().set(permission.id, is_checked);
                                    }
                                })
                        })),
                )
                .child(AnimatedSize::new().when(has_sent_line, |parent| {
                    parent.child(
                        Swap::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .min_w_0()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .swap_key(sent_key)
                            .kind(SwapKind::Label)
                            .content_look(Look::new().max_w_full().min_w_0().whitespace_normal())
                            .content(move || sent_text.clone()),
                    )
                }))
                .child(
                    ModalFooter::new()
                        .child(
                            ModalCloseButton::new()
                                .variant(ButtonVariant::Ghost)
                                .child("Cancel"),
                        )
                        .child(
                            ActionButton::new(action.state(), SEND_LABELS)
                                .r#type("submit")
                                .idle_icon(|| SendIcon::new().into_any_element()),
                        ),
                ),
        )
    }
}

fn manage_access(_: ()) -> AnyElement {
    ManageAccess::new().into_any_element()
}

pub struct Modal06 {
    key: Key,
}

component!(Modal06);
ndekoui_gpui::default_new!(Modal06);

#[allow(dead_code)]
impl Modal06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(manage_access)
            .trigger_label("Open the access dialog")
            .size(ModalSize::Md)
    }
}

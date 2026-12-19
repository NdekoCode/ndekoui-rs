use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon, TriangleAlertIcon};
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_dioxus::use_id;

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::wash::Wash;

use super::data::{Access, Environment, NAME_MAX_LENGTH};
use super::session::{CreateStatus, KeysAction, KeysState, Secret};
use super::settings_frame::{ErrorLine, described_by_of};

const ENVIRONMENTS: [Environment; 2] = [Environment::Live, Environment::Test];

const ACCESSES: [Access; 2] = [Access::Full, Access::Read];

/// What the top of the card shows, the form or the secret made with it: a slot that leaves keeps
/// the last content it showed, as the React item keeps the last element of a key.
#[derive(Clone, PartialEq)]
struct SlotContent {
    key: &'static str,
    element: Element,
}

fn key_of_content(content: &SlotContent) -> &'static str {
    content.key
}

fn environment_segments() -> Vec<Segment> {
    ENVIRONMENTS
        .iter()
        .map(|environment| Segment::new(environment.value(), environment.label()))
        .collect()
}

fn access_segments() -> Vec<Segment> {
    ACCESSES
        .iter()
        .map(|access| Segment::new(access.value(), access.label()))
        .collect()
}

fn environment_from(value: &str) -> Option<Environment> {
    let found = ENVIRONMENTS
        .iter()
        .find(|environment| environment.value() == value);
    found.copied()
}

fn access_from(value: &str) -> Option<Access> {
    let found = ACCESSES.iter().find(|access| access.value() == value);
    found.copied()
}

fn environment_line_of(environment: Environment) -> &'static str {
    match environment {
        Environment::Live => "Reaches your real data and is billed",
        Environment::Test => "Reaches a sandbox and costs nothing",
    }
}

fn create_labels() -> MorphLabels {
    MorphLabels::new("Create key", "Creating", "Created")
}

fn morph_of(status: CreateStatus) -> MorphState {
    if status == CreateStatus::Creating {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn is_form_status(status: CreateStatus) -> bool {
    let is_editing = status == CreateStatus::Editing;
    let is_creating = status == CreateStatus::Creating;
    is_editing || is_creating
}

fn shown_secret_of(state: &KeysState) -> Option<Secret> {
    if state.status != CreateStatus::Revealed {
        return None;
    }
    state.secret.clone()
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy key"
}

#[component]
fn KeyForm(
    state: KeysState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<KeysAction>,
    on_submit: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let name_id = use_id();
    let label_for = name_id.clone();
    let error_id = use_id();
    let draft = &state.draft;
    let is_creating = state.status == CreateStatus::Creating;
    let has_error = state.name_error.is_some();
    let described_by = described_by_of(has_error, &error_id);
    let environment_value = draft.environment.value();
    let access_value = draft.access.value();
    let environment_line = environment_line_of(draft.environment);
    let max_length = NAME_MAX_LENGTH.to_string();
    let is_submit_pressed = pressed == Some("submit");
    let submit_class = pressed_solid_of(is_submit_pressed);
    let pick_environment = move |value: String| {
        let Some(environment) = environment_from(&value) else {
            return;
        };
        on_action.call(KeysAction::EnvironmentPicked { environment });
    };
    let pick_access = move |value: String| {
        let Some(access) = access_from(&value) else {
            return;
        };
        on_action.call(KeysAction::AccessPicked { access });
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_submit.call(());
    };
    let close_on_escape = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key != "Escape" {
            return;
        }
        event.prevent_default();
        on_close.call(());
    };
    rsx! {
        form {
            novalidate: true,
            onsubmit: submit,
            onkeydown: close_on_escape,
            class: "bg-foreground/[0.025] flex flex-col gap-4 p-4",
            div { class: "flex flex-col gap-1.5",
                Label { r#for: label_for, "Name" }
                Input {
                    id: name_id,
                    "data-key-name": "true",
                    maxlength: max_length,
                    autocomplete: "off",
                    "spellcheck": "false",
                    placeholder: "Where the key is used",
                    readonly: is_creating,
                    aria_invalid: "{has_error}",
                    "aria-describedby": described_by,
                    value: draft.name.clone(),
                    on_value_change: move |value: String| on_action.call(KeysAction::Named { value }),
                    class: "@lg:max-w-80",
                }
                ErrorLine {
                    id: error_id,
                    error: state.name_error.clone(),
                    attempts: state.attempts,
                }
            }
            div { class: "flex flex-wrap gap-x-8 gap-y-4",
                div { class: "flex flex-col gap-1.5",
                    span { class: "text-[13px] leading-none font-medium", "Environment" }
                    Segments {
                        value: environment_value,
                        segments: environment_segments(),
                        label: "Environment",
                        on_value_change: pick_environment,
                        class: "w-fit",
                    }
                    span { class: "text-muted-foreground flex text-xs",
                        Swap { swap_key: environment_value, "{environment_line}" }
                    }
                }
                div { class: "flex flex-col gap-1.5",
                    span { class: "text-[13px] leading-none font-medium", "Access" }
                    Segments {
                        value: access_value,
                        segments: access_segments(),
                        label: "Access",
                        on_value_change: pick_access,
                        class: "w-fit",
                    }
                }
            }
            div { class: "flex flex-wrap items-center justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    disabled: is_creating,
                    onclick: move |_| on_close.call(()),
                    "Cancel"
                }
                MorphButton {
                    r#type: "submit",
                    state: morph_of(state.status),
                    labels: create_labels(),
                    class: submit_class,
                }
            }
        }
    }
}

/// Waits on the person until they hide it, so it wears the warning wash while it is there.
#[component]
fn SecretPanel(
    secret: Secret,
    #[props(!optional)] pressed: Option<&'static str>,
    on_copy: EventHandler<()>,
    on_hide: EventHandler<()>,
) -> Element {
    let is_copied = secret.is_copied;
    let copied_key = is_copied.to_string();
    let copy_label = copy_label_of(is_copied);
    let heading = format!("Copy the key for {} now.", secret.name);
    let is_copy_pressed = pressed == Some("copy");
    let copy_class = pressed_solid_of(is_copy_pressed);
    let is_hide_pressed = pressed == Some("hide");
    let hide_class = pressed_quiet_of(is_hide_pressed);
    rsx! {
        div { class: "relative isolate flex flex-col gap-3 p-4",
            Wash { color: "var(--warning)" }
            p { class: "flex items-start gap-2 text-[13px] text-pretty",
                TriangleAlertIcon { class: "text-warning-foreground mt-0.5 size-4 shrink-0" }
                span {
                    span { class: "font-medium", "{heading}" }
                    " It is shown once: after you hide it, only its last four characters stay."
                }
            }
            div { class: "bg-foreground/[0.05] flex flex-wrap items-center gap-2 rounded-lg p-1.5 ps-3",
                code { class: "min-w-0 flex-1 basis-48 font-mono text-[13px] break-all select-all",
                    "{secret.value}"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    "data-secret-copy": "true",
                    onclick: move |_| on_copy.call(()),
                    class: copy_class,
                    Swap { swap_key: copied_key,
                        if is_copied {
                            CheckIcon {}
                        }
                        if !is_copied {
                            CopyIcon {}
                        }
                    }
                    AnimatedSize {
                        r#as: AnimatedSizeAs::Span,
                        axis: SizeAxis::Width,
                        content_class: "relative flex",
                        Swap { swap_key: copy_label, "{copy_label}" }
                    }
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-x-4 gap-y-2",
                p { class: "text-muted-foreground text-xs",
                    "A sample key: it opens nothing in this preview"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_hide.call(()),
                    class: hide_class,
                    "Hide key"
                }
            }
        }
    }
}

/// One slot, entering, at rest or leaving.
#[component]
fn SlotRow(content: SlotContent, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content.element}
        }
    }
}

/// The top of the card grows into the form, the form gives way to the secret, then it all folds
/// away.
#[component]
pub fn CreateSlot(
    state: KeysState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<KeysAction>,
    on_submit: EventHandler<()>,
    on_close: EventHandler<()>,
    on_copy: EventHandler<()>,
    on_hide: EventHandler<()>,
) -> Element {
    let is_form = is_form_status(state.status);
    let secret = shown_secret_of(&state);
    let mut contents = Vec::new();
    if is_form {
        let form = rsx! {
            KeyForm {
                state: state.clone(),
                pressed,
                on_action,
                on_submit,
                on_close,
            }
        };
        contents.push(SlotContent {
            key: "form",
            element: form,
        });
    }
    if let Some(secret) = secret {
        let panel = rsx! {
            SecretPanel {
                secret,
                pressed,
                on_copy,
                on_hide,
            }
        };
        contents.push(SlotContent {
            key: "secret",
            element: panel,
        });
    }
    let list = use_presence_list(&contents, key_of_content, PresenceMode::PopLayout);
    let rows = list.rows();
    rsx! {
        AnimatedSize { content_class: "relative",
            for row in rows {
                SlotRow {
                    key: "{row.key}",
                    content: row.item,
                    presence: row.presence,
                }
            }
        }
    }
}

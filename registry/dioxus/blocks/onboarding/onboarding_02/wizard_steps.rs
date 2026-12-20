use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MailIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::{LABEL_RECIPE, Label};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::segments::{Segment, Segments};

use super::data::{Fields, ROLES, Role, SOURCES, SourceId, URL_PREFIX};
use super::session::{TextField, WizardAction};
use super::validate::{Errors, FieldName, is_separator};

/// A tray inside the card, tinted when its source is the one picked. The
/// whole tray answers the press.
const CHOICE: &str = "bg-foreground/[0.04] has-data-checked:bg-primary/[0.08] relative flex items-center gap-3 rounded-lg p-3 transition-[background-color,scale] duration-150";

/// Someone invited has not joined yet: a dashed slot with an envelope,
/// since nobody is there.
const INVITED: &str = "hairline-border border-foreground/25 flex h-7 max-w-full items-center gap-1.5 rounded-full border-dashed ps-2.5 pe-0.5 text-xs transition-opacity duration-200 starting:opacity-0";

const REMOVE: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.08] text-muted-foreground hover:text-foreground flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-full transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const LONE_ERROR: &str = "text-destructive-ink text-xs transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-0.5 starting:opacity-0";

/// The message of `field` while the field is at fault.
fn error_of(errors: &Errors, field: FieldName) -> Option<String> {
    let message = errors.get(&field)?;
    Some(message.clone())
}

/// The error of a field, drawn anew at each refused try: `attempts` counts
/// the refused entries.
#[component]
fn RefusedError(message: Option<String>, attempts: u32) -> Element {
    let Some(message) = message else {
        return rsx! {};
    };
    rsx! {
        for attempt in [attempts] {
            FieldError { key: "{attempt}", matching: ErrorMatch::Always, "{message}" }
        }
    }
}

/// The name of the workspace and the address that follows it.
#[component]
pub fn WorkspaceStep(
    fields: Fields,
    errors: Errors,
    attempts: u32,
    on_action: EventHandler<WizardAction>,
) -> Element {
    let name_error = error_of(&errors, FieldName::Name);
    let slug_error = error_of(&errors, FieldName::Slug);
    let has_name_error = name_error.is_some();
    let has_slug_error = slug_error.is_some();
    let name = fields.name.clone();
    let slug = fields.slug.clone();
    let type_name = move |value: String| {
        on_action.call(WizardAction::Typed(TextField::Name, value));
    };
    let type_slug = move |value: String| {
        on_action.call(WizardAction::Typed(TextField::Slug, value));
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            Field { invalid: has_name_error,
                FieldLabel { "Workspace name" }
                Input {
                    "data-field": "name",
                    autocomplete: "organization",
                    placeholder: "The name of your company or team",
                    value: name,
                    on_value_change: type_name,
                }
                RefusedError { message: name_error, attempts }
            }
            Field { invalid: has_slug_error,
                FieldLabel { "Workspace address" }
                div { class: "flex items-center gap-2",
                    span { class: "text-muted-foreground shrink-0 text-[13px]", "{URL_PREFIX}" }
                    Input {
                        "data-field": "slug",
                        autocomplete: "off",
                        autocapitalize: "none",
                        "spellcheck": "false",
                        placeholder: "your-workspace",
                        value: slug,
                        on_value_change: type_slug,
                    }
                }
                RefusedError { message: slug_error, attempts }
                if !has_slug_error {
                    FieldDescription { "It follows the name until you change it" }
                }
            }
        }
    }
}

/// The first source carries the mark the focus goes to when no source is
/// picked.
fn field_mark_of(index: usize) -> Option<&'static str> {
    if index == 0 {
        return Some("source");
    }
    None
}

fn described_by_of(has_error: bool, error_id: &str) -> Option<String> {
    if has_error {
        return Some(error_id.to_string());
    }
    None
}

/// The value of the radio group: nothing picked is an empty value.
fn picked_value_of(fields: &Fields) -> String {
    let source = fields.source.unwrap_or_default();
    source.to_string()
}

fn choice_class_of(pressed: Option<&'static str>, id: SourceId) -> String {
    let press = format!("source-{id}");
    let is_pressed = pressed == Some(press.as_str());
    cn(&[CHOICE, pressed_quiet_of(is_pressed)])
}

/// The sources to pick from, then the name of the connection.
#[component]
pub fn SourceStep(
    fields: Fields,
    errors: Errors,
    attempts: u32,
    pressed: Option<&'static str>,
    on_action: EventHandler<WizardAction>,
) -> Element {
    let group_id = use_id();
    let error_id = format!("{group_id}-error");
    let source_error = error_of(&errors, FieldName::Source);
    let connection_error = error_of(&errors, FieldName::Connection);
    let has_source_error = source_error.is_some();
    let has_connection_error = connection_error.is_some();
    let described_by = described_by_of(has_source_error, &error_id);
    let picked = picked_value_of(&fields);
    let connection = fields.connection.clone();
    let pick = move |value: String| {
        let source = SOURCES.iter().find(|candidate| candidate.id == value);
        if let Some(source) = source {
            on_action.call(WizardAction::SourcePicked(source.id));
        }
    };
    let type_connection = move |value: String| {
        on_action.call(WizardAction::Typed(TextField::Connection, value));
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "flex flex-col gap-2",
                RadioGroup {
                    "aria-label": "Data source",
                    "aria-describedby": described_by,
                    value: picked,
                    on_value_change: pick,
                    class: "grid-cols-1 gap-2 @md:grid-cols-2",
                    for (index, source) in SOURCES.iter().enumerate() {
                        div {
                            key: "{source.id}",
                            class: choice_class_of(pressed, source.id),
                            RadioGroupItem {
                                id: "{group_id}-{source.id}",
                                value: source.id,
                                "data-field": field_mark_of(index),
                                class: "order-1 after:absolute after:inset-0 after:rounded-lg",
                            }
                            BrandTile { brand: source.brand, size: BrandTileSize::Lg }
                            div { class: "flex min-w-0 flex-1 flex-col gap-1",
                                Label { r#for: "{group_id}-{source.id}", "{source.name}" }
                                p { class: "text-muted-foreground text-xs", "{source.kind}" }
                            }
                        }
                    }
                }
                if let Some(message) = source_error {
                    for attempt in [attempts] {
                        p {
                            key: "{attempt}",
                            id: "{error_id}",
                            class: LONE_ERROR,
                            "{message}"
                        }
                    }
                }
            }
            Field { invalid: has_connection_error,
                FieldLabel { "Connection name" }
                Input {
                    "data-field": "connection",
                    autocomplete: "off",
                    value: connection,
                    on_value_change: type_connection,
                }
                RefusedError { message: connection_error, attempts }
            }
        }
    }
}

/// A space, a comma or a semicolon ends an address as it is typed.
fn ends_an_address(value: &str) -> bool {
    let last = value.chars().next_back();
    last.is_some_and(is_separator)
}

fn is_box_empty_of(fields: &Fields) -> bool {
    let draft = fields.invite_draft.trim();
    draft.is_empty()
}

fn segment_of(role: &Role) -> Segment {
    Segment::new(role.value, role.label)
}

fn role_segments() -> Vec<Segment> {
    let segments = ROLES.iter().map(segment_of);
    segments.collect()
}

/// The addresses to invite, as chips, and the role they join with.
#[component]
pub fn TeamStep(
    fields: Fields,
    errors: Errors,
    attempts: u32,
    pressed: Option<&'static str>,
    on_action: EventHandler<WizardAction>,
    on_remove_invite: EventHandler<String>,
) -> Element {
    let invites_error = error_of(&errors, FieldName::Invites);
    let has_invites_error = invites_error.is_some();
    let has_invites = !fields.invites.is_empty();
    let is_box_empty = is_box_empty_of(&fields);
    let is_add_pressed = pressed == Some("add-invite");
    let add_class = cn(&["shrink-0", pressed_quiet_of(is_add_pressed)]);
    let draft = fields.invite_draft.clone();
    let role = fields.role.to_string();
    let type_address = move |value: String| {
        let is_ended = ends_an_address(&value);
        on_action.call(WizardAction::Typed(TextField::InviteDraft, value));
        if is_ended {
            on_action.call(WizardAction::InviteCommitted);
        }
    };
    // Enter adds what the box holds. On an empty box it is left alone, and
    // goes on to the next step.
    let add_on_enter = move |event: KeyboardEvent| {
        let is_enter = event.key() == Key::Enter;
        if !is_enter || is_box_empty {
            return;
        }
        event.prevent_default();
        on_action.call(WizardAction::InviteCommitted);
    };
    let change_role = move |value: String| {
        let role = ROLES.iter().find(|candidate| candidate.value == value);
        if let Some(role) = role {
            on_action.call(WizardAction::RolePicked(role.value));
        }
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            Field { invalid: has_invites_error,
                FieldLabel { "Email addresses" }
                div { class: "flex items-center gap-2",
                    Input {
                        "data-field": "invites",
                        inputmode: "email",
                        autocomplete: "off",
                        autocapitalize: "none",
                        "spellcheck": "false",
                        placeholder: "name@company.com",
                        value: draft,
                        on_value_change: type_address,
                        onkeydown: add_on_enter,
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| on_action.call(WizardAction::InviteCommitted),
                        class: add_class,
                        "Add"
                    }
                }
                RefusedError { message: invites_error, attempts }
                if !has_invites_error {
                    FieldDescription { "Press Enter after each address, or paste several at once" }
                }
            }
            div { class: "flex min-h-7 items-center",
                if has_invites {
                    ul {
                        "aria-label": "People to invite",
                        class: "flex min-w-0 flex-wrap gap-1.5",
                        {
                            fields
                                .invites
                                .iter()
                                .map(|address| {
                                    let removed = address.clone();
                                    rsx! {
                                        li { key: "{address}", class: INVITED,
                                            MailIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                                            span { class: "min-w-0 truncate", "{address}" }
                                            button {
                                                r#type: "button",
                                                "aria-label": "Remove {address}",
                                                onclick: move |_| on_remove_invite.call(removed.clone()),
                                                class: REMOVE,
                                                XIcon { class: "size-3.5" }
                                            }
                                        }
                                    }
                                })
                        }
                    }
                } else {
                    p { class: "text-muted-foreground text-xs", "Nobody is invited yet" }
                }
            }
            div { class: "flex flex-col items-start gap-1.5",
                p { class: LABEL_RECIPE, "They join as" }
                Segments {
                    value: role,
                    segments: role_segments(),
                    on_value_change: change_role,
                    label: "Role of the people you invite",
                }
            }
        }
    }
}

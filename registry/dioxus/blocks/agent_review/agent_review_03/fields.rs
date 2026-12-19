use dioxus::prelude::*;
use ndekoui_dioxus::json::JsonValue;
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::json_view::JsonView;

use super::data::{ExtractField, FIELDS, FieldId, FieldType, is_low_confidence};
use super::session::{ExtractState, ReviewStatus, review_of, value_of};

const ROW_BUTTON: &str = "focus-visible:ring-ring/25 flex min-h-11 w-full cursor-pointer items-center gap-3 rounded-lg px-2 py-1.5 text-start outline-none focus-visible:ring-[3px]";

const DRAFT_FIELD: &str = "bg-card hairline-ring ring-foreground/15 focus-visible:ring-ring/25 dark:bg-foreground/[0.04] h-7 min-w-0 flex-1 rounded-md px-2 text-base outline-none focus-visible:ring-[3px] md:text-[13px]";

fn review_word_of(review: ReviewStatus) -> &'static str {
    match review {
        ReviewStatus::Pending => "Needs a look",
        ReviewStatus::Confirmed => "Confirmed",
        ReviewStatus::Edited => "Edited",
    }
}

fn confidence_variant_of(field: &ExtractField, review: ReviewStatus) -> BadgeVariant {
    let is_settled = review != ReviewStatus::Pending;
    let is_unsure = is_low_confidence(field) && !is_settled;
    if is_unsure {
        return BadgeVariant::Warning;
    }
    BadgeVariant::Success
}

fn chip_text_of(field: &ExtractField, review: ReviewStatus) -> String {
    let is_settled = review != ReviewStatus::Pending;
    let is_answered = is_low_confidence(field) && is_settled;
    if is_answered {
        return review_word_of(review).to_string();
    }
    format!("{}%", field.confidence)
}

fn row_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-primary/10";
    }
    "hover:bg-foreground/[0.04]"
}

fn needs_look_of(field: &ExtractField, review: ReviewStatus) -> bool {
    let is_pending = review == ReviewStatus::Pending;
    is_low_confidence(field) && is_pending
}

/// Whether the demonstration presses the Confirm of the field `id`.
fn is_confirm_of(pressed: Option<&'static str>, id: FieldId) -> bool {
    let Some(control) = pressed else {
        return false;
    };
    control.strip_prefix("confirm-") == Some(id.key())
}

fn trimmed_of(draft: Option<&String>) -> String {
    let Some(draft) = draft else {
        return String::new();
    };
    draft.trim().to_string()
}

/// Closes the field and keeps its value, unless it is blank.
fn save_draft(
    mut draft: Signal<Option<String>>,
    id: FieldId,
    on_edit: EventHandler<(FieldId, String)>,
) {
    let current = draft();
    let next = trimmed_of(current.as_ref());
    draft.set(None);
    if next.is_empty() {
        return;
    }
    on_edit.call((id, next));
}

/// What a flagged field shows: why it is flagged, and its confirm and edit controls.
#[component]
fn FlaggedBody(
    field: &'static ExtractField,
    value: String,
    is_pressed: bool,
    on_confirm: EventHandler<FieldId>,
    on_edit: EventHandler<(FieldId, String)>,
) -> Element {
    let mut draft = use_signal(|| None::<String>);
    let draft_text = draft();
    let is_editing = draft_text.is_some();
    let draft_text = draft_text.unwrap_or_default();
    let confirm_class = pressed_solid_of(is_pressed);
    let id = field.id;
    let edit_value = value.clone();
    // The field takes the focus as it opens.
    let focus_on_mount = move |event: MountedEvent| {
        spawn(async move {
            let _ = event.set_focus(true).await;
        });
    };
    let handle_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Enter {
            save_draft(draft, id, on_edit);
        }
        if key == Key::Escape {
            draft.set(None);
        }
    };

    rsx! {
        div { class: "flex flex-col gap-2 px-2 pb-2",
            p { class: "text-warning-foreground text-xs", {field.reason} }
            if !is_editing {
                div { class: "flex items-center gap-2",
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        onclick: move |_| on_confirm.call(id),
                        class: confirm_class,
                        "Confirm {value}"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| draft.set(Some(edit_value.clone())),
                        "Edit"
                    }
                }
            }
            if is_editing {
                div { class: "flex items-center gap-2",
                    input {
                        value: "{draft_text}",
                        "aria-label": "{field.label}, corrected value",
                        oninput: move |event| draft.set(Some(event.value())),
                        onkeydown: handle_keys,
                        onmounted: focus_on_mount,
                        class: DRAFT_FIELD,
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        onclick: move |_| save_draft(draft, id, on_edit),
                        "Save"
                    }
                }
            }
        }
    }
}

/// A field read from the document: its row lights with its box on the
/// page, and a value read with low confidence opens what a person decides.
#[component]
fn FieldRow(
    field: &'static ExtractField,
    presence: PresenceRow,
    review: ReviewStatus,
    value: String,
    is_active: bool,
    is_pressed: bool,
    on_point: EventHandler<Option<FieldId>>,
    on_pick: EventHandler<FieldId>,
    on_confirm: EventHandler<FieldId>,
    on_edit: EventHandler<(FieldId, String)>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let id = field.id;
    let needs_look = needs_look_of(field, review);
    let chip_text = chip_text_of(field, review);
    let variant = confidence_variant_of(field, review);
    let tone_class = cn(&[
        "rounded-lg transition-colors duration-150",
        row_tone_of(is_active),
    ]);

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: tone_class,
                button {
                    r#type: "button",
                    "data-row": id.key(),
                    onmouseenter: move |_| on_point.call(Some(id)),
                    onmouseleave: move |_| on_point.call(None),
                    onfocus: move |_| on_point.call(Some(id)),
                    onblur: move |_| on_point.call(None),
                    onclick: move |_| on_pick.call(id),
                    class: ROW_BUTTON,
                    span { class: "flex min-w-0 flex-1 flex-col leading-tight",
                        span { class: "text-muted-foreground text-xs", {field.label} }
                        span { class: "truncate text-[13px] font-medium tabular-nums",
                            "{value}"
                        }
                    }
                    Badge { variant,
                        Swap {
                            swap_key: chip_text.clone(),
                            class: "tabular-nums",
                            "{chip_text}"
                        }
                    }
                }
                Fold { open: needs_look,
                    FlaggedBody {
                        field,
                        value: value.clone(),
                        is_pressed,
                        on_confirm,
                        on_edit,
                    }
                }
            }
        }
    }
}

fn read_fields_of(state: &ExtractState) -> Vec<&'static ExtractField> {
    FIELDS.iter().take(state.shown).collect()
}

/// The fields read so far, each with its confidence.
#[component]
pub fn FieldList(
    state: ExtractState,
    active_id: Option<FieldId>,
    pressed: Option<&'static str>,
    on_point: EventHandler<Option<FieldId>>,
    on_pick: EventHandler<FieldId>,
    on_confirm: EventHandler<FieldId>,
    on_edit: EventHandler<(FieldId, String)>,
) -> Element {
    let fields = read_fields_of(&state);
    let list = use_presence_list(
        &fields,
        |field: &&'static ExtractField| field.id.key(),
        PresenceMode::Sync,
    );
    let rows = list.rows();

    rsx! {
        ul {
            "aria-label": "Fields read from the document",
            class: "flex flex-col",
            for row in rows {
                FieldRow {
                    key: "{row.key}",
                    field: row.item,
                    presence: row.presence,
                    review: review_of(&state, row.item.id),
                    value: value_of(&state, row.item),
                    is_active: active_id == Some(row.item.id),
                    is_pressed: is_confirm_of(pressed, row.item.id),
                    on_point,
                    on_pick,
                    on_confirm,
                    on_edit,
                }
            }
        }
    }
}

fn typed_value_of(field: &ExtractField, value: String) -> JsonValue {
    if field.kind != FieldType::Number {
        return JsonValue::String(value);
    }
    let number = value.parse::<f64>();
    let number = number.unwrap_or(f64::NAN);
    JsonValue::Number(number)
}

fn member_of(state: &ExtractState, field: &ExtractField) -> (&'static str, JsonValue) {
    let value = value_of(state, field);
    let typed = typed_value_of(field, value);
    (field.id.key(), typed)
}

fn record_of(state: &ExtractState) -> JsonValue {
    let read = FIELDS.iter().take(state.shown);
    let members = read.map(|field| member_of(state, field));
    JsonValue::object(members)
}

/// The fields read so far as the record they become.
#[component]
pub fn JsonPanel(state: ExtractState) -> Element {
    let record = record_of(&state);

    rsx! {
        JsonView { value: record, class: "text-xs" }
    }
}

/// Every field the extraction looks for, with its type.
#[component]
pub fn SchemaPanel() -> Element {
    rsx! {
        ul { "aria-label": "Schema", class: "flex flex-col",
            for field in FIELDS.iter() {
                li {
                    key: "{field.label}",
                    class: "flex h-9 items-center justify-between gap-3 px-2 text-[13px]",
                    code { class: "truncate font-mono text-xs", {field.id.key()} }
                    Badge { variant: BadgeVariant::Secondary, class: "font-mono", {field.kind.name()} }
                }
            }
        }
    }
}

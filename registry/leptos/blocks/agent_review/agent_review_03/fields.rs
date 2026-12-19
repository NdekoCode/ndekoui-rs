use leptos::ev;
use leptos::html::Input;
use leptos::prelude::*;
use ndekoui_leptos::json::JsonValue;
use ndekoui_leptos::motion::{
    PresenceItem, PresenceMode, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

/// What a flagged field shows: why it is flagged, and its confirm and edit controls.
#[component]
fn FlaggedBody(
    field: &'static ExtractField,
    value: Signal<String>,
    is_pressed: Signal<bool>,
    on_confirm: Callback<FieldId>,
    on_edit: Callback<(FieldId, String)>,
) -> impl IntoView {
    let draft = RwSignal::new(None::<String>);
    let is_editing = move || draft.with(Option::is_some);
    let input = NodeRef::<Input>::new();
    let confirm_class = Signal::derive(move || pressed_solid_of(is_pressed.get()).to_string());
    let label = format!("{}, corrected value", field.label);
    // The field takes the focus as it opens.
    Effect::new(move |_| {
        let Some(element) = input.get() else {
            return;
        };
        let _ = element.focus();
    });
    let save = move || {
        let next = draft.with_untracked(|draft| trimmed_of(draft.as_ref()));
        draft.set(None);
        if next.is_empty() {
            return;
        }
        on_edit.run((field.id, next));
    };
    let handle_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Enter" {
            save();
        }
        if key == "Escape" {
            draft.set(None);
        }
    };
    let start_editing = move |_: ev::MouseEvent| {
        let current = value.get_untracked();
        draft.set(Some(current));
    };

    view! {
        <div class="flex flex-col gap-2 px-2 pb-2">
            <p class="text-warning-foreground text-xs">{field.reason}</p>
            <Show when=move || !is_editing()>
                <div class="flex items-center gap-2">
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        on_click=move |_| on_confirm.run(field.id)
                        class=confirm_class
                    >
                        "Confirm "
                        {move || value.get()}
                    </Button>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        on_click=start_editing
                    >
                        "Edit"
                    </Button>
                </div>
            </Show>
            <Show when=is_editing>
                <div class="flex items-center gap-2">
                    <input
                        node_ref=input
                        prop:value=move || draft.get().unwrap_or_default()
                        aria-label=label.clone()
                        on:input=move |event| draft.set(Some(event_target_value(&event)))
                        on:keydown=handle_keys
                        class=DRAFT_FIELD
                    />
                    <Button r#type="button" size=ButtonSize::Sm on_click=move |_| save()>
                        "Save"
                    </Button>
                </div>
            </Show>
        </div>
    }
}

/// A field read from the document: its row lights with its box on the
/// page, and a value read with low confidence opens what a person decides.
#[component]
fn FieldRow(
    field: &'static ExtractField,
    presence: PresenceRow,
    state: Signal<ExtractState>,
    active_id: Signal<Option<FieldId>>,
    pressed: Signal<Option<&'static str>>,
    on_point: Callback<Option<FieldId>>,
    on_pick: Callback<FieldId>,
    on_confirm: Callback<FieldId>,
    on_edit: Callback<(FieldId, String)>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let id = field.id;
    let review = Signal::derive(move || state.with(|state| review_of(state, id)));
    let value = Signal::derive(move || state.with(|state| value_of(state, field)));
    let needs_look = Signal::derive(move || needs_look_of(field, review.get()));
    let chip_text = Signal::derive(move || chip_text_of(field, review.get()));
    let variant = Signal::derive(move || confidence_variant_of(field, review.get()));
    let is_pressed = Signal::derive(move || is_confirm_of(pressed.get(), id));
    let tone_class = move || {
        let is_active = active_id.get() == Some(id);
        cn(&[
            "rounded-lg transition-colors duration-150",
            row_tone_of(is_active),
        ])
    };

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class=tone_class>
                <button
                    type="button"
                    data-row=id.key()
                    on:mouseenter=move |_| on_point.run(Some(id))
                    on:mouseleave=move |_| on_point.run(None)
                    on:focus=move |_| on_point.run(Some(id))
                    on:blur=move |_| on_point.run(None)
                    on:click=move |_| on_pick.run(id)
                    class=ROW_BUTTON
                >
                    <span class="flex min-w-0 flex-1 flex-col leading-tight">
                        <span class="text-muted-foreground text-xs">{field.label}</span>
                        <span class="truncate text-[13px] font-medium tabular-nums">
                            {move || value.get()}
                        </span>
                    </span>
                    <Badge variant=variant>
                        <Swap swap_key=chip_text class="tabular-nums">
                            {move || chip_text.get()}
                        </Swap>
                    </Badge>
                </button>
                <Fold open=needs_look>
                    <FlaggedBody
                        field=field
                        value=value
                        is_pressed=is_pressed
                        on_confirm=on_confirm
                        on_edit=on_edit
                    />
                </Fold>
            </div>
        </li>
    }
}

fn read_fields_of(state: &ExtractState) -> Vec<&'static ExtractField> {
    FIELDS.iter().take(state.shown).collect()
}

/// The fields read so far, each with its confidence.
#[component]
pub fn FieldList(
    state: Signal<ExtractState>,
    active_id: Signal<Option<FieldId>>,
    pressed: Signal<Option<&'static str>>,
    on_point: Callback<Option<FieldId>>,
    on_pick: Callback<FieldId>,
    on_confirm: Callback<FieldId>,
    on_edit: Callback<(FieldId, String)>,
) -> impl IntoView {
    let fields = Memo::new(move |_| state.with(read_fields_of));
    let list = use_presence_list(
        fields,
        |field: &&'static ExtractField| field.id.key(),
        PresenceMode::Sync,
    );
    let row = move |row: PresenceItem<&'static str, &'static ExtractField>| {
        view! {
            <FieldRow
                field=row.item
                presence=row.presence
                state=state
                active_id=active_id
                pressed=pressed
                on_point=on_point
                on_pick=on_pick
                on_confirm=on_confirm
                on_edit=on_edit
            />
        }
    };

    view! {
        <ul aria-label="Fields read from the document" class="flex flex-col">
            <For each=move || list.rows() key=|row| row.key children=row />
        </ul>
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
pub fn JsonPanel(state: Signal<ExtractState>) -> impl IntoView {
    let record = Signal::derive(move || state.with(record_of));

    view! { <JsonView value=record class="text-xs" /> }
}

fn schema_row(field: &'static ExtractField) -> impl IntoView {
    view! {
        <li class="flex h-9 items-center justify-between gap-3 px-2 text-[13px]">
            <code class="truncate font-mono text-xs">{field.id.key()}</code>
            <Badge variant=BadgeVariant::Secondary class="font-mono">
                {field.kind.name()}
            </Badge>
        </li>
    }
}

/// Every field the extraction looks for, with its type.
#[component]
pub fn SchemaPanel() -> impl IntoView {
    let rows = FIELDS.iter().map(schema_row).collect_view();

    view! { <ul aria-label="Schema" class="flex flex-col">{rows}</ul> }
}

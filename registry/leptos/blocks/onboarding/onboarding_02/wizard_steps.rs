use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MailIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::{LABEL_RECIPE, Label};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::segments::{Segment, Segments};

use super::data::{ROLES, Role, SOURCES, Source, URL_PREFIX};
use super::session::{TextField, WizardAction, WizardState};
use super::validate::{FieldName, is_separator};

/// A tray inside the card, tinted when its source is the one picked. The
/// whole tray answers the press.
const CHOICE: &str = "bg-foreground/[0.04] has-data-checked:bg-primary/[0.08] relative flex items-center gap-3 rounded-lg p-3 transition-[background-color,scale] duration-150";

/// Someone invited has not joined yet: a dashed slot with an envelope,
/// since nobody is there.
const INVITED: &str = "hairline-border border-foreground/25 flex h-7 max-w-full items-center gap-1.5 rounded-full border-dashed ps-2.5 pe-0.5 text-xs transition-opacity duration-200 starting:opacity-0";

const REMOVE: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.08] text-muted-foreground hover:text-foreground flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-full transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const LONE_ERROR: &str = "text-destructive-ink text-xs transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-0.5 starting:opacity-0";

/// The message of `field` while the field is at fault.
fn error_of(state: &WizardState, field: FieldName) -> Option<String> {
    let message = state.errors.get(&field)?;
    Some(message.clone())
}

fn error_memo(state: Signal<WizardState>, field: FieldName) -> Memo<Option<String>> {
    Memo::new(move |_| state.with(|state| error_of(state, field)))
}

/// Counts the refused entries: a message that comes back after a new try
/// arrives again.
fn attempts_memo(state: Signal<WizardState>) -> Memo<u32> {
    Memo::new(move |_| state.with(|state| state.attempts))
}

/// The error of a field, drawn anew at each refused try.
#[component]
fn RefusedError(message: Memo<Option<String>>, attempts: Memo<u32>) -> impl IntoView {
    let text = move || message.get().unwrap_or_default();
    move || {
        attempts.track();
        let is_shown = message.with(Option::is_some);
        is_shown.then(|| view! { <FieldError matching=ErrorMatch::Always>{text}</FieldError> })
    }
}

/// The name of the workspace and the address that follows it.
#[component]
pub fn WorkspaceStep(
    state: Signal<WizardState>,
    on_action: Callback<WizardAction>,
) -> impl IntoView {
    let attempts = attempts_memo(state);
    let name_error = error_memo(state, FieldName::Name);
    let slug_error = error_memo(state, FieldName::Slug);
    let has_name_error = Signal::derive(move || name_error.with(Option::is_some));
    let has_slug_error = Signal::derive(move || slug_error.with(Option::is_some));
    let name = Signal::derive(move || state.with(|state| state.fields.name.clone()));
    let slug = Signal::derive(move || state.with(|state| state.fields.slug.clone()));
    let type_name = move |value: String| {
        on_action.run(WizardAction::Typed(TextField::Name, value));
    };
    let type_slug = move |value: String| {
        on_action.run(WizardAction::Typed(TextField::Slug, value));
    };
    view! {
        <div class="flex flex-col gap-4">
            <Field invalid=has_name_error>
                <FieldLabel>"Workspace name"</FieldLabel>
                <Input
                    attr:data-field="name"
                    attr:autocomplete="organization"
                    attr:placeholder="The name of your company or team"
                    value=name
                    on_value_change=type_name
                />
                <RefusedError message=name_error attempts=attempts />
            </Field>
            <Field invalid=has_slug_error>
                <FieldLabel>"Workspace address"</FieldLabel>
                <div class="flex items-center gap-2">
                    <span class="text-muted-foreground shrink-0 text-[13px]">{URL_PREFIX}</span>
                    <Input
                        attr:data-field="slug"
                        attr:autocomplete="off"
                        attr:autocapitalize="none"
                        attr:spellcheck="false"
                        attr:placeholder="your-workspace"
                        value=slug
                        on_value_change=type_slug
                    />
                </div>
                <RefusedError message=slug_error attempts=attempts />
                <Show when=move || !has_slug_error.get()>
                    <FieldDescription>"It follows the name until you change it"</FieldDescription>
                </Show>
            </Field>
        </div>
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
fn picked_value_of(state: &WizardState) -> String {
    let source = state.fields.source.unwrap_or_default();
    source.to_string()
}

fn source_choice(
    source: &'static Source,
    index: usize,
    item_id: String,
    pressed: Signal<Option<&'static str>>,
) -> impl IntoView + use<> {
    let id = source.id;
    let press = format!("source-{id}");
    let class = move || {
        let is_pressed = pressed.get() == Some(press.as_str());
        cn(&[CHOICE, pressed_quiet_of(is_pressed)])
    };
    let label_for = item_id.clone();
    view! {
        <div class=class>
            <RadioGroupItem
                id=item_id
                value=id
                attr:data-field=field_mark_of(index)
                class="order-1 after:absolute after:inset-0 after:rounded-lg"
            />
            <BrandTile brand=source.brand size=BrandTileSize::Lg />
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                <Label attr:r#for=label_for>{source.name}</Label>
                <p class="text-muted-foreground text-xs">{source.kind}</p>
            </div>
        </div>
    }
}

/// The sources to pick from, then the name of the connection.
#[component]
pub fn SourceStep(
    state: Signal<WizardState>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<WizardAction>,
) -> impl IntoView {
    let group_id = StoredValue::new(use_id());
    let error_id = group_id.with_value(|group_id| format!("{group_id}-error"));
    let error_id = StoredValue::new(error_id);
    let attempts = attempts_memo(state);
    let source_error = error_memo(state, FieldName::Source);
    let connection_error = error_memo(state, FieldName::Connection);
    let has_source_error = Signal::derive(move || source_error.with(Option::is_some));
    let has_connection_error = Signal::derive(move || connection_error.with(Option::is_some));
    let picked = Signal::derive(move || state.with(picked_value_of));
    let connection = Signal::derive(move || state.with(|state| state.fields.connection.clone()));
    let described_by = move || {
        let has_error = has_source_error.get();
        error_id.with_value(|error_id| described_by_of(has_error, error_id))
    };
    let pick = move |value: String| {
        let source = SOURCES.iter().find(|candidate| candidate.id == value);
        if let Some(source) = source {
            on_action.run(WizardAction::SourcePicked(source.id));
        }
    };
    let type_connection = move |value: String| {
        on_action.run(WizardAction::Typed(TextField::Connection, value));
    };
    let sources = move || {
        let mut choices = Vec::new();
        for (index, source) in SOURCES.iter().enumerate() {
            let id = source.id;
            let item_id = group_id.with_value(|group_id| format!("{group_id}-{id}"));
            choices.push(source_choice(source, index, item_id, pressed));
        }
        choices
    };
    let lone_error = move || {
        attempts.track();
        let message = source_error.get()?;
        let id = error_id.get_value();
        Some(view! { <p id=id class=LONE_ERROR>{message}</p> })
    };
    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-col gap-2">
                <RadioGroup
                    attr:aria-label="Data source"
                    attr:aria-describedby=described_by
                    value=picked
                    on_value_change=pick
                    class="grid-cols-1 gap-2 @md:grid-cols-2"
                >
                    {sources}
                </RadioGroup>
                {lone_error}
            </div>
            <Field invalid=has_connection_error>
                <FieldLabel>"Connection name"</FieldLabel>
                <Input
                    attr:data-field="connection"
                    attr:autocomplete="off"
                    value=connection
                    on_value_change=type_connection
                />
                <RefusedError message=connection_error attempts=attempts />
            </Field>
        </div>
    }
}

/// A space, a comma or a semicolon ends an address as it is typed.
fn ends_an_address(value: &str) -> bool {
    let last = value.chars().next_back();
    last.is_some_and(is_separator)
}

fn is_box_empty_of(state: &WizardState) -> bool {
    let draft = state.fields.invite_draft.trim();
    draft.is_empty()
}

fn segment_of(role: &Role) -> Segment {
    Segment::new(role.value, role.label)
}

fn role_segments() -> Vec<Segment> {
    let segments = ROLES.iter().map(segment_of);
    segments.collect()
}

/// Someone invited, with the button that takes them off the list.
fn invited_chip(address: String, on_remove: Callback<String>) -> impl IntoView {
    let label = format!("Remove {address}");
    let removed = StoredValue::new(address.clone());
    view! {
        <li class=INVITED>
            <MailIcon class="text-muted-foreground size-3.5 shrink-0" />
            <span class="min-w-0 truncate">{address}</span>
            <button
                type="button"
                aria-label=label
                on:click=move |_| on_remove.run(removed.get_value())
                class=REMOVE
            >
                <XIcon class="size-3.5" />
            </button>
        </li>
    }
}

/// The addresses to invite, as chips, and the role they join with.
#[component]
pub fn TeamStep(
    state: Signal<WizardState>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<WizardAction>,
    on_remove_invite: Callback<String>,
) -> impl IntoView {
    let attempts = attempts_memo(state);
    let invites_error = error_memo(state, FieldName::Invites);
    let has_invites_error = Signal::derive(move || invites_error.with(Option::is_some));
    let draft = Signal::derive(move || state.with(|state| state.fields.invite_draft.clone()));
    let invites = Memo::new(move |_| state.with(|state| state.fields.invites.clone()));
    let has_invites = Signal::derive(move || invites.with(|invites| !invites.is_empty()));
    let role = Signal::derive(move || state.with(|state| state.fields.role.to_string()));
    let add_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("add-invite");
        cn(&["shrink-0", pressed_quiet_of(is_pressed)])
    });
    let type_address = move |value: String| {
        let is_ended = ends_an_address(&value);
        on_action.run(WizardAction::Typed(TextField::InviteDraft, value));
        if is_ended {
            on_action.run(WizardAction::InviteCommitted);
        }
    };
    // Enter adds what the box holds. On an empty box it is left alone, and
    // goes on to the next step.
    let add_on_enter = move |event: ev::KeyboardEvent| {
        let is_enter = event.key() == "Enter";
        let is_box_empty = state.with_untracked(is_box_empty_of);
        if !is_enter || is_box_empty {
            return;
        }
        event.prevent_default();
        on_action.run(WizardAction::InviteCommitted);
    };
    let change_role = move |value: String| {
        let role = ROLES.iter().find(|candidate| candidate.value == value);
        if let Some(role) = role {
            on_action.run(WizardAction::RolePicked(role.value));
        }
    };
    let nobody = || view! { <p class="text-muted-foreground text-xs">"Nobody is invited yet"</p> };
    view! {
        <div class="flex flex-col gap-4">
            <Field invalid=has_invites_error>
                <FieldLabel>"Email addresses"</FieldLabel>
                <div class="flex items-center gap-2">
                    <Input
                        attr:data-field="invites"
                        attr:inputmode="email"
                        attr:autocomplete="off"
                        attr:autocapitalize="none"
                        attr:spellcheck="false"
                        attr:placeholder="name@company.com"
                        value=draft
                        on_value_change=type_address
                        on:keydown=add_on_enter
                    />
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        on_click=move |_| on_action.run(WizardAction::InviteCommitted)
                        class=add_class
                    >
                        "Add"
                    </Button>
                </div>
                <RefusedError message=invites_error attempts=attempts />
                <Show when=move || !has_invites_error.get()>
                    <FieldDescription>
                        "Press Enter after each address, or paste several at once"
                    </FieldDescription>
                </Show>
            </Field>
            <div class="flex min-h-7 items-center">
                <Show when=move || has_invites.get() fallback=nobody>
                    <ul aria-label="People to invite" class="flex min-w-0 flex-wrap gap-1.5">
                        <For
                            each=move || invites.get()
                            key=|address: &String| address.clone()
                            let:address
                        >
                            {invited_chip(address, on_remove_invite)}
                        </For>
                    </ul>
                </Show>
            </div>
            <div class="flex flex-col items-start gap-1.5">
                <p class=LABEL_RECIPE>"They join as"</p>
                <Segments
                    value=role
                    segments=role_segments()
                    on_value_change=change_role
                    label="Role of the people you invite"
                />
            </div>
        </div>
    }
}

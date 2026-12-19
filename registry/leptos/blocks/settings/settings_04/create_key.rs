use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon, TriangleAlertIcon};
use ndekoui_leptos::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_leptos::use_id;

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

/// What the top of the card shows: the form, or the secret made with it.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Form,
    Secret,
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

fn slots_of(state: &KeysState) -> Vec<Slot> {
    if is_form_status(state.status) {
        return vec![Slot::Form];
    }
    let has_secret = shown_secret_of(state).is_some();
    if has_secret {
        return vec![Slot::Secret];
    }
    Vec::new()
}

/// The secret shown, or the last one while its panel fades away.
fn kept_secret_of(current: Option<Secret>, last: Option<&Secret>) -> Secret {
    if let Some(secret) = current {
        return secret;
    }
    if let Some(kept) = last {
        return kept.clone();
    }
    Secret {
        key_id: String::new(),
        name: String::new(),
        value: String::new(),
        is_copied: false,
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy key"
}

fn copy_icon_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon /> }.into_any();
    }
    view! { <CopyIcon /> }.into_any()
}

fn is_pressed(pressed: Signal<Option<&'static str>>, control: &str) -> bool {
    pressed.get() == Some(control)
}

/// Lets a slot follow its signals while it shows, and holds it still once the next one takes
/// its place.
fn follow_or_hold(content: &Owner, is_current: bool) {
    if is_current {
        content.resume();
        return;
    }
    content.pause();
}

#[component]
fn KeyForm(
    state: Signal<KeysState>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<KeysAction>,
    on_submit: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let name_id = use_id();
    let label_for = name_id.clone();
    let error_id = use_id();
    let described_id = error_id.clone();
    let draft_name = Signal::derive(move || state.with(|state| state.draft.name.clone()));
    let environment = Memo::new(move |_| state.with(|state| state.draft.environment));
    let access = Memo::new(move |_| state.with(|state| state.draft.access));
    let status = Memo::new(move |_| state.with(|state| state.status));
    let is_creating = Signal::derive(move || status.get() == CreateStatus::Creating);
    let name_error = Signal::derive(move || state.with(|state| state.name_error.clone()));
    let has_error = Signal::derive(move || name_error.with(Option::is_some));
    let attempts = Signal::derive(move || state.with(|state| state.attempts));
    let described_by = Signal::derive(move || described_by_of(has_error.get(), &described_id));
    let environment_value = Signal::derive(move || environment.get().value().to_string());
    let access_value = Signal::derive(move || access.get().value().to_string());
    let environment_line = move || environment_line_of(environment.get());
    let morph_state = Signal::derive(move || morph_of(status.get()));
    let submit_class = Signal::derive(move || {
        let is_submit_pressed = is_pressed(pressed, "submit");
        pressed_solid_of(is_submit_pressed).to_string()
    });
    let type_name = Callback::new(move |value: String| {
        on_action.run(KeysAction::Named { value });
    });
    let pick_environment = Callback::new(move |value: String| {
        let Some(environment) = environment_from(&value) else {
            return;
        };
        on_action.run(KeysAction::EnvironmentPicked { environment });
    });
    let pick_access = Callback::new(move |value: String| {
        let Some(access) = access_from(&value) else {
            return;
        };
        on_action.run(KeysAction::AccessPicked { access });
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_submit.run(());
    };
    let close_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_close.run(());
    };
    view! {
        <form
            novalidate=true
            on:submit=submit
            on:keydown=close_on_escape
            class="bg-foreground/[0.025] flex flex-col gap-4 p-4"
        >
            <div class="flex flex-col gap-1.5">
                <Label attr:r#for=label_for>"Name"</Label>
                <Input
                    id=name_id
                    attr:data-key-name="true"
                    attr:maxlength=NAME_MAX_LENGTH.to_string()
                    attr:autocomplete="off"
                    attr:spellcheck="false"
                    attr:placeholder="Where the key is used"
                    attr:readonly=is_creating
                    attr:aria-invalid=move || has_error.get().to_string()
                    aria_describedby=described_by
                    value=draft_name
                    on_value_change=type_name
                    class="@lg:max-w-80"
                />
                <ErrorLine id=error_id error=name_error attempts=attempts />
            </div>
            <div class="flex flex-wrap gap-x-8 gap-y-4">
                <div class="flex flex-col gap-1.5">
                    <span class="text-[13px] leading-none font-medium">"Environment"</span>
                    <Segments
                        value=environment_value
                        segments=environment_segments()
                        label="Environment"
                        on_value_change=pick_environment
                        class="w-fit"
                    />
                    <span class="text-muted-foreground flex text-xs">
                        <Swap swap_key=environment_value>{environment_line}</Swap>
                    </span>
                </div>
                <div class="flex flex-col gap-1.5">
                    <span class="text-[13px] leading-none font-medium">"Access"</span>
                    <Segments
                        value=access_value
                        segments=access_segments()
                        label="Access"
                        on_value_change=pick_access
                        class="w-fit"
                    />
                </div>
            </div>
            <div class="flex flex-wrap items-center justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    disabled=is_creating
                    on_click=move |_| on_close.run(())
                >
                    "Cancel"
                </Button>
                <MorphButton
                    r#type="submit"
                    state=morph_state
                    labels=create_labels()
                    class=submit_class
                />
            </div>
        </form>
    }
}

/// Waits on the person until they hide it, so it wears the warning wash while it is there.
#[component]
fn SecretPanel(
    secret: Memo<Secret>,
    pressed: Signal<Option<&'static str>>,
    on_copy: Callback<()>,
    on_hide: Callback<()>,
) -> impl IntoView {
    let is_copied = Signal::derive(move || secret.with(|secret| secret.is_copied));
    let copied_key = Signal::derive(move || is_copied.get().to_string());
    let copy_label = Signal::derive(move || copy_label_of(is_copied.get()).to_string());
    let heading = move || secret.with(|secret| format!("Copy the key for {} now.", secret.name));
    let value = move || secret.with(|secret| secret.value.clone());
    let copy_class = Signal::derive(move || {
        let is_copy_pressed = is_pressed(pressed, "copy");
        pressed_solid_of(is_copy_pressed).to_string()
    });
    let hide_class = Signal::derive(move || {
        let is_hide_pressed = is_pressed(pressed, "hide");
        pressed_quiet_of(is_hide_pressed).to_string()
    });
    view! {
        <div class="relative isolate flex flex-col gap-3 p-4">
            <Wash color="var(--warning)" />
            <p class="flex items-start gap-2 text-[13px] text-pretty">
                <TriangleAlertIcon class="text-warning-foreground mt-0.5 size-4 shrink-0" />
                <span>
                    <span class="font-medium">{heading}</span>
                    " It is shown once: after you hide it, only its last four characters stay."
                </span>
            </p>
            <div class="bg-foreground/[0.05] flex flex-wrap items-center gap-2 rounded-lg p-1.5 ps-3">
                <code class="min-w-0 flex-1 basis-48 font-mono text-[13px] break-all select-all">
                    {value}
                </code>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    attr:data-secret-copy="true"
                    on_click=move |_| on_copy.run(())
                    class=copy_class
                >
                    <Swap swap_key=copied_key>{move || copy_icon_of(is_copied.get())}</Swap>
                    <AnimatedSize
                        r#as=AnimatedSizeAs::Span
                        axis=SizeAxis::Width
                        content_class="relative flex"
                    >
                        <Swap swap_key=copy_label>{move || copy_label.get()}</Swap>
                    </AnimatedSize>
                </Button>
            </div>
            <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                <p class="text-muted-foreground text-xs">
                    "A sample key: it opens nothing in this preview"
                </p>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_| on_hide.run(())
                    class=hide_class
                >
                    "Hide key"
                </Button>
            </div>
        </div>
    }
}

/// One slot, entering, at rest or leaving. A leaving slot keeps the look it had.
#[component]
fn SlotRow(
    item: Slot,
    slots: Signal<Vec<Slot>>,
    presence: PresenceRow,
    content: Callback<Slot, AnyView>,
) -> impl IntoView {
    let presence = use_row_presence(presence, Signal::stored(fade_presence()));
    let content_owner = Owner::new();
    let held_owner = content_owner.clone();
    // Runs as soon as the slot changes, before the content's own effects, so the leaving slot
    // never draws the next state.
    ImmediateEffect::new_scoped(move || {
        let is_current = slots.with(|slots| slots.contains(&item));
        follow_or_hold(&held_owner, is_current);
    });
    let content_view = content_owner.with(|| content.run(item));
    let drawn = OwnedView::new_with_owner(content_view, content_owner);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {drawn}
        </div>
    }
}

/// The top of the card grows into the form, the form gives way to the secret, then it all folds
/// away.
#[component]
pub fn CreateSlot(
    #[prop(into)] state: Signal<KeysState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] on_action: Callback<KeysAction>,
    #[prop(into)] on_submit: Callback<()>,
    #[prop(into)] on_close: Callback<()>,
    #[prop(into)] on_copy: Callback<()>,
    #[prop(into)] on_hide: Callback<()>,
) -> impl IntoView {
    let slots = Signal::derive(move || state.with(slots_of));
    let list = use_presence_list(slots, |slot: &Slot| *slot, PresenceMode::PopLayout);
    let secret = Memo::new(move |last: Option<&Secret>| {
        let current = state.with(shown_secret_of);
        kept_secret_of(current, last)
    });
    let content = Callback::new(move |slot: Slot| match slot {
        Slot::Form => view! {
            <KeyForm
                state=state
                pressed=pressed
                on_action=on_action
                on_submit=on_submit
                on_close=on_close
            />
        }
        .into_any(),
        Slot::Secret => view! {
            <SecretPanel secret=secret pressed=pressed on_copy=on_copy on_hide=on_hide />
        }
        .into_any(),
    });
    view! {
        <AnimatedSize content_class="relative">
            <For each=move || list.rows() key=|row| row.key let:row>
                <SlotRow item=row.item slots=slots presence=row.presence content=content />
            </For>
        </AnimatedSize>
    }
}

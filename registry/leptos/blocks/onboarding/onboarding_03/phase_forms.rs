use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MailIcon, PlugIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::{LABEL_RECIPE, Label};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

use super::data::{
    AGENT_SEED, AGENT_SERIES, JOB_MAX_LENGTH, MODELS, Model, ModelId, TOOLS, Tool, ToolId,
};
use super::invites::ends_an_address;
use super::session::{ConnectStatus, HintField, TextField, WorkspaceState, status_of};

/// A tray inside the card. A connected tool takes the tint of what went
/// well.
const TOOL_ROW: &str = "flex items-center gap-3 rounded-lg p-2.5 transition-colors duration-200";

/// A tray inside the card, tinted when its model is the one picked. The
/// whole tray answers the press.
const MODEL_CHOICE: &str = "bg-foreground/[0.04] has-data-checked:bg-primary/[0.08] relative flex items-center gap-3 rounded-lg p-3 transition-colors duration-150";

/// Someone invited has not joined yet: a dashed slot with an envelope,
/// since nobody is there.
const INVITED: &str = "hairline-border border-foreground/25 flex h-7 max-w-full items-center gap-1.5 rounded-full border-dashed ps-2.5 pe-0.5 text-xs transition-opacity duration-200 starting:opacity-0";

const REMOVE: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.08] text-muted-foreground hover:text-foreground flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-full transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const LONE_HINT: &str = "text-destructive-ink text-xs transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-0.5 starting:opacity-0";

const fn morph_state_of(status: ConnectStatus) -> MorphState {
    match status {
        ConnectStatus::Idle => MorphState::Idle,
        ConnectStatus::Connecting => MorphState::Busy,
        ConnectStatus::Connected => MorphState::Done,
    }
}

fn connect_labels() -> MorphLabels {
    MorphLabels::new("Connect", "Connecting", "Connected")
}

/// The message of the hint of one field, when the last refusal was about
/// it.
fn hint_for(state: &WorkspaceState, field: HintField) -> Option<String> {
    let hint = state.hint.as_ref()?;
    if hint.field != field {
        return None;
    }
    Some(hint.message.clone())
}

fn hint_memo(state: Signal<WorkspaceState>, field: HintField) -> Memo<Option<String>> {
    Memo::new(move |_| state.with(|state| hint_for(state, field)))
}

/// Counts the refused entries: a hint that comes back after a new try
/// arrives again.
fn attempts_memo(state: Signal<WorkspaceState>) -> Memo<u32> {
    Memo::new(move |_| state.with(|state| state.attempts))
}

/// The hint of a field, drawn anew at each refused try.
#[component]
fn RefusedHint(message: Memo<Option<String>>, attempts: Memo<u32>) -> impl IntoView {
    let text = move || message.get().unwrap_or_default();
    move || {
        attempts.track();
        let is_shown = message.with(Option::is_some);
        is_shown.then(|| view! { <FieldError matching=ErrorMatch::Always>{text}</FieldError> })
    }
}

fn tool_tone_of(is_connected: bool) -> &'static str {
    if is_connected {
        return "bg-success/[0.08]";
    }
    "bg-foreground/[0.04]"
}

/// Connect Notion, Connecting Notion, Notion connected: the name says which
/// tool the button is for.
fn connect_label_of(status: ConnectStatus, name: &str) -> String {
    match status {
        ConnectStatus::Idle => format!("Connect {name}"),
        ConnectStatus::Connecting => format!("Connecting {name}"),
        ConnectStatus::Connected => format!("{name} connected"),
    }
}

/// The first tool takes the focus when Continue finds nothing connected,
/// and says the hint.
fn field_mark_of(is_first: bool) -> Option<&'static str> {
    if is_first {
        return Some("tools");
    }
    None
}

fn first_only_of(is_first: bool, id: Option<String>) -> Option<String> {
    if is_first {
        return id;
    }
    None
}

fn plug_icon() -> AnyView {
    view! { <PlugIcon /> }.into_any()
}

fn tool_row(
    tool: &'static Tool,
    is_first: bool,
    state: Signal<WorkspaceState>,
    shown_hint_id: Signal<Option<String>>,
    pressed: Signal<Option<&'static str>>,
    on_connect: Callback<ToolId>,
    on_disconnect: Callback<ToolId>,
) -> impl IntoView + use<> {
    let id = tool.id;
    let status = Memo::new(move |_| state.with(|state| status_of(state, id)));
    let is_connected = Signal::derive(move || status.get() == ConnectStatus::Connected);
    let row_class = move || cn(&[TOOL_ROW, tool_tone_of(is_connected.get())]);
    let morph_state = Signal::derive(move || morph_state_of(status.get()));
    let label = move || connect_label_of(status.get(), tool.name);
    let described_by = move || first_only_of(is_first, shown_hint_id.get());
    let press = format!("connect-{id}");
    let connect_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(press.as_str());
        let look = pressed_quiet_of(is_pressed);
        look.to_string()
    });
    let disconnect_label = format!("Disconnect {}", tool.name);
    let connect = move |_: ev::MouseEvent| on_connect.run(id);
    let disconnect = move |_: ev::MouseEvent| on_disconnect.run(id);
    view! {
        <li class=row_class>
            <BrandTile brand=tool.brand size=BrandTileSize::Lg />
            <div class="flex min-w-0 flex-1 flex-col">
                <p class="truncate text-[13px] font-medium">{tool.name}</p>
                <p class="text-muted-foreground truncate text-xs">{tool.shares}</p>
            </div>
            <MorphButton
                r#type="button"
                size=ButtonSize::Sm
                variant=ButtonVariant::Outline
                attr:data-connect=id
                attr:data-field=field_mark_of(is_first)
                attr:aria-label=label
                attr:aria-describedby=described_by
                state=morph_state
                labels=connect_labels()
                idle_icon=ViewFn::from(plug_icon)
                on_click=connect
                class=connect_class
            />
            <span class="flex size-7 shrink-0 items-center justify-center">
                <Show when=move || is_connected.get()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=disconnect_label.clone()
                        on_click=disconnect
                        class="text-muted-foreground transition-[opacity,color,background-color,scale] duration-200 starting:opacity-0"
                    >
                        <XIcon />
                    </Button>
                </Show>
            </span>
        </li>
    }
}

/// The tools to connect, each with its button, and the hint when Continue
/// finds none.
#[component]
pub fn ToolsStep(
    state: Signal<WorkspaceState>,
    pressed: Signal<Option<&'static str>>,
    on_connect: Callback<ToolId>,
    on_disconnect: Callback<ToolId>,
) -> impl IntoView {
    let hint_id = StoredValue::new(use_id());
    let attempts = attempts_memo(state);
    let tools_hint = hint_memo(state, HintField::Tools);
    let shown_hint_id = Signal::derive(move || {
        let is_shown = tools_hint.with(Option::is_some);
        is_shown.then(|| hint_id.get_value())
    });
    let rows = move || {
        let mut items = Vec::new();
        for (index, tool) in TOOLS.iter().enumerate() {
            let is_first = index == 0;
            let row = tool_row(
                tool,
                is_first,
                state,
                shown_hint_id,
                pressed,
                on_connect,
                on_disconnect,
            );
            items.push(row);
        }
        items
    };
    let lone_hint = move || {
        attempts.track();
        let message = tools_hint.get()?;
        let id = hint_id.get_value();
        Some(view! { <p id=id class=LONE_HINT>{message}</p> })
    };
    view! {
        <div class="flex flex-col gap-2">
            <ul aria-label="Tools" class="flex flex-col gap-1.5">
                {rows}
            </ul>
            {lone_hint}
        </div>
    }
}

fn is_box_empty_of(state: &WorkspaceState) -> bool {
    let draft = state.invite_draft.trim();
    draft.is_empty()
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

/// The addresses to invite, as chips that wait for the people to join.
#[component]
pub fn TeamStep(
    state: Signal<WorkspaceState>,
    pressed: Signal<Option<&'static str>>,
    on_type: Callback<(TextField, String)>,
    on_commit: Callback<()>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let attempts = attempts_memo(state);
    let invites_hint = hint_memo(state, HintField::Invites);
    let has_invites_hint = Signal::derive(move || invites_hint.with(Option::is_some));
    let draft = Signal::derive(move || state.with(|state| state.invite_draft.clone()));
    let invites = Memo::new(move |_| state.with(|state| state.invites.clone()));
    let has_invites = Signal::derive(move || invites.with(|invites| !invites.is_empty()));
    let add_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("add-invite");
        cn(&["shrink-0", pressed_quiet_of(is_pressed)])
    });
    let type_address = move |value: String| {
        let is_ended = ends_an_address(&value);
        on_type.run((TextField::InviteDraft, value));
        if is_ended {
            on_commit.run(());
        }
    };
    // Enter adds what the box holds. On an empty box it is left alone, and
    // the step goes on.
    let add_on_enter = move |event: ev::KeyboardEvent| {
        let is_enter = event.key() == "Enter";
        let is_box_empty = state.with_untracked(is_box_empty_of);
        if !is_enter || is_box_empty {
            return;
        }
        event.prevent_default();
        on_commit.run(());
    };
    let nobody = || view! { <p class="text-muted-foreground text-xs">"Nobody is invited yet"</p> };
    view! {
        <div class="flex flex-col gap-3">
            <Field invalid=has_invites_hint>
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
                        on_click=move |_| on_commit.run(())
                        class=add_class
                    >
                        "Add"
                    </Button>
                </div>
                <RefusedHint message=invites_hint attempts=attempts />
                <Show when=move || !has_invites_hint.get()>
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
                            {invited_chip(address, on_remove)}
                        </For>
                    </ul>
                </Show>
            </div>
        </div>
    }
}

fn model_choice(model: &'static Model, item_id: String) -> impl IntoView {
    let label_for = item_id.clone();
    view! {
        <div class=MODEL_CHOICE>
            <RadioGroupItem
                id=item_id
                value=model.id
                class="order-1 after:absolute after:inset-0 after:rounded-lg"
            />
            <BrandTile brand=model.brand size=BrandTileSize::Lg />
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                <Label attr:r#for=label_for>{model.name}</Label>
                <p class="text-muted-foreground truncate text-xs">{model.maker}</p>
            </div>
        </div>
    }
}

/// The name of the agent, its model and its job.
#[component]
pub fn AgentStep(
    state: Signal<WorkspaceState>,
    on_type: Callback<(TextField, String)>,
    on_pick_model: Callback<ModelId>,
) -> impl IntoView {
    let models_id = StoredValue::new(use_id());
    let attempts = attempts_memo(state);
    let name_hint = hint_memo(state, HintField::AgentName);
    let job_hint = hint_memo(state, HintField::Job);
    let has_name_hint = Signal::derive(move || name_hint.with(Option::is_some));
    let has_job_hint = Signal::derive(move || job_hint.with(Option::is_some));
    let agent_name = Signal::derive(move || state.with(|state| state.agent_name.clone()));
    let job = Signal::derive(move || state.with(|state| state.job.clone()));
    let picked = Signal::derive(move || {
        let model = state.with(|state| state.model);
        model.to_string()
    });
    let type_name = move |value: String| on_type.run((TextField::AgentName, value));
    let type_job = move |value: String| on_type.run((TextField::Job, value));
    let pick = move |value: String| {
        let model = MODELS.iter().find(|candidate| candidate.id == value);
        if let Some(model) = model {
            on_pick_model.run(model.id);
        }
    };
    let choices = move || {
        let mut items = Vec::new();
        for model in MODELS {
            let id = model.id;
            let item_id = models_id.with_value(|models_id| format!("{models_id}-{id}"));
            items.push(model_choice(model, item_id));
        }
        items
    };
    view! {
        <div class="flex flex-col gap-4">
            <Field invalid=has_name_hint>
                <FieldLabel>"Name"</FieldLabel>
                <div class="flex items-center gap-2">
                    <MeshTile
                        seed=AGENT_SEED
                        color=series_color_of(AGENT_SERIES)
                        size=MeshTileSize::Lg
                    />
                    <Input
                        attr:data-field="agentName"
                        attr:autocomplete="off"
                        attr:placeholder="What your team will call it"
                        value=agent_name
                        on_value_change=type_name
                    />
                </div>
                <RefusedHint message=name_hint attempts=attempts />
            </Field>
            <div class="flex flex-col gap-1.5">
                <p id=models_id.get_value() class=LABEL_RECIPE>
                    "Model"
                </p>
                <RadioGroup
                    attr:aria-labelledby=models_id.get_value()
                    value=picked
                    on_value_change=pick
                    class="grid-cols-1 gap-2 @md:grid-cols-3"
                >
                    {choices}
                </RadioGroup>
            </div>
            <Field invalid=has_job_hint>
                <FieldLabel>"Its job"</FieldLabel>
                <Input
                    attr:data-field="job"
                    attr:autocomplete="off"
                    attr:maxlength=JOB_MAX_LENGTH
                    attr:placeholder="One sentence, the way you would ask a teammate"
                    value=job
                    on_value_change=type_job
                />
                <RefusedHint message=job_hint attempts=attempts />
                <Show when=move || !has_job_hint.get()>
                    <FieldDescription>
                        "It runs once with your tools as soon as it is created"
                    </FieldDescription>
                </Show>
            </Field>
        </div>
    }
}

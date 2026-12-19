use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MailIcon, PlugIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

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

use super::data::{AGENT_SEED, AGENT_SERIES, JOB_MAX_LENGTH, MODELS, ModelId, TOOLS, Tool, ToolId};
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

/// The hint of a field, drawn anew at each refused try: `attempts` counts
/// the refused entries.
#[component]
fn RefusedHint(message: Option<String>, attempts: u32) -> Element {
    let Some(message) = message else {
        return rsx! {};
    };
    rsx! {
        for attempt in [attempts] {
            FieldError { key: "{attempt}", matching: ErrorMatch::Always, "{message}" }
        }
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

fn tool_row(
    tool: &'static Tool,
    is_first: bool,
    status: ConnectStatus,
    shown_hint_id: Option<String>,
    pressed: Option<&'static str>,
    on_connect: EventHandler<ToolId>,
    on_disconnect: EventHandler<ToolId>,
) -> Element {
    let id = tool.id;
    let is_connected = status == ConnectStatus::Connected;
    let row_class = cn(&[TOOL_ROW, tool_tone_of(is_connected)]);
    let label = connect_label_of(status, tool.name);
    let described_by = first_only_of(is_first, shown_hint_id);
    let press = format!("connect-{id}");
    let is_pressed = pressed == Some(press.as_str());
    let connect_class = pressed_quiet_of(is_pressed);
    rsx! {
        li { key: "{id}", class: row_class,
            BrandTile { brand: tool.brand, size: BrandTileSize::Lg }
            div { class: "flex min-w-0 flex-1 flex-col",
                p { class: "truncate text-[13px] font-medium", "{tool.name}" }
                p { class: "text-muted-foreground truncate text-xs", "{tool.shares}" }
            }
            MorphButton {
                r#type: "button",
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                "data-connect": id,
                "data-field": field_mark_of(is_first),
                "aria-label": label,
                "aria-describedby": described_by,
                state: morph_state_of(status),
                labels: connect_labels(),
                idle_icon: rsx! {
                    PlugIcon {}
                },
                onclick: move |_| on_connect.call(id),
                class: connect_class,
            }
            span { class: "flex size-7 shrink-0 items-center justify-center",
                if is_connected {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        "aria-label": "Disconnect {tool.name}",
                        onclick: move |_| on_disconnect.call(id),
                        class: "text-muted-foreground transition-[opacity,color,background-color,scale] duration-200 starting:opacity-0",
                        XIcon {}
                    }
                }
            }
        }
    }
}

/// The tools to connect, each with its button, and the hint when Continue
/// finds none.
#[component]
pub fn ToolsStep(
    state: WorkspaceState,
    pressed: Option<&'static str>,
    on_connect: EventHandler<ToolId>,
    on_disconnect: EventHandler<ToolId>,
) -> Element {
    let hint_id = use_id();
    let tools_hint = hint_for(&state, HintField::Tools);
    let is_hint_shown = tools_hint.is_some();
    let shown_hint_id = is_hint_shown.then(|| hint_id.clone());
    let mut rows = Vec::new();
    for (index, tool) in TOOLS.iter().enumerate() {
        let is_first = index == 0;
        let status = status_of(&state, tool.id);
        let row = tool_row(
            tool,
            is_first,
            status,
            shown_hint_id.clone(),
            pressed,
            on_connect,
            on_disconnect,
        );
        rows.push(row);
    }
    rsx! {
        div { class: "flex flex-col gap-2",
            ul { "aria-label": "Tools", class: "flex flex-col gap-1.5", {rows.into_iter()} }
            if let Some(message) = tools_hint {
                for attempt in [state.attempts] {
                    p { key: "{attempt}", id: "{hint_id}", class: LONE_HINT, "{message}" }
                }
            }
        }
    }
}

fn is_box_empty_of(state: &WorkspaceState) -> bool {
    let draft = state.invite_draft.trim();
    draft.is_empty()
}

/// Someone invited, with the button that takes them off the list.
fn invited_chip(address: &str, on_remove: EventHandler<String>) -> Element {
    let removed = address.to_string();
    rsx! {
        li { key: "{address}", class: INVITED,
            MailIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            span { class: "min-w-0 truncate", "{address}" }
            button {
                r#type: "button",
                "aria-label": "Remove {address}",
                onclick: move |_| on_remove.call(removed.clone()),
                class: REMOVE,
                XIcon { class: "size-3.5" }
            }
        }
    }
}

/// The addresses to invite, as chips that wait for the people to join.
#[component]
pub fn TeamStep(
    state: WorkspaceState,
    pressed: Option<&'static str>,
    on_type: EventHandler<(TextField, String)>,
    on_commit: EventHandler<()>,
    on_remove: EventHandler<String>,
) -> Element {
    let invites_hint = hint_for(&state, HintField::Invites);
    let has_invites_hint = invites_hint.is_some();
    let has_invites = !state.invites.is_empty();
    let is_box_empty = is_box_empty_of(&state);
    let is_add_pressed = pressed == Some("add-invite");
    let add_class = cn(&["shrink-0", pressed_quiet_of(is_add_pressed)]);
    let draft = state.invite_draft.clone();
    let type_address = move |value: String| {
        let is_ended = ends_an_address(&value);
        on_type.call((TextField::InviteDraft, value));
        if is_ended {
            on_commit.call(());
        }
    };
    // Enter adds what the box holds. On an empty box it is left alone, and
    // the step goes on.
    let add_on_enter = move |event: KeyboardEvent| {
        let is_enter = event.key() == Key::Enter;
        if !is_enter || is_box_empty {
            return;
        }
        event.prevent_default();
        on_commit.call(());
    };
    let mut chips = Vec::new();
    for address in &state.invites {
        chips.push(invited_chip(address, on_remove));
    }
    rsx! {
        div { class: "flex flex-col gap-3",
            Field { invalid: has_invites_hint,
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
                        onclick: move |_| on_commit.call(()),
                        class: add_class,
                        "Add"
                    }
                }
                RefusedHint { message: invites_hint, attempts: state.attempts }
                if !has_invites_hint {
                    FieldDescription { "Press Enter after each address, or paste several at once" }
                }
            }
            div { class: "flex min-h-7 items-center",
                if has_invites {
                    ul {
                        "aria-label": "People to invite",
                        class: "flex min-w-0 flex-wrap gap-1.5",
                        {chips.into_iter()}
                    }
                } else {
                    p { class: "text-muted-foreground text-xs", "Nobody is invited yet" }
                }
            }
        }
    }
}

/// The name of the agent, its model and its job.
#[component]
pub fn AgentStep(
    state: WorkspaceState,
    on_type: EventHandler<(TextField, String)>,
    on_pick_model: EventHandler<ModelId>,
) -> Element {
    let models_id = use_id();
    let name_hint = hint_for(&state, HintField::AgentName);
    let job_hint = hint_for(&state, HintField::Job);
    let has_name_hint = name_hint.is_some();
    let has_job_hint = job_hint.is_some();
    let agent_name = state.agent_name.clone();
    let job = state.job.clone();
    let picked = state.model.to_string();
    let type_name = move |value: String| on_type.call((TextField::AgentName, value));
    let type_job = move |value: String| on_type.call((TextField::Job, value));
    let pick = move |value: String| {
        let model = MODELS.iter().find(|candidate| candidate.id == value);
        if let Some(model) = model {
            on_pick_model.call(model.id);
        }
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            Field { invalid: has_name_hint,
                FieldLabel { "Name" }
                div { class: "flex items-center gap-2",
                    MeshTile {
                        seed: AGENT_SEED,
                        color: series_color_of(AGENT_SERIES),
                        size: MeshTileSize::Lg,
                    }
                    Input {
                        "data-field": "agentName",
                        autocomplete: "off",
                        placeholder: "What your team will call it",
                        value: agent_name,
                        on_value_change: type_name,
                    }
                }
                RefusedHint { message: name_hint, attempts: state.attempts }
            }
            div { class: "flex flex-col gap-1.5",
                p { id: "{models_id}", class: LABEL_RECIPE, "Model" }
                RadioGroup {
                    "aria-labelledby": "{models_id}",
                    value: picked,
                    on_value_change: pick,
                    class: "grid-cols-1 gap-2 @md:grid-cols-3",
                    for model in MODELS {
                        div { key: "{model.id}", class: MODEL_CHOICE,
                            RadioGroupItem {
                                id: "{models_id}-{model.id}",
                                value: model.id,
                                class: "order-1 after:absolute after:inset-0 after:rounded-lg",
                            }
                            BrandTile { brand: model.brand, size: BrandTileSize::Lg }
                            div { class: "flex min-w-0 flex-1 flex-col gap-1",
                                Label { r#for: "{models_id}-{model.id}", "{model.name}" }
                                p { class: "text-muted-foreground truncate text-xs",
                                    "{model.maker}"
                                }
                            }
                        }
                    }
                }
            }
            Field { invalid: has_job_hint,
                FieldLabel { "Its job" }
                Input {
                    "data-field": "job",
                    autocomplete: "off",
                    maxlength: JOB_MAX_LENGTH,
                    placeholder: "One sentence, the way you would ask a teammate",
                    value: job,
                    on_value_change: type_job,
                }
                RefusedHint { message: job_hint, attempts: state.attempts }
                if !has_job_hint {
                    FieldDescription { "It runs once with your tools as soon as it is created" }
                }
            }
        }
    }
}

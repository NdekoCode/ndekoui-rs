// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ChevronDownIcon, CircleCheckIcon, CircleDashedIcon, CircleXIcon, LoaderIcon,
};
use ndekoui_leptos::json::{JsonObject, JsonValue, entries_of, format_value};
use ndekoui_leptos::use_id;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::{Fold, Swap};

const ROOT: &str = "bg-card hairline-ring ring-border overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const TRIGGER: &str = "hover:bg-foreground/[0.025] focus-visible:ring-ring/25 flex h-10 w-full cursor-pointer items-center gap-2 rounded-xl px-3 text-start text-[13px] transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const CHEVRON: &str = "text-muted-foreground ms-auto size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const SECTION_LABEL: &str = "text-muted-foreground mb-1.5 text-xs font-medium";

const VALUE_BOX: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-lg p-2.5 font-mono text-xs leading-relaxed";

/// Where a tool call stands, as the AI SDK names it.
#[allow(dead_code, reason = "an app uses only some of the states")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolState {
    /// `input-streaming`: the call is being written.
    #[default]
    InputStreaming,
    /// `input-available`: the call runs.
    InputAvailable,
    /// `output-available`: the call answered.
    OutputAvailable,
    /// `output-error`: the call failed.
    OutputError,
}

impl ToolState {
    /// The AI SDK's name, the value of the card's `data-state`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InputStreaming => "input-streaming",
            Self::InputAvailable => "input-available",
            Self::OutputAvailable => "output-available",
            Self::OutputError => "output-error",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::InputStreaming => "Preparing",
            Self::InputAvailable => "Running",
            Self::OutputAvailable => "Done",
            Self::OutputError => "Failed",
        }
    }

    fn badge(self) -> BadgeVariant {
        match self {
            Self::InputStreaming => BadgeVariant::Secondary,
            Self::InputAvailable => BadgeVariant::Info,
            Self::OutputAvailable => BadgeVariant::Success,
            Self::OutputError => BadgeVariant::Destructive,
        }
    }

    fn icon(self) -> AnyView {
        match self {
            Self::InputStreaming => {
                view! { <CircleDashedIcon class="text-muted-foreground size-4" /> }.into_any()
            }
            Self::InputAvailable => {
                view! { <LoaderIcon class="text-info-foreground size-4 animate-spin" /> }.into_any()
            }
            Self::OutputAvailable => {
                view! { <CircleCheckIcon class="text-success-foreground size-4" /> }.into_any()
            }
            Self::OutputError => {
                view! { <CircleXIcon class="text-destructive-ink size-4" /> }.into_any()
            }
        }
    }
}

/// A tool call, as the AI SDK hands it over.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolPart {
    /// The tool's name.
    pub r#type: String,
    pub state: ToolState,
    pub input: Option<JsonObject>,
    pub output: Option<JsonObject>,
    pub tool_call_id: Option<String>,
    pub error_text: Option<String>,
}

/// The input, unless it has no member.
fn filled_record_of(record: Option<JsonObject>) -> Option<JsonObject> {
    let record = record?;
    let is_empty = record.is_empty();
    if is_empty {
        return None;
    }
    Some(record)
}

/// The text, unless it is empty: React draws nothing for an empty string.
fn filled_text_of(text: Option<String>) -> Option<String> {
    let text = text?;
    let is_empty = text.is_empty();
    if is_empty {
        return None;
    }
    Some(text)
}

/// The error, for a call that failed.
fn visible_error_of(state: ToolState, error_text: Option<String>) -> Option<String> {
    let is_failed = state == ToolState::OutputError;
    if !is_failed {
        return None;
    }
    filled_text_of(error_text)
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

/// A member of the input, as its key and its value's text.
fn input_line_of(key: &str, value: &JsonValue) -> (String, String) {
    let key_text = key.to_string();
    let value_text = format_value(Some(value));
    (key_text, value_text)
}

fn input_row_of(line: (String, String)) -> impl IntoView {
    let (key_text, value_text) = line;

    // The key and its colon stay two text nodes, as React draws them, so
    // the value starts at the same fraction of a pixel.
    view! {
        <div class="flex gap-1.5">
            <dt class="text-muted-foreground shrink-0">{key_text}":"</dt>
            <dd class="min-w-0 break-words whitespace-pre-wrap">{value_text}</dd>
        </div>
    }
}

fn tool_input_of(input: JsonObject) -> impl IntoView {
    let entries = entries_of(&input);
    let mut rows = Vec::new();
    for (key, value) in entries {
        let line = input_line_of(key, value);
        let row = input_row_of(line);
        rows.push(row);
    }
    let classes = cn(&[VALUE_BOX, "space-y-1"]);

    view! {
        <div>
            <div class=SECTION_LABEL>"Input"</div>
            <dl class=classes>{rows}</dl>
        </div>
    }
}

fn tool_output_of(output: JsonObject) -> impl IntoView {
    let value = JsonValue::Object(output);
    let text = format_value(Some(&value));
    let classes = cn(&[VALUE_BOX, "max-h-60 overflow-auto whitespace-pre-wrap"]);

    view! {
        <div>
            <div class=SECTION_LABEL>"Output"</div>
            <pre class=classes>{text}</pre>
        </div>
    }
}

fn tool_error_of(error_text: String) -> impl IntoView {
    view! {
        <div>
            <div class=SECTION_LABEL>"Error"</div>
            <div class="bg-destructive/10 text-destructive-ink rounded-lg p-2.5 text-xs leading-relaxed">
                {error_text}
            </div>
        </div>
    }
}

fn call_line_of(tool_call_id: String) -> impl IntoView {
    view! { <p class="text-muted-foreground font-mono text-xs">"Call " {tool_call_id}</p> }
}

/// A card for one tool call: its state, its name, and a fold with its
/// input, its output or its error. Attributes added with `attr:` land on
/// the card.
#[component]
pub fn Tool(
    #[prop(into)] tool_part: Signal<ToolPart>,
    /// Whether the fold starts open, when the caller does not hold it.
    #[prop(optional)]
    default_open: bool,
    /// Whether the fold is open, for a caller that holds it.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let internal_open = RwSignal::new(default_open);
    let content_id = use_id();
    let is_open = Signal::derive(move || {
        let held = open.get();
        held.unwrap_or_else(|| internal_open.get())
    });
    let state = Signal::derive(move || tool_part.with(|part| part.state));
    let state_name = Signal::derive(move || {
        let shown_state = state.get();
        shown_state.as_str().to_string()
    });
    let toggle = move |_| {
        let next_open = !is_open.get_untracked();
        let is_controlled = open.with_untracked(Option::is_some);
        if !is_controlled {
            internal_open.set(next_open);
        }
        let Some(on_open_change) = on_open_change else {
            return;
        };
        on_open_change.run(next_open);
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ROOT, &caller_classes])
    };
    let chevron_classes = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[CHEVRON, turn])
    });
    let expanded = move || {
        let shown_open = is_open.get();
        shown_open.to_string()
    };
    let icon = move || {
        let shown_state = state.get();
        shown_state.icon()
    };
    let badge_variant = Signal::derive(move || {
        let shown_state = state.get();
        shown_state.badge()
    });
    let label = move || {
        let shown_state = state.get();
        shown_state.label()
    };
    let name = move || tool_part.with(|part| part.r#type.clone());
    let input_section = move || {
        let input = tool_part.with(|part| part.input.clone());
        let visible_input = filled_record_of(input);
        visible_input.map(tool_input_of)
    };
    let output_section = move || {
        let output = tool_part.with(|part| part.output.clone());
        output.map(tool_output_of)
    };
    let error_section = move || {
        let error_text = tool_part.with(|part| part.error_text.clone());
        let visible_error = visible_error_of(state.get(), error_text);
        visible_error.map(tool_error_of)
    };
    let is_preparing = move || state.get() == ToolState::InputStreaming;
    let is_running = move || state.get() == ToolState::InputAvailable;
    let call_line = move || {
        let tool_call_id = tool_part.with(|part| part.tool_call_id.clone());
        let visible_call_id = filled_text_of(tool_call_id);
        visible_call_id.map(call_line_of)
    };

    view! {
        <div data-slot="tool" data-state=state_name class=classes>
            <button
                type="button"
                aria-expanded=expanded
                aria-controls=content_id.clone()
                on:click=toggle
                class=TRIGGER
            >
                <Swap swap_key=state_name class="size-4 shrink-0">
                    {icon}
                </Swap>
                <span class="min-w-0 truncate font-mono text-xs font-medium">{name}</span>
                <Swap swap_key=state_name>
                    <Badge variant=badge_variant>{label}</Badge>
                </Swap>
                <ChevronDownIcon class=chevron_classes />
            </button>
            <Fold open=is_open id=content_id>
                <div class="space-y-3 px-3 pt-1 pb-3">
                    {input_section}
                    {output_section}
                    {error_section}
                    <Show when=is_preparing>
                        <p class="text-muted-foreground text-xs">"Preparing the call"</p>
                    </Show>
                    <Show when=is_running>
                        <p class="text-muted-foreground text-xs">"Waiting for the result"</p>
                    </Show>
                    {call_line}
                </div>
            </Fold>
        </div>
    }
}

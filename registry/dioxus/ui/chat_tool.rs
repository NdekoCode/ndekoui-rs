// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ChevronDownIcon, CircleCheckIcon, CircleDashedIcon, CircleXIcon, LoaderIcon,
};
use ndekoui_dioxus::json::{JsonObject, JsonValue, entries_of, format_value};
use ndekoui_dioxus::use_id;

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

    fn icon(self) -> Element {
        match self {
            Self::InputStreaming => rsx! {
                CircleDashedIcon { class: "text-muted-foreground size-4" }
            },
            Self::InputAvailable => rsx! {
                LoaderIcon { class: "text-info-foreground size-4 animate-spin" }
            },
            Self::OutputAvailable => rsx! {
                CircleCheckIcon { class: "text-success-foreground size-4" }
            },
            Self::OutputError => rsx! {
                CircleXIcon { class: "text-destructive-ink size-4" }
            },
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

fn tool_input_of(input: JsonObject) -> Element {
    let entries = entries_of(&input);
    let mut lines = Vec::new();
    for (key, value) in entries {
        let line = input_line_of(key, value);
        lines.push(line);
    }
    let classes = cn(&[VALUE_BOX, "space-y-1"]);

    // The key and its colon stay two text nodes, as React draws them, so
    // the value starts at the same fraction of a pixel.
    rsx! {
        div {
            div { class: SECTION_LABEL, "Input" }
            dl { class: classes,
                for (key, value_text) in lines {
                    div { key: "{key}", class: "flex gap-1.5",
                        dt { class: "text-muted-foreground shrink-0",
                            "{key}"
                            ":"
                        }
                        dd { class: "min-w-0 break-words whitespace-pre-wrap", {value_text} }
                    }
                }
            }
        }
    }
}

fn tool_output_of(output: JsonObject) -> Element {
    let value = JsonValue::Object(output);
    let text = format_value(Some(&value));
    let classes = cn(&[VALUE_BOX, "max-h-60 overflow-auto whitespace-pre-wrap"]);

    rsx! {
        div {
            div { class: SECTION_LABEL, "Output" }
            pre { class: classes, {text} }
        }
    }
}

fn tool_error_of(error_text: String) -> Element {
    rsx! {
        div {
            div { class: SECTION_LABEL, "Error" }
            div { class: "bg-destructive/10 text-destructive-ink rounded-lg p-2.5 text-xs leading-relaxed",
                {error_text}
            }
        }
    }
}

/// A card for one tool call: its state, its name, and a fold with its
/// input, its output or its error. Its other attributes land on the card.
#[component]
pub fn Tool(
    tool_part: ToolPart,
    /// Whether the fold starts open, when the caller does not hold it.
    #[props(default)]
    default_open: bool,
    /// Whether the fold is open, for a caller that holds it.
    open: Option<bool>,
    on_open_change: Option<EventHandler<bool>>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut internal_open = use_signal(|| default_open);
    let content_id = use_id();
    let fold_id = content_id.clone();
    let is_controlled = open.is_some();
    let held_open = internal_open();
    let is_open = open.unwrap_or(held_open);
    let ToolPart {
        r#type,
        state,
        input,
        output,
        tool_call_id,
        error_text,
    } = tool_part;
    let state_name = state.as_str();
    let visible_input = filled_record_of(input);
    let visible_error = visible_error_of(state, error_text);
    let visible_call_id = filled_text_of(tool_call_id);
    let is_preparing = state == ToolState::InputStreaming;
    let is_running = state == ToolState::InputAvailable;
    let toggle = move |_| {
        let next_open = !is_open;
        if !is_controlled {
            internal_open.set(next_open);
        }
        let Some(on_open_change) = on_open_change else {
            return;
        };
        on_open_change.call(next_open);
    };
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ROOT, &caller_classes]);
    let turn = chevron_turn_of(is_open);
    let chevron_classes = cn(&[CHEVRON, turn]);
    let input_section = visible_input.map(tool_input_of);
    let output_section = output.map(tool_output_of);
    let error_section = visible_error.map(tool_error_of);

    rsx! {
        div {
            "data-slot": "tool",
            "data-state": state_name,
            class: classes,
            ..attributes,
            button {
                r#type: "button",
                "aria-expanded": is_open,
                "aria-controls": content_id,
                onclick: toggle,
                class: TRIGGER,
                Swap { swap_key: state_name, class: "size-4 shrink-0", {state.icon()} }
                span { class: "min-w-0 truncate font-mono text-xs font-medium", {r#type} }
                Swap { swap_key: state_name,
                    Badge { variant: state.badge(), {state.label()} }
                }
                ChevronDownIcon { class: chevron_classes }
            }
            Fold { open: is_open, id: fold_id,
                div { class: "space-y-3 px-3 pt-1 pb-3",
                    {input_section}
                    {output_section}
                    {error_section}
                    if is_preparing {
                        p { class: "text-muted-foreground text-xs", "Preparing the call" }
                    }
                    if is_running {
                        p { class: "text-muted-foreground text-xs", "Waiting for the result" }
                    }
                    if let Some(tool_call_id) = visible_call_id {
                        p { class: "text-muted-foreground font-mono text-xs",
                            "Call "
                            "{tool_call_id}"
                        }
                    }
                }
            }
        }
    }
}

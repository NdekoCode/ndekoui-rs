use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::input::Input;
use crate::components::ui::label::{LABEL_RECIPE, Label};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select::ItemLabel;
use crate::components::ui::textarea::Textarea;

use super::data::{CREATIVITIES, ROUNDS, TIMEOUT_RULES, TIMEOUTS, WAITS};
use super::field_kit::{
    ApproverSelect, ChoiceSelect, FIELD, GROUP, HINT, ModelSelect, SwitchRow, choice_of, items_of,
};
use super::model::{
    AgentStep, ApprovalStep, LoopRounds, LoopStep, ModelId, PersonId, Step, StepKind, WaitDuration,
    WaitStep, tool_setup_of,
};
use super::node_tile::{MarkTile, TileSize};
use super::session_setup::{AgentPatch, ApprovalPatch};
use super::tools::{action_of, tool_of};

fn variable_char_of(typed: char) -> char {
    let is_kept = typed.is_ascii_alphanumeric() || typed == '_';
    if is_kept {
        return typed;
    }
    '_'
}

/// A name other steps read between braces: letters, figures and underscores only.
fn variable_name_of(typed: &str) -> String {
    typed.chars().map(variable_char_of).collect()
}

fn creativity_segments() -> Vec<Segment> {
    CREATIVITIES
        .iter()
        .map(|choice| Segment::new(choice.value.as_ref(), choice.label))
        .collect()
}

/// What an agent is told, the model it runs on, how it answers, and the name later steps read its answer by.
#[component]
pub fn AgentFields(step: AgentStep, on_change: EventHandler<AgentPatch>) -> Element {
    let instructions_id = use_id();
    let output_id = use_id();
    let output_hint_id = use_id();
    let agent = step.agent;
    let token = ["{{", agent.output_name.as_str(), "}}"].concat();
    let change_instructions = move |instructions: String| {
        on_change.call(AgentPatch {
            instructions: Some(instructions),
            ..Default::default()
        });
    };
    let change_model = move |model_id: ModelId| {
        on_change.call(AgentPatch {
            model_id: Some(model_id),
            ..Default::default()
        });
    };
    let change_creativity = move |key: String| {
        let Some(creativity) = choice_of(&CREATIVITIES, &key) else {
            return;
        };
        on_change.call(AgentPatch {
            creativity: Some(creativity),
            ..Default::default()
        });
    };
    let change_streams = move |streams: bool| {
        on_change.call(AgentPatch {
            streams: Some(streams),
            ..Default::default()
        });
    };
    let change_remembers = move |remembers: bool| {
        on_change.call(AgentPatch {
            remembers: Some(remembers),
            ..Default::default()
        });
    };
    let change_retries = move |retries: bool| {
        on_change.call(AgentPatch {
            retries: Some(retries),
            ..Default::default()
        });
    };
    let rename_output = move |typed: String| {
        let output_name = variable_name_of(&typed);
        on_change.call(AgentPatch {
            output_name: Some(output_name),
            ..Default::default()
        });
    };
    rsx! {
        div { class: GROUP,
            div { class: FIELD,
                Label { r#for: instructions_id.clone(), "Instructions" }
                Textarea {
                    id: instructions_id.clone(),
                    value: agent.instructions.clone(),
                    placeholder: "Say what this agent does with what it receives",
                    on_value_change: change_instructions,
                    class: "min-h-24",
                }
            }
            ModelSelect { value: agent.model_id, on_change: change_model }
            div { class: FIELD,
                span { class: LABEL_RECIPE, "Creativity" }
                Segments {
                    label: "Creativity",
                    value: agent.creativity.as_ref(),
                    segments: creativity_segments(),
                    on_value_change: change_creativity,
                    class: "w-full",
                }
            }
            div { class: "flex flex-col gap-3",
                SwitchRow {
                    label: "Stream the answer",
                    hint: "Words show as they are written",
                    is_on: agent.streams,
                    on_change: change_streams,
                }
                SwitchRow {
                    label: "Remember the thread",
                    hint: "Earlier emails of the customer are read first",
                    is_on: agent.remembers,
                    on_change: change_remembers,
                }
                SwitchRow {
                    label: "Retry once on failure",
                    hint: "One more try before the run stops",
                    is_on: agent.retries,
                    on_change: change_retries,
                }
            }
            div { class: FIELD,
                Label { r#for: output_id.clone(), "Output name" }
                Input {
                    id: output_id.clone(),
                    value: agent.output_name.clone(),
                    aria_describedby: output_hint_id.clone(),
                    on_value_change: rename_output,
                    class: "font-mono",
                }
                p { id: "{output_hint_id}", class: HINT,
                    "Later steps read it as "
                    code { class: "font-mono", "{token}" }
                }
            }
        }
    }
}

/// Who an approval asks, how long it waits, and what happens when nobody answers.
#[component]
pub fn ApprovalFields(step: ApprovalStep, on_change: EventHandler<ApprovalPatch>) -> Element {
    let approval = step.approval;
    let change_approver = move |approver_id: PersonId| {
        on_change.call(ApprovalPatch {
            approver_id: Some(approver_id),
            ..Default::default()
        });
    };
    let change_timeout = move |key: String| {
        let Some(timeout_hours) = choice_of(&TIMEOUTS, &key) else {
            return;
        };
        on_change.call(ApprovalPatch {
            timeout_hours: Some(timeout_hours),
            ..Default::default()
        });
    };
    let change_rule = move |key: String| {
        let Some(on_timeout) = choice_of(&TIMEOUT_RULES, &key) else {
            return;
        };
        on_change.call(ApprovalPatch {
            on_timeout: Some(on_timeout),
            ..Default::default()
        });
    };
    rsx! {
        div { class: GROUP,
            ApproverSelect { value: approval.approver_id, on_change: change_approver }
            ChoiceSelect {
                label: "If nobody answers",
                value: approval.timeout_hours.as_ref(),
                choices: items_of(&TIMEOUTS),
                on_change: change_timeout,
            }
            ChoiceSelect {
                label: "Then",
                value: approval.on_timeout.as_ref(),
                choices: items_of(&TIMEOUT_RULES),
                on_change: change_rule,
            }
        }
    }
}

/// One field of an action, typed straight into the step.
#[component]
fn ToolFieldRow(
    field_id: String,
    label: String,
    value: String,
    on_change: EventHandler<(String, String)>,
) -> Element {
    let input_id = use_id();
    let change = move |typed: String| on_change.call((field_id.clone(), typed));
    rsx! {
        div { class: FIELD,
            Label { r#for: input_id.clone(), "{label}" }
            Input { id: input_id.clone(), value, on_value_change: change }
        }
    }
}

/// A trigger listens for an event of its product. A tool or an output runs one of its actions.
fn action_label_of(is_trigger: bool) -> &'static str {
    if is_trigger {
        return "Event";
    }
    "Action"
}

/// The product of a trigger, a tool or an output: its action, then the fields of that action.
#[component]
pub fn ProductFields(
    step: Step,
    on_pick_action: EventHandler<String>,
    on_change_field: EventHandler<(String, String)>,
) -> Element {
    let Some(setup) = tool_setup_of(&step) else {
        return rsx! {};
    };
    let tool = tool_of(setup.tool_id);
    let action = action_of(tool, &setup.action_id);
    let is_trigger = step.kind() == StepKind::Trigger;
    let offered = tool
        .actions
        .iter()
        .filter(|entry| entry.is_event == is_trigger);
    let choices: Vec<ItemLabel> = offered
        .map(|entry| ItemLabel::new(entry.id, entry.label))
        .collect();
    let rows = action.fields.iter().map(|field| {
        let key = format!("{} {}", action.id, field.id);
        let value = setup.values.get(field.id).cloned();
        rsx! {
            ToolFieldRow {
                key: "{key}",
                field_id: field.id.to_string(),
                label: field.label.to_string(),
                value: value.unwrap_or_default(),
                on_change: on_change_field,
            }
        }
    });
    rsx! {
        div { class: GROUP,
            div { class: "bg-foreground/[0.04] flex items-center gap-2 rounded-lg p-2",
                MarkTile { mark: tool.mark, size: TileSize::Md }
                span { class: "min-w-0 truncate text-[13px] font-medium", "{tool.name}" }
            }
            ChoiceSelect {
                label: action_label_of(is_trigger),
                value: action.id.to_string(),
                choices,
                on_change: move |action_id: String| on_pick_action.call(action_id),
            }
            {rows}
        }
    }
}

/// How long a wait lasts.
#[component]
pub fn WaitFields(step: WaitStep, on_change: EventHandler<WaitDuration>) -> Element {
    let change = move |key: String| {
        let Some(duration) = choice_of(&WAITS, &key) else {
            return;
        };
        on_change.call(duration);
    };
    rsx! {
        div { class: GROUP,
            ChoiceSelect {
                label: "Wait for",
                value: step.duration.as_ref(),
                choices: items_of(&WAITS),
                on_change: change,
            }
            p { class: HINT, "A test run does not wait: it goes straight on" }
        }
    }
}

/// How many times a loop plays what follows it.
#[component]
pub fn LoopFields(step: LoopStep, on_change: EventHandler<LoopRounds>) -> Element {
    let change = move |key: String| {
        let Some(rounds) = choice_of(&ROUNDS, &key) else {
            return;
        };
        on_change.call(rounds);
    };
    rsx! {
        div { class: GROUP,
            ChoiceSelect {
                label: "Repeat what follows",
                value: step.rounds.as_ref(),
                choices: items_of(&ROUNDS),
                on_change: change,
            }
            p { class: HINT, "A test run plays one round" }
        }
    }
}

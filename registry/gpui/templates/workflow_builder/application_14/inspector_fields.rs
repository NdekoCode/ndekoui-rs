use gpui::Empty;
use ndekoui_gpui::prelude::*;

use crate::components::ui::input::Input;
use crate::components::ui::label::{Label, label_recipe};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select::ItemLabel;
use crate::components::ui::textarea::Textarea;

use super::data::{CREATIVITIES, ROUNDS, TIMEOUT_RULES, TIMEOUTS, WAITS};
use super::field_kit::{
    ApproverSelect, ChoiceSelect, ModelSelect, SwitchRow, choice_of, field_look, group_look,
    hint_look, items_of,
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

fn variable_name_of(typed: &str) -> String {
    typed.chars().map(variable_char_of).collect()
}

fn creativity_segments() -> Vec<Segment> {
    CREATIVITIES
        .iter()
        .map(|choice| Segment::new(choice.value.as_ref(), choice.label))
        .collect()
}

pub struct AgentFields {
    key: Key,
    step: AgentStep,
    on_change: EventHandler<AgentPatch>,
}

component!(AgentFields);

#[allow(dead_code)]
impl AgentFields {
    #[track_caller]
    pub fn new(step: AgentStep) -> Self {
        Self {
            key: Key::here(),
            step,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(AgentPatch) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for AgentFields {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step, on_change, ..
        } = self;

        let instructions_id = use_id(window, cx);
        let output_id = use_id(window, cx);
        let agent = step.agent;
        let token = ["{{", agent.output_name.as_str(), "}}"].concat();
        let change_instructions = {
            let on_change = on_change.clone();
            move |instructions: String| {
                on_change.call(AgentPatch {
                    instructions: Some(instructions),
                    ..Default::default()
                });
            }
        };
        let change_model = {
            let on_change = on_change.clone();
            move |model_id: ModelId| {
                on_change.call(AgentPatch {
                    model_id: Some(model_id),
                    ..Default::default()
                });
            }
        };
        let change_creativity = {
            let on_change = on_change.clone();
            move |key: String| {
                let Some(creativity) = choice_of(&CREATIVITIES, &key) else {
                    return;
                };
                on_change.call(AgentPatch {
                    creativity: Some(creativity),
                    ..Default::default()
                });
            }
        };
        let change_streams = {
            let on_change = on_change.clone();
            move |streams: bool| {
                on_change.call(AgentPatch {
                    streams: Some(streams),
                    ..Default::default()
                });
            }
        };
        let change_remembers = {
            let on_change = on_change.clone();
            move |remembers: bool| {
                on_change.call(AgentPatch {
                    remembers: Some(remembers),
                    ..Default::default()
                });
            }
        };
        let change_retries = {
            let on_change = on_change.clone();
            move |retries: bool| {
                on_change.call(AgentPatch {
                    retries: Some(retries),
                    ..Default::default()
                });
            }
        };
        let rename_output = move |typed: String| {
            let output_name = variable_name_of(&typed);
            on_change.call(AgentPatch {
                output_name: Some(output_name),
                ..Default::default()
            });
        };
        div()
            .look(group_look())
            .child(
                div()
                    .look(field_look())
                    .child(
                        Label::new()
                            .r#for(instructions_id.clone())
                            .child("Instructions"),
                    )
                    .child(
                        Textarea::new()
                            .look(Look::new().min_h_24())
                            .id(instructions_id.clone())
                            .value(agent.instructions.clone())
                            .placeholder("Say what this agent does with what it receives")
                            .on_value_change(change_instructions),
                    ),
            )
            .child(ModelSelect::new(agent.model_id).on_change(change_model))
            .child(
                div()
                    .look(field_look())
                    .child(div().look(label_recipe()).child("Creativity"))
                    .child(
                        Segments::new()
                            .look(Look::new().w_full())
                            .label("Creativity")
                            .value(agent.creativity.as_ref().to_string())
                            .segments(creativity_segments())
                            .on_value_change(change_creativity),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        SwitchRow::new()
                            .label("Stream the answer")
                            .hint("Words show as they are written")
                            .is_on(agent.streams)
                            .on_change(change_streams),
                    )
                    .child(
                        SwitchRow::new()
                            .label("Remember the thread")
                            .hint("Earlier emails of the customer are read first")
                            .is_on(agent.remembers)
                            .on_change(change_remembers),
                    )
                    .child(
                        SwitchRow::new()
                            .label("Retry once on failure")
                            .hint("One more try before the run stops")
                            .is_on(agent.retries)
                            .on_change(change_retries),
                    ),
            )
            .child(
                div()
                    .look(field_look())
                    .child(Label::new().r#for(output_id.clone()).child("Output name"))
                    .child(
                        Input::new()
                            .look(Look::new().font_family(MONO))
                            .id(output_id.clone())
                            .value(agent.output_name.clone())
                            .on_value_change(rename_output),
                    )
                    .child(
                        div()
                            .look(hint_look())
                            .child("Later steps read it as ")
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().font_family(MONO),
                                        Look::new().font_family(MONO),
                                    ]))
                                    .child(token),
                            ),
                    ),
            )
    }
}

pub struct ApprovalFields {
    key: Key,
    step: ApprovalStep,
    on_change: EventHandler<ApprovalPatch>,
}

component!(ApprovalFields);

#[allow(dead_code)]
impl ApprovalFields {
    #[track_caller]
    pub fn new(step: ApprovalStep) -> Self {
        Self {
            key: Key::here(),
            step,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(ApprovalPatch) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ApprovalFields {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step, on_change, ..
        } = self;

        let approval = step.approval;
        let change_approver = {
            let on_change = on_change.clone();
            move |approver_id: PersonId| {
                on_change.call(ApprovalPatch {
                    approver_id: Some(approver_id),
                    ..Default::default()
                });
            }
        };
        let change_timeout = {
            let on_change = on_change.clone();
            move |key: String| {
                let Some(timeout_hours) = choice_of(&TIMEOUTS, &key) else {
                    return;
                };
                on_change.call(ApprovalPatch {
                    timeout_hours: Some(timeout_hours),
                    ..Default::default()
                });
            }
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
        div()
            .look(group_look())
            .child(ApproverSelect::new(approval.approver_id).on_change(change_approver))
            .child(
                ChoiceSelect::new(items_of(&TIMEOUTS))
                    .label("If nobody answers")
                    .value(approval.timeout_hours.as_ref().to_string())
                    .on_change(change_timeout),
            )
            .child(
                ChoiceSelect::new(items_of(&TIMEOUT_RULES))
                    .label("Then")
                    .value(approval.on_timeout.as_ref().to_string())
                    .on_change(change_rule),
            )
    }
}

struct ToolFieldRow {
    key: Key,
    field_id: String,
    label: String,
    value: String,
    on_change: EventHandler<(String, String)>,
}

component!(ToolFieldRow);

impl ToolFieldRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            field_id: String::new(),
            label: String::new(),
            value: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn field_id(mut self, field_id: impl Into<String>) -> Self {
        self.field_id = field_id.into();
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn((String, String)) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ToolFieldRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            field_id,
            label,
            value,
            on_change,
            ..
        } = self;

        let input_id = use_id(window, cx);
        let change = move |typed: String| on_change.call((field_id.clone(), typed));
        div()
            .look(field_look())
            .child(Label::new().r#for(input_id.clone()).child(label))
            .child(
                Input::new()
                    .id(input_id.clone())
                    .value(value)
                    .on_value_change(change),
            )
    }
}

fn action_label_of(is_trigger: bool) -> &'static str {
    if is_trigger {
        return "Event";
    }
    "Action"
}

pub struct ProductFields {
    key: Key,
    step: Step,
    on_pick_action: EventHandler<String>,
    on_change_field: EventHandler<(String, String)>,
}

component!(ProductFields);

#[allow(dead_code)]
impl ProductFields {
    #[track_caller]
    pub fn new(step: Step) -> Self {
        Self {
            key: Key::here(),
            step,
            on_pick_action: Callback::new(|_| {}),
            on_change_field: Callback::new(|_| {}),
        }
    }

    pub fn on_pick_action(mut self, on_pick_action: impl Fn(String) + 'static) -> Self {
        self.on_pick_action = Callback::new(on_pick_action);
        self
    }

    pub fn on_change_field(mut self, on_change_field: impl Fn((String, String)) + 'static) -> Self {
        self.on_change_field = Callback::new(on_change_field);
        self
    }
}

impl RenderOnce for ProductFields {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step,
            on_pick_action,
            on_change_field,
            ..
        } = self;

        let Some(setup) = tool_setup_of(&step) else {
            return Empty.into_any_element();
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
            ToolFieldRow::new()
                .key(key)
                .field_id(field.id.to_string())
                .label(field.label.to_string())
                .value(value.unwrap_or_default())
                .on_change({
                    let on_change_field = on_change_field.clone();
                    move |event| on_change_field.call(event)
                })
                .into_any_element()
        });
        div()
            .look(group_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .p_2(),
                    )
                    .child(MarkTile::new(tool.mark).size(TileSize::Md))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(tool.name),
                    ),
            )
            .child(
                ChoiceSelect::new(choices)
                    .label(action_label_of(is_trigger))
                    .value(action.id.to_string())
                    .on_change(move |action_id: String| on_pick_action.call(action_id)),
            )
            .children(rows)
            .into_any_element()
    }
}

pub struct WaitFields {
    key: Key,
    step: WaitStep,
    on_change: EventHandler<WaitDuration>,
}

component!(WaitFields);

#[allow(dead_code)]
impl WaitFields {
    #[track_caller]
    pub fn new(step: WaitStep) -> Self {
        Self {
            key: Key::here(),
            step,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(WaitDuration) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for WaitFields {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step, on_change, ..
        } = self;

        let change = move |key: String| {
            let Some(duration) = choice_of(&WAITS, &key) else {
                return;
            };
            on_change.call(duration);
        };
        div()
            .look(group_look())
            .child(
                ChoiceSelect::new(items_of(&WAITS))
                    .label("Wait for")
                    .value(step.duration.as_ref().to_string())
                    .on_change(change),
            )
            .child(
                div()
                    .look(hint_look())
                    .child("A test run does not wait: it goes straight on"),
            )
    }
}

pub struct LoopFields {
    key: Key,
    step: LoopStep,
    on_change: EventHandler<LoopRounds>,
}

component!(LoopFields);

#[allow(dead_code)]
impl LoopFields {
    #[track_caller]
    pub fn new(step: LoopStep) -> Self {
        Self {
            key: Key::here(),
            step,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(LoopRounds) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for LoopFields {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step, on_change, ..
        } = self;

        let change = move |key: String| {
            let Some(rounds) = choice_of(&ROUNDS, &key) else {
                return;
            };
            on_change.call(rounds);
        };
        div()
            .look(group_look())
            .child(
                ChoiceSelect::new(items_of(&ROUNDS))
                    .label("Repeat what follows")
                    .value(step.rounds.as_ref().to_string())
                    .on_change(change),
            )
            .child(div().look(hint_look()).child("A test run plays one round"))
    }
}

use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::input::Input;
use crate::components::ui::label::{LABEL_RECIPE, Label};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::textarea::Textarea;

use super::data::{CREATIVITIES, Choice, ROUNDS, TIMEOUT_RULES, TIMEOUTS, WAITS};
use super::field_kit::{ApproverSelect, ChoiceSelect, FIELD, GROUP, HINT, ModelSelect, SwitchRow};
use super::model::{
    AgentStep, ApprovalStep, LoopRounds, LoopStep, ModelId, Step, StepKind, TimeoutHours,
    TimeoutRule, ToolId, WaitDuration, WaitStep, tool_setup_of,
};
use super::node_tile::{MarkTile, TileSize};
use super::session_setup::{AgentPatch, ApprovalPatch};
use super::tools::{ToolField, action_of, tool_of};

fn is_variable_char(character: char) -> bool {
    let is_plain = character.is_ascii_alphanumeric();
    is_plain || character == '_'
}

fn variable_char_of(character: char) -> char {
    if is_variable_char(character) {
        return character;
    }
    '_'
}

/// A name other steps read between braces: letters, figures and underscores only.
fn variable_name_of(typed: &str) -> String {
    typed.chars().map(variable_char_of).collect()
}

fn creativity_segments() -> Vec<Segment> {
    let segments = CREATIVITIES
        .iter()
        .map(|choice| Segment::new(choice.value.as_ref(), choice.label));
    segments.collect()
}

/// The setup of an agent: its instructions, its model, how free it is, and what it hands on.
#[component]
pub fn AgentFields(
    #[prop(into)] step: Signal<AgentStep>,
    on_change: Callback<AgentPatch>,
) -> impl IntoView {
    let instructions_id = use_id();
    let output_id = use_id();
    let output_hint_id = use_id();
    let instructions = Signal::derive(move || step.with(|step| step.agent.instructions.clone()));
    let model_id = Signal::derive(move || step.with(|step| step.agent.model_id));
    let creativity =
        Signal::derive(move || step.with(|step| step.agent.creativity.as_ref().to_string()));
    let streams = Signal::derive(move || step.with(|step| step.agent.streams));
    let remembers = Signal::derive(move || step.with(|step| step.agent.remembers));
    let retries = Signal::derive(move || step.with(|step| step.agent.retries));
    let output_name = Signal::derive(move || step.with(|step| step.agent.output_name.clone()));
    let output_token = move || format!("{{{{{}}}}}", output_name.get());
    let change_instructions = Callback::new(move |text: String| {
        on_change.run(AgentPatch {
            instructions: Some(text),
            ..Default::default()
        });
    });
    let change_model = Callback::new(move |model_id: ModelId| {
        on_change.run(AgentPatch {
            model_id: Some(model_id),
            ..Default::default()
        });
    });
    let change_creativity = Callback::new(move |key: String| {
        let found = CREATIVITIES
            .iter()
            .find(|choice| choice.value.as_ref() == key);
        let Some(choice) = found else {
            return;
        };
        on_change.run(AgentPatch {
            creativity: Some(choice.value),
            ..Default::default()
        });
    });
    let change_streams = Callback::new(move |streams: bool| {
        on_change.run(AgentPatch {
            streams: Some(streams),
            ..Default::default()
        });
    });
    let change_remembers = Callback::new(move |remembers: bool| {
        on_change.run(AgentPatch {
            remembers: Some(remembers),
            ..Default::default()
        });
    });
    let change_retries = Callback::new(move |retries: bool| {
        on_change.run(AgentPatch {
            retries: Some(retries),
            ..Default::default()
        });
    });
    let rename_output = Callback::new(move |typed: String| {
        let output_name = variable_name_of(&typed);
        on_change.run(AgentPatch {
            output_name: Some(output_name),
            ..Default::default()
        });
    });
    view! {
        <div class=GROUP>
            <div class=FIELD>
                <Label attr:r#for=instructions_id.clone()>"Instructions"</Label>
                <Textarea
                    value=instructions
                    on_value_change=change_instructions
                    attr:id=instructions_id.clone()
                    attr:placeholder="Say what this agent does with what it receives"
                    class="min-h-24"
                />
            </div>
            <ModelSelect value=model_id on_change=change_model />
            <div class=FIELD>
                <span class=LABEL_RECIPE>"Creativity"</span>
                <Segments
                    label="Creativity"
                    value=creativity
                    segments=creativity_segments()
                    on_value_change=change_creativity
                    class="w-full"
                />
            </div>
            <div class="flex flex-col gap-3">
                <SwitchRow
                    label="Stream the answer"
                    hint="Words show as they are written"
                    is_on=streams
                    on_change=change_streams
                />
                <SwitchRow
                    label="Remember the thread"
                    hint="Earlier emails of the customer are read first"
                    is_on=remembers
                    on_change=change_remembers
                />
                <SwitchRow
                    label="Retry once on failure"
                    hint="One more try before the run stops"
                    is_on=retries
                    on_change=change_retries
                />
            </div>
            <div class=FIELD>
                <Label attr:r#for=output_id.clone()>"Output name"</Label>
                <Input
                    id=output_id.clone()
                    value=output_name
                    aria_describedby=output_hint_id.clone()
                    on_value_change=rename_output
                    class="font-mono"
                />
                <p id=output_hint_id class=HINT>
                    "Later steps read it as "
                    <code class="font-mono">{output_token}</code>
                </p>
            </div>
        </div>
    }
}

/// The setup of an approval: who is asked, how long they have, and what happens when no one answers.
#[component]
pub fn ApprovalFields(
    #[prop(into)] step: Signal<ApprovalStep>,
    on_change: Callback<ApprovalPatch>,
) -> impl IntoView {
    let approver_id = Signal::derive(move || step.with(|step| step.approval.approver_id));
    let timeout_hours = Signal::derive(move || step.with(|step| step.approval.timeout_hours));
    let on_timeout = Signal::derive(move || step.with(|step| step.approval.on_timeout));
    let change_approver = Callback::new(move |approver_id| {
        on_change.run(ApprovalPatch {
            approver_id: Some(approver_id),
            ..Default::default()
        });
    });
    let change_timeout = Callback::new(move |timeout_hours: TimeoutHours| {
        on_change.run(ApprovalPatch {
            timeout_hours: Some(timeout_hours),
            ..Default::default()
        });
    });
    let change_rule = Callback::new(move |on_timeout: TimeoutRule| {
        on_change.run(ApprovalPatch {
            on_timeout: Some(on_timeout),
            ..Default::default()
        });
    });
    view! {
        <div class=GROUP>
            <ApproverSelect value=approver_id on_change=change_approver />
            <ChoiceSelect
                label="If nobody answers"
                value=timeout_hours
                choices=TIMEOUTS.to_vec()
                on_change=change_timeout
            />
            <ChoiceSelect
                label="Then"
                value=on_timeout
                choices=TIMEOUT_RULES.to_vec()
                on_change=change_rule
            />
        </div>
    }
}

/// One field of a tool action, labelled with its name.
#[component]
fn ToolFieldRow(
    field: &'static ToolField,
    #[prop(into)] value: Signal<String>,
    on_change: Callback<(String, String)>,
) -> impl IntoView {
    let input_id = use_id();
    let field_id = field.id.to_string();
    let change = Callback::new(move |text: String| on_change.run((field_id.clone(), text)));
    view! {
        <div class=FIELD>
            <Label attr:r#for=input_id.clone()>{field.label}</Label>
            <Input id=input_id value=value on_value_change=change />
        </div>
    }
}

/// A trigger listens for an event of its product. A tool or an output runs one of its actions.
fn action_label_of(is_trigger: bool) -> &'static str {
    if is_trigger {
        return "Event";
    }
    "Action"
}

/// The tool, the action and the values of a product step, or the first tool for any other step.
fn tool_id_of(step: &Step) -> ToolId {
    let setup = tool_setup_of(step);
    setup.map_or(ToolId::Gmail, |setup| setup.tool_id)
}

fn action_id_of(step: &Step) -> String {
    let setup = tool_setup_of(step);
    setup
        .map(|setup| setup.action_id.clone())
        .unwrap_or_default()
}

fn value_of(step: &Step, field_id: &str) -> String {
    let setup = tool_setup_of(step);
    let value = setup.and_then(|setup| setup.values.get(field_id));
    value.cloned().unwrap_or_default()
}

fn offered_choices(tool_id: ToolId, is_trigger: bool) -> Vec<Choice<String>> {
    let tool = tool_of(tool_id);
    let offered = tool
        .actions
        .iter()
        .filter(|entry| entry.is_event == is_trigger);
    let choices = offered.map(|entry| Choice {
        value: entry.id.to_string(),
        label: entry.label,
    });
    choices.collect()
}

/// `ProductStep` is a trigger, a tool or an output: the inspector hands the step itself.
#[component]
pub fn ProductFields(
    #[prop(into)] step: Signal<Step>,
    on_pick_action: Callback<String>,
    on_change_field: Callback<(String, String)>,
) -> impl IntoView {
    let tool_id = Memo::new(move |_| step.with(tool_id_of));
    let is_trigger = Memo::new(move |_| step.with(|step| step.kind() == StepKind::Trigger));
    let action_id = Memo::new(move |_| step.with(action_id_of));
    let header = move || {
        let tool = tool_of(tool_id.get());
        view! {
            <div class="bg-foreground/[0.04] flex items-center gap-2 rounded-lg p-2">
                <MarkTile mark=tool.mark size=TileSize::Md />
                <span class="min-w-0 truncate text-[13px] font-medium">{tool.name}</span>
            </div>
        }
    };
    let select = move || {
        let choices = offered_choices(tool_id.get(), is_trigger.get());
        let label = action_label_of(is_trigger.get());
        view! {
            <ChoiceSelect label=label value=action_id choices=choices on_change=on_pick_action />
        }
    };
    // Keyed on the action and the field, so a row keeps its input while its value is typed.
    let fields = move || {
        let tool = tool_of(tool_id.get());
        let action = action_of(tool, &action_id.get());
        let keyed = action
            .fields
            .iter()
            .map(move |field| (format!("{} {}", action.id, field.id), field));
        keyed.collect::<Vec<_>>()
    };
    let field_row = move |(_, field): (String, &'static ToolField)| {
        let value = Signal::derive(move || step.with(|step| value_of(step, field.id)));
        view! { <ToolFieldRow field=field value=value on_change=on_change_field /> }
    };
    view! {
        <div class=GROUP>
            {header}
            {select}
            <For each=fields key=|(key, _)| key.clone() children=field_row />
        </div>
    }
}

/// The setup of a wait: how long the flow pauses.
#[component]
pub fn WaitFields(
    #[prop(into)] step: Signal<WaitStep>,
    on_change: Callback<WaitDuration>,
) -> impl IntoView {
    let duration = Signal::derive(move || step.with(|step| step.duration));
    view! {
        <div class=GROUP>
            <ChoiceSelect label="Wait for" value=duration choices=WAITS.to_vec() on_change=on_change />
            <p class=HINT>"A test run does not wait: it goes straight on"</p>
        </div>
    }
}

/// The setup of a loop: how many rounds it runs.
#[component]
pub fn LoopFields(
    #[prop(into)] step: Signal<LoopStep>,
    on_change: Callback<LoopRounds>,
) -> impl IntoView {
    let rounds = Signal::derive(move || step.with(|step| step.rounds));
    view! {
        <div class=GROUP>
            <ChoiceSelect
                label="Repeat what follows"
                value=rounds
                choices=ROUNDS.to_vec()
                on_change=on_change
            />
            <p class=HINT>"A test run plays one round"</p>
        </div>
    }
}

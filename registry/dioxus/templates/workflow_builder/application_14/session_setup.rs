use super::edits::{changed, changed_branch};
use super::flow::step_of;
use super::model::{
    AgentSetup, AgentStep, ApprovalSetup, ApprovalStep, BRANCH_MIN_OUTPUTS, BranchOutput,
    BranchStep, Creativity, LoopRounds, LoopStep, ModelId, OutputStep, PersonId, Step,
    TimeoutHours, TimeoutRule, ToolSetup, ToolStep, TriggerStep, WaitDuration, WaitStep,
    tool_setup_of,
};
use super::session::BuilderState;
use super::session_history::edited;
use super::tools::{action_of, tool_of, values_of};

/// `Partial<AgentSetup>`: the settings a change sets. The others stay as they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentPatch {
    pub instructions: Option<String>,
    pub model_id: Option<ModelId>,
    pub creativity: Option<Creativity>,
    pub streams: Option<bool>,
    pub remembers: Option<bool>,
    pub retries: Option<bool>,
    pub output_name: Option<String>,
    pub output_parts: Option<Vec<String>>,
}

/// `Partial<ApprovalSetup>`: the settings a change sets. The others stay as they are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ApprovalPatch {
    pub approver_id: Option<PersonId>,
    pub timeout_hours: Option<TimeoutHours>,
    pub on_timeout: Option<TimeoutRule>,
}

/// `Object.keys(patch).join(' ')`: the settings a change sets, as ndekoui names them, so edits
/// typed one after another continue one another.
fn keys_of(patch: &AgentPatch) -> String {
    let mut keys = Vec::new();
    if patch.instructions.is_some() {
        keys.push("instructions");
    }
    if patch.model_id.is_some() {
        keys.push("modelId");
    }
    if patch.creativity.is_some() {
        keys.push("creativity");
    }
    if patch.streams.is_some() {
        keys.push("streams");
    }
    if patch.remembers.is_some() {
        keys.push("remembers");
    }
    if patch.retries.is_some() {
        keys.push("retries");
    }
    if patch.output_name.is_some() {
        keys.push("outputName");
    }
    if patch.output_parts.is_some() {
        keys.push("outputParts");
    }
    keys.join(" ")
}

fn with_agent_patch(setup: &AgentSetup, patch: &AgentPatch) -> AgentSetup {
    let mut next = setup.clone();
    if let Some(value) = &patch.instructions {
        next.instructions = value.clone();
    }
    if let Some(value) = patch.model_id {
        next.model_id = value;
    }
    if let Some(value) = patch.creativity {
        next.creativity = value;
    }
    if let Some(value) = patch.streams {
        next.streams = value;
    }
    if let Some(value) = patch.remembers {
        next.remembers = value;
    }
    if let Some(value) = patch.retries {
        next.retries = value;
    }
    if let Some(value) = &patch.output_name {
        next.output_name = value.clone();
    }
    if let Some(value) = &patch.output_parts {
        next.output_parts = value.clone();
    }
    next
}

fn patched_agent(step: &Step, patch: &AgentPatch) -> Step {
    let Step::Agent(agent) = step else {
        return step.clone();
    };
    let setup = with_agent_patch(&agent.agent, patch);
    Step::Agent(AgentStep {
        agent: setup,
        ..agent.clone()
    })
}

pub fn agent_changed(state: &BuilderState, id: &str, patch: &AgentPatch) -> BuilderState {
    let workflow = changed(&state.workflow, id, |step| patched_agent(step, patch));
    let fields = keys_of(patch);
    let edit_key = format!("agent {id} {fields}");
    edited(state, workflow, Some(edit_key))
}

fn with_approval_patch(setup: &ApprovalSetup, patch: &ApprovalPatch) -> ApprovalSetup {
    let mut next = *setup;
    if let Some(value) = patch.approver_id {
        next.approver_id = value;
    }
    if let Some(value) = patch.timeout_hours {
        next.timeout_hours = value;
    }
    if let Some(value) = patch.on_timeout {
        next.on_timeout = value;
    }
    next
}

fn patched_approval(step: &Step, patch: &ApprovalPatch) -> Step {
    let Step::Approval(approval) = step else {
        return step.clone();
    };
    let setup = with_approval_patch(&approval.approval, patch);
    Step::Approval(ApprovalStep {
        approval: setup,
        ..approval.clone()
    })
}

pub fn approval_changed(state: &BuilderState, id: &str, patch: &ApprovalPatch) -> BuilderState {
    let workflow = changed(&state.workflow, id, |step| patched_approval(step, patch));
    edited(state, workflow, None)
}

/// The same product step, set up with `tool`.
fn with_tool(step: &Step, tool: ToolSetup) -> Step {
    match step {
        Step::Trigger(trigger) => Step::Trigger(TriggerStep {
            tool,
            ..trigger.clone()
        }),
        Step::Tool(action) => Step::Tool(ToolStep {
            tool,
            ..action.clone()
        }),
        Step::Output(output) => Step::Output(OutputStep {
            tool,
            ..output.clone()
        }),
        other => other.clone(),
    }
}

fn with_action(step: &Step, action_id: &str) -> Step {
    let Some(current) = tool_setup_of(step) else {
        return step.clone();
    };
    let tool = tool_of(current.tool_id);
    let action = action_of(tool, action_id);
    let values = values_of(action);
    let setup = ToolSetup {
        tool_id: tool.id,
        action_id: action.id.to_string(),
        values,
    };
    with_tool(step, setup)
}

/// Another action has other fields: they start from what the action holds by default.
pub fn action_picked(state: &BuilderState, id: &str, action_id: &str) -> BuilderState {
    let workflow = changed(&state.workflow, id, |step| with_action(step, action_id));
    edited(state, workflow, None)
}

fn with_value(step: &Step, field_id: &str, value: &str) -> Step {
    let Some(current) = tool_setup_of(step) else {
        return step.clone();
    };
    let mut setup = current.clone();
    setup.values.insert(field_id.to_string(), value.to_string());
    with_tool(step, setup)
}

pub fn field_changed(state: &BuilderState, id: &str, field_id: &str, value: &str) -> BuilderState {
    let workflow = changed(&state.workflow, id, |step| {
        with_value(step, field_id, value)
    });
    let edit_key = format!("field {id} {field_id}");
    edited(state, workflow, Some(edit_key))
}

fn with_duration(step: &Step, duration: WaitDuration) -> Step {
    let Step::Wait(wait) = step else {
        return step.clone();
    };
    Step::Wait(WaitStep {
        duration,
        ..wait.clone()
    })
}

pub fn wait_changed(state: &BuilderState, id: &str, duration: WaitDuration) -> BuilderState {
    let workflow = changed(&state.workflow, id, |step| with_duration(step, duration));
    edited(state, workflow, None)
}

fn with_rounds(step: &Step, rounds: LoopRounds) -> Step {
    let Step::Loop(repeat) = step else {
        return step.clone();
    };
    Step::Loop(LoopStep {
        rounds,
        ..repeat.clone()
    })
}

pub fn loop_changed(state: &BuilderState, id: &str, rounds: LoopRounds) -> BuilderState {
    let workflow = changed(&state.workflow, id, |step| with_rounds(step, rounds));
    edited(state, workflow, None)
}

fn with_output(branch: &BranchStep, output_id: &str) -> BranchStep {
    let rank = branch.outputs.len() + 1;
    let output = BranchOutput {
        id: output_id.to_string(),
        label: format!("Output {rank}"),
        steps: Vec::new(),
    };
    let mut next = branch.clone();
    next.outputs.push(output);
    next
}

pub fn output_added(state: &BuilderState, id: &str, output_id: &str) -> BuilderState {
    let workflow = changed_branch(&state.workflow, id, |branch| with_output(branch, output_id));
    let next = edited(state, workflow, None);
    BuilderState {
        spoken: "Output added".to_string(),
        ..next
    }
}

fn relabelled(branch: &BranchStep, output_id: &str, label: &str) -> BranchStep {
    let mut next = branch.clone();
    for output in &mut next.outputs {
        if output.id == output_id {
            output.label = label.to_string();
        }
    }
    next
}

pub fn output_renamed(
    state: &BuilderState,
    id: &str,
    output_id: &str,
    label: &str,
) -> BuilderState {
    let workflow = changed_branch(&state.workflow, id, |branch| {
        relabelled(branch, output_id, label)
    });
    let edit_key = format!("output {id} {output_id}");
    edited(state, workflow, Some(edit_key))
}

fn without_output(branch: &BranchStep, output_id: &str) -> BranchStep {
    if branch.outputs.len() <= BRANCH_MIN_OUTPUTS {
        return branch.clone();
    }
    let mut next = branch.clone();
    next.outputs.retain(|output| output.id != output_id);
    next
}

/// A branch keeps at least two outputs. The steps of the one that goes leave with it.
pub fn output_removed(state: &BuilderState, id: &str, output_id: &str) -> BuilderState {
    let workflow = changed_branch(&state.workflow, id, |branch| {
        without_output(branch, output_id)
    });
    let next = edited(state, workflow, None);
    BuilderState {
        spoken: "Output removed".to_string(),
        ..next
    }
}

fn saved_label_of(output: &BranchOutput, saved: &BranchStep) -> BranchOutput {
    let found = saved.outputs.iter().find(|entry| entry.id == output.id);
    let Some(found) = found else {
        return output.clone();
    };
    BranchOutput {
        label: found.label.clone(),
        ..output.clone()
    }
}

/// The values of a step as they were saved. For a branch that means the labels of its outputs:
/// the steps it holds are other steps, with their own reset.
fn reset_of(step: &Step, saved: &Step) -> Step {
    if step.kind() != saved.kind() {
        return step.clone();
    }
    let Step::Branch(branch) = step else {
        return saved.clone();
    };
    let Step::Branch(saved_branch) = saved else {
        return step.clone();
    };
    let outputs = branch
        .outputs
        .iter()
        .map(|output| saved_label_of(output, saved_branch))
        .collect();
    Step::Branch(BranchStep {
        name: saved_branch.name.clone(),
        outputs,
        ..branch.clone()
    })
}

fn is_relabelled(output: &BranchOutput, saved: &BranchStep) -> bool {
    let relabelled_output = saved_label_of(output, saved);
    relabelled_output.label != output.label
}

fn branch_differs(step: &BranchStep, saved: &BranchStep) -> bool {
    if step.name != saved.name {
        return true;
    }
    step.outputs
        .iter()
        .any(|output| is_relabelled(output, saved))
}

/// Whether Reset has something to give back: the step was saved once and reads differently now.
pub fn differs_from_saved(step: &Step, saved: Option<&Step>) -> bool {
    let Some(saved) = saved else {
        return false;
    };
    if let (Step::Branch(branch), Step::Branch(saved_branch)) = (step, saved) {
        return branch_differs(branch, saved_branch);
    }
    step != saved
}

pub fn step_reset(state: &BuilderState, id: &str) -> BuilderState {
    let Some(saved) = step_of(&state.saved_workflow, Some(id)) else {
        return state.clone();
    };
    let workflow = changed(&state.workflow, id, |step| reset_of(step, saved));
    let spoken = format!("{} is back to its saved values", saved.name());
    let next = edited(state, workflow, None);
    BuilderState { spoken, ..next }
}

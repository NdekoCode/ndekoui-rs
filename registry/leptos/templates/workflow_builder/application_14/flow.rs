use std::collections::{BTreeMap, BTreeSet};

use super::model::{BranchOutput, BranchStep, InsertAt, Step, StepKind, Workflow, tool_setup_of};

/// A step with its place in the flow: its rank when the flow is read from top to bottom, the outputs of a branch left to right.
#[derive(Clone, PartialEq, Debug)]
pub struct Placed {
    pub step: Step,
    pub position: usize,
    /// The label of the nearest output of a branch that holds the step.
    pub branch_label: Option<String>,
}

#[derive(Clone, Copy)]
struct Hold<'a> {
    list: &'a [Step],
    index: usize,
}

fn visit(steps: &[Step], branch_label: Option<&str>, into: &mut Vec<Placed>) {
    for step in steps {
        let position = into.len() + 1;
        into.push(Placed {
            step: step.clone(),
            position,
            branch_label: branch_label.map(str::to_string),
        });
        let Step::Branch(branch) = step else {
            continue;
        };
        for output in &branch.outputs {
            visit(&output.steps, Some(output.label.as_str()), into);
        }
    }
}

pub fn walk_of(workflow: &Workflow) -> Vec<Placed> {
    let mut placed = Vec::new();
    visit(&workflow.steps, None, &mut placed);
    placed
}

pub fn with_inside(step: &Step) -> Vec<Step> {
    let mut placed = Vec::new();
    visit(std::slice::from_ref(step), None, &mut placed);
    placed.into_iter().map(|entry| entry.step).collect()
}

fn trail_in<'a>(list: &'a [Step], id: &str) -> Option<Vec<Hold<'a>>> {
    for (index, step) in list.iter().enumerate() {
        let hold = Hold { list, index };
        if step.id() == id {
            return Some(vec![hold]);
        }
        let Step::Branch(branch) = step else {
            continue;
        };
        for output in &branch.outputs {
            let Some(inner) = trail_in(&output.steps, id) else {
                continue;
            };
            let mut trail = vec![hold];
            trail.extend(inner);
            return Some(trail);
        }
    }
    None
}

/// The lists that hold a step, from the flow itself down to the list the step sits in.
fn trail_of<'a>(workflow: &'a Workflow, id: &str) -> Option<Vec<Hold<'a>>> {
    trail_in(&workflow.steps, id)
}

/// The step with this id, looked for in the order of the flow.
fn found_in<'a>(steps: &'a [Step], id: &str) -> Option<&'a Step> {
    for step in steps {
        if step.id() == id {
            return Some(step);
        }
        let Step::Branch(branch) = step else {
            continue;
        };
        for output in &branch.outputs {
            let found = found_in(&output.steps, id);
            if found.is_some() {
                return found;
            }
        }
    }
    None
}

pub fn step_of<'a>(workflow: &'a Workflow, id: Option<&str>) -> Option<&'a Step> {
    let id = id?;
    found_in(&workflow.steps, id)
}

fn branch_of<'a>(workflow: &'a Workflow, id: &str) -> Option<&'a BranchStep> {
    let step = step_of(workflow, Some(id))?;
    let Step::Branch(branch) = step else {
        return None;
    };
    Some(branch)
}

fn trimmed_lower(text: &str) -> String {
    text.trim().to_lowercase()
}

/// The output of a branch whose label reads like `label`, whatever its case.
pub fn output_named<'a>(branch: &'a BranchStep, label: &str) -> Option<&'a BranchOutput> {
    let wanted = trimmed_lower(label);
    branch
        .outputs
        .iter()
        .find(|output| trimmed_lower(&output.label) == wanted)
}

/// What runs once a step is over: the next one of its list, or the one after the branch that holds it.
fn after_of<'a>(trail: &[Hold<'a>]) -> Option<&'a Step> {
    for hold in trail.iter().rev() {
        let next = hold.list.get(hold.index + 1);
        if next.is_some() {
            return next;
        }
    }
    None
}

pub fn successor_of(workflow: &Workflow, id: &str) -> Option<Step> {
    let trail = trail_of(workflow, id)?;
    let next = after_of(&trail)?;
    Some(next.clone())
}

/// What runs once the whole list that holds a step is over: the step where its branch joins, if it sits in one.
pub fn join_after(workflow: &Workflow, id: &str) -> Option<Step> {
    let trail = trail_of(workflow, id)?;
    let outer_count = trail.len().saturating_sub(1);
    let next = after_of(&trail[..outer_count])?;
    Some(next.clone())
}

/// An empty output hands over at once to the step where the outputs join.
pub fn first_of(workflow: &Workflow, branch: &BranchStep, output: &BranchOutput) -> Option<Step> {
    if let Some(first) = output.steps.first() {
        return Some(first.clone());
    }
    successor_of(workflow, &branch.id)
}

/// The steps after `id` in its own list, with all they hold. They are what a denied approval leaves out.
pub fn rest_after(workflow: &Workflow, id: &str) -> Vec<Step> {
    let Some(trail) = trail_of(workflow, id) else {
        return Vec::new();
    };
    let Some(hold) = trail.last() else {
        return Vec::new();
    };
    let rest = &hold.list[hold.index + 1..];
    rest.iter().flat_map(with_inside).collect()
}

/// Every step that has run when `id` starts: what comes before it in each list that holds it. The
/// other outputs of its own branch are left out, since they never run in the same pass.
pub fn upstream_of(workflow: &Workflow, id: &str) -> Vec<Placed> {
    let Some(trail) = trail_of(workflow, id) else {
        return Vec::new();
    };
    let mut ids = BTreeSet::new();
    for hold in &trail {
        let earlier = &hold.list[..hold.index];
        let steps: Vec<Step> = earlier.iter().flat_map(with_inside).collect();
        for step in steps {
            ids.insert(step.id().to_string());
        }
    }
    let placed = walk_of(workflow);
    placed
        .into_iter()
        .filter(|entry| ids.contains(entry.step.id()))
        .collect()
}

pub fn previous_of(workflow: &Workflow, id: &str) -> Option<Step> {
    let mut placed = walk_of(workflow);
    let index = placed.iter().position(|entry| entry.step.id() == id)?;
    if index == 0 {
        return None;
    }
    let previous = placed.swap_remove(index - 1);
    Some(previous.step)
}

pub struct Counts {
    pub steps: usize,
    pub branches: usize,
}

pub fn counts_of(workflow: &Workflow) -> Counts {
    let placed = walk_of(workflow);
    let mut branches = 0;
    for entry in &placed {
        if let Step::Branch(branch) = &entry.step {
            branches += branch.outputs.len();
        }
    }
    Counts {
        steps: placed.len(),
        branches,
    }
}

pub fn agent_count_of(workflow: &Workflow) -> usize {
    let placed = walk_of(workflow);
    let agents = placed
        .iter()
        .filter(|entry| entry.step.kind() == StepKind::Agent);
    agents.count()
}

pub fn node_press_key_of(step_id: &str) -> String {
    format!("node-{step_id}")
}

/// A step has one way out, a branch one for each output: that is enough to name an edge.
pub fn edge_id_of(from_id: &str, output_id: Option<&str>) -> String {
    let Some(output_id) = output_id else {
        return from_id.to_string();
    };
    format!("{from_id}:{output_id}")
}

/// The label each output of a branch carries on its edge, by the id of that edge.
pub fn output_labels_of(workflow: &Workflow) -> BTreeMap<String, String> {
    let mut labels = BTreeMap::new();
    for entry in walk_of(workflow) {
        let Step::Branch(branch) = &entry.step else {
            continue;
        };
        for output in &branch.outputs {
            let edge_id = edge_id_of(&branch.id, Some(&output.id));
            labels.insert(edge_id, output.label.clone());
        }
    }
    labels
}

fn shape_of_step(step: &Step) -> String {
    let Step::Branch(branch) = step else {
        return format!("[{:?},{:?}]", step.id(), step.kind());
    };
    let outputs: Vec<String> = branch.outputs.iter().map(shape_of_output).collect();
    format!(
        "[{:?},{:?},[{}]]",
        step.id(),
        step.kind(),
        outputs.join(",")
    )
}

fn shape_of_output(output: &BranchOutput) -> String {
    let steps: Vec<String> = output.steps.iter().map(shape_of_step).collect();
    format!("[{:?},[{}]]", output.id, steps.join(","))
}

/// What the layout reads: the ids, the kinds, the outputs of each branch and their order. Never a name or a setting.
pub fn structure_key_of(workflow: &Workflow) -> String {
    let steps: Vec<String> = workflow.steps.iter().map(shape_of_step).collect();
    format!("[{}]", steps.join(","))
}

fn picture_of(step: &Step) -> String {
    if let Step::Agent(agent) = step {
        return format!("[{:?},{}]", agent.seed, agent.series.number());
    }
    let Some(tool) = tool_setup_of(step) else {
        return "[]".to_string();
    };
    format!("[{:?}]", tool.tool_id.as_ref())
}

fn face_of_step(step: &Step) -> String {
    let picture = picture_of(step);
    let head = format!(
        "{:?},{:?},{:?},{picture}",
        step.id(),
        step.kind(),
        step.name()
    );
    let Step::Branch(branch) = step else {
        return format!("[{head}]");
    };
    let outputs: Vec<String> = branch.outputs.iter().map(face_of_output).collect();
    format!("[{head},[{}]]", outputs.join(","))
}

fn face_of_output(output: &BranchOutput) -> String {
    let steps: Vec<String> = output.steps.iter().map(face_of_step).collect();
    format!("[{:?},{:?},[{}]]", output.id, output.label, steps.join(","))
}

/// What the canvas shows: the structure, the names, the pictures and the labels of the outputs.
/// Instructions and the other settings are not in it, so typing them leaves the canvas as it is.
pub fn face_key_of(workflow: &Workflow) -> String {
    let steps: Vec<String> = workflow.steps.iter().map(face_of_step).collect();
    format!("[{:?},[{}]]", workflow.name, steps.join(","))
}

const AT_THE_END: &str = "at the end of the flow";

fn first_placement_of(workflow: &Workflow, branch_id: &str, output_id: &str) -> String {
    let branch = branch_of(workflow, branch_id);
    let output =
        branch.and_then(|branch| branch.outputs.iter().find(|entry| entry.id == output_id));
    let label = output.map_or("this output", |output| output.label.as_str());
    format!("first in {label}")
}

/// Where a new step would go, in words that follow "Add a step": after Track the parcel, first in Refund.
pub fn placement_of(workflow: &Workflow, at: &InsertAt) -> String {
    let step_id = match at {
        InsertAt::End => return AT_THE_END.to_string(),
        InsertAt::First {
            branch_id,
            output_id,
        } => return first_placement_of(workflow, branch_id, output_id),
        InsertAt::After { step_id } => step_id,
    };
    let Some(step) = step_of(workflow, Some(step_id)) else {
        return AT_THE_END.to_string();
    };
    if step.kind() == StepKind::Branch {
        return format!("where the outputs of {} join", step.name());
    }
    format!("after {}", step.name())
}

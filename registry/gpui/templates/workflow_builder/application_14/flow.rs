use std::collections::{BTreeMap, BTreeSet};

use super::model::{BranchOutput, BranchStep, InsertAt, Step, StepKind, Workflow, tool_setup_of};

#[derive(Clone, PartialEq, Debug)]
pub struct Placed {
    pub step: Step,
    pub position: usize,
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

fn trail_of<'a>(workflow: &'a Workflow, id: &str) -> Option<Vec<Hold<'a>>> {
    trail_in(&workflow.steps, id)
}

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

pub fn output_named<'a>(branch: &'a BranchStep, label: &str) -> Option<&'a BranchOutput> {
    let wanted = trimmed_lower(label);
    branch
        .outputs
        .iter()
        .find(|output| trimmed_lower(&output.label) == wanted)
}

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

pub fn join_after(workflow: &Workflow, id: &str) -> Option<Step> {
    let trail = trail_of(workflow, id)?;
    let outer_count = trail.len().saturating_sub(1);
    let next = after_of(&trail[..outer_count])?;
    Some(next.clone())
}

pub fn first_of(workflow: &Workflow, branch: &BranchStep, output: &BranchOutput) -> Option<Step> {
    if let Some(first) = output.steps.first() {
        return Some(first.clone());
    }
    successor_of(workflow, &branch.id)
}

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

#[derive(Clone)]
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

pub fn edge_id_of(from_id: &str, output_id: Option<&str>) -> String {
    let Some(output_id) = output_id else {
        return from_id.to_string();
    };
    format!("{from_id}:{output_id}")
}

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

pub fn placement_of(workflow: &Workflow, at: &InsertAt) -> String {
    let step_id = match at {
        InsertAt::End => return AT_THE_END.to_string(),
        InsertAt::First {
            branch_id,
            output_id,
        } => {
            return first_placement_of(workflow, branch_id, output_id);
        }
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

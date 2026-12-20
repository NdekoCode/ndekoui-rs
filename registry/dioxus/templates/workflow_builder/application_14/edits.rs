use super::model::{BranchOutput, BranchStep, InsertAt, Step, Workflow};

/// What an edit makes of the list that holds the step, or None when it leaves the list as it is.
type ListEdit<'e> = &'e dyn Fn(&[Step], usize) -> Option<Vec<Step>>;

/// Every list and step an edit does not touch stays as it was: None says nothing changed, so the
/// flow is not copied for nothing.
fn edited_where_held(steps: &[Step], id: &str, edit: ListEdit) -> Option<Vec<Step>> {
    let found = steps.iter().position(|step| step.id() == id);
    if let Some(index) = found {
        return edit(steps, index);
    }
    for (index, step) in steps.iter().enumerate() {
        let Some(edited) = edited_inside(step, id, edit) else {
            continue;
        };
        let mut next = steps.to_vec();
        next[index] = edited;
        return Some(next);
    }
    None
}

fn edited_inside(step: &Step, id: &str, edit: ListEdit) -> Option<Step> {
    let Step::Branch(branch) = step else {
        return None;
    };
    for (index, output) in branch.outputs.iter().enumerate() {
        let Some(steps) = edited_where_held(&output.steps, id, edit) else {
            continue;
        };
        let mut next = branch.clone();
        next.outputs[index].steps = steps;
        return Some(Step::Branch(next));
    }
    None
}

fn with_steps(workflow: &Workflow, steps: Option<Vec<Step>>) -> Workflow {
    let Some(steps) = steps else {
        return workflow.clone();
    };
    Workflow {
        name: workflow.name.clone(),
        steps,
    }
}

pub fn changed(workflow: &Workflow, id: &str, change: impl Fn(&Step) -> Step) -> Workflow {
    let edit = |list: &[Step], index: usize| {
        let next = change(&list[index]);
        if next == list[index] {
            return None;
        }
        let mut copy = list.to_vec();
        copy[index] = next;
        Some(copy)
    };
    let steps = edited_where_held(&workflow.steps, id, &edit);
    with_steps(workflow, steps)
}

pub fn removed(workflow: &Workflow, id: &str) -> Workflow {
    let edit = |list: &[Step], index: usize| {
        let mut copy = list.to_vec();
        copy.remove(index);
        Some(copy)
    };
    let steps = edited_where_held(&workflow.steps, id, &edit);
    with_steps(workflow, steps)
}

fn inserted_after(workflow: &Workflow, step_id: &str, step: &Step) -> Workflow {
    let edit = |list: &[Step], index: usize| {
        let mut copy = list.to_vec();
        copy.insert(index + 1, step.clone());
        Some(copy)
    };
    let steps = edited_where_held(&workflow.steps, step_id, &edit);
    with_steps(workflow, steps)
}

fn with_first(output: &BranchOutput, output_id: &str, step: &Step) -> BranchOutput {
    let mut next = output.clone();
    if output.id != output_id {
        return next;
    }
    next.steps.insert(0, step.clone());
    next
}

fn inserted_first(workflow: &Workflow, branch_id: &str, output_id: &str, step: &Step) -> Workflow {
    changed(workflow, branch_id, |held| {
        let Step::Branch(branch) = held else {
            return held.clone();
        };
        let has_output = branch.outputs.iter().any(|output| output.id == output_id);
        if !has_output {
            return held.clone();
        }
        let outputs = branch
            .outputs
            .iter()
            .map(|output| with_first(output, output_id, step))
            .collect();
        Step::Branch(BranchStep {
            outputs,
            ..branch.clone()
        })
    })
}

pub fn inserted(workflow: &Workflow, at: &InsertAt, step: &Step) -> Workflow {
    match at {
        InsertAt::After { step_id } => inserted_after(workflow, step_id, step),
        InsertAt::First {
            branch_id,
            output_id,
        } => inserted_first(workflow, branch_id, output_id, step),
        InsertAt::End => {
            let mut steps = workflow.steps.clone();
            steps.push(step.clone());
            with_steps(workflow, Some(steps))
        }
    }
}

/// Copies never share an id with what they come from: the copy takes the base, what it holds the base and a rank.
struct IdMint {
    base: String,
    count: usize,
}

impl IdMint {
    fn minted(&mut self) -> String {
        let rank = self.count;
        self.count += 1;
        if rank == 0 {
            return self.base.clone();
        }
        format!("{}-{rank}", self.base)
    }
}

fn copied_output(output: &BranchOutput, mint: &mut IdMint) -> BranchOutput {
    let id = mint.minted();
    let steps = output
        .steps
        .iter()
        .map(|step| copied_step(step, mint))
        .collect();
    BranchOutput {
        id,
        label: output.label.clone(),
        steps,
    }
}

fn copied_step(step: &Step, mint: &mut IdMint) -> Step {
    let id = mint.minted();
    match step {
        Step::Branch(branch) => {
            let outputs = branch
                .outputs
                .iter()
                .map(|output| copied_output(output, mint))
                .collect();
            Step::Branch(BranchStep {
                id,
                name: branch.name.clone(),
                outputs,
            })
        }
        Step::Agent(agent) => {
            let mut copy = agent.clone();
            copy.seed = id.clone();
            copy.id = id;
            Step::Agent(copy)
        }
        _ => step.with_id(id),
    }
}

pub fn copy_of(step: &Step, id_base: &str) -> Step {
    let mut mint = IdMint {
        base: id_base.to_string(),
        count: 0,
    };
    let copy = copied_step(step, &mut mint);
    let name = format!("{} copy", step.name());
    copy.with_name(name)
}

pub fn changed_branch(
    workflow: &Workflow,
    id: &str,
    change: impl Fn(&BranchStep) -> BranchStep,
) -> Workflow {
    changed(workflow, id, |step| {
        let Step::Branch(branch) = step else {
            return step.clone();
        };
        Step::Branch(change(branch))
    })
}

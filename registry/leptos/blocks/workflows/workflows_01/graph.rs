use super::data::{
    Connection, FieldId, OutputId, Step, StepKind, fields_of, output_word_of, outputs_of,
};

#[derive(Clone, PartialEq)]
pub struct Graph {
    pub steps: Vec<Step>,
    pub connections: Vec<Connection>,
}

pub fn step_of<'a>(steps: &'a [Step], id: Option<&str>) -> Option<&'a Step> {
    let id = id?;
    steps.iter().find(|step| step.id == id)
}

pub fn target_of(connections: &[Connection], from: &str, output: OutputId) -> Option<&'static str> {
    let link = connections.iter().find(|candidate| {
        let is_from = candidate.from == from;
        let is_output = candidate.output == output;
        is_from && is_output
    })?;
    Some(link.to)
}

fn leads_to(connections: &[Connection], start: &'static str, goal: &str) -> bool {
    let mut seen: Vec<&'static str> = Vec::new();
    let mut pending = vec![start];
    while let Some(current) = pending.pop() {
        if current == goal {
            return true;
        }
        if !seen.contains(&current) {
            seen.push(current);
            let links = connections.iter().filter(|link| link.from == current);
            let reached = links.map(|link| link.to);
            pending.extend(reached);
        }
    }
    false
}

/// Why a wire cannot go from one step to another.
enum Refusal {
    Missing,
    OwnStep,
    Start,
    Loop,
}

/// Why a wire cannot go from one step to another, or None when it can.
fn refusal_of(graph: &Graph, from: &str, to: &str) -> Option<Refusal> {
    let source = step_of(&graph.steps, Some(from));
    let target = step_of(&graph.steps, Some(to));
    let (Some(_), Some(target)) = (source, target) else {
        return Some(Refusal::Missing);
    };
    if from == to {
        return Some(Refusal::OwnStep);
    }
    if target.kind == StepKind::Trigger {
        return Some(Refusal::Start);
    }
    if leads_to(&graph.connections, target.id, from) {
        return Some(Refusal::Loop);
    }
    None
}

pub fn can_connect(graph: &Graph, from: &str, to: &str) -> bool {
    refusal_of(graph, from, to).is_none()
}

/// The steps a wire from `from` may land on.
pub fn targets_of(graph: &Graph, from: &str) -> Vec<Step> {
    let open = graph
        .steps
        .iter()
        .filter(|step| can_connect(graph, from, step.id));
    open.cloned().collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProblemField {
    Name,
    Value(FieldId),
}

#[derive(Clone, PartialEq)]
pub struct Problem {
    pub step_id: &'static str,
    pub line: String,
    /// The field to fill, when the problem is a missing value.
    pub field: Option<ProblemField>,
}

fn is_blank(value: &str) -> bool {
    value.trim().is_empty()
}

fn field_problems_of(step: &Step) -> Vec<Problem> {
    let mut problems = Vec::new();
    if is_blank(&step.name) {
        problems.push(Problem {
            step_id: step.id,
            line: "Name the step".to_string(),
            field: Some(ProblemField::Name),
        });
    }
    for spec in fields_of(step.kind) {
        if is_blank(step.value_of(spec.id)) {
            problems.push(Problem {
                step_id: step.id,
                line: spec.look.missing_line.to_string(),
                field: Some(ProblemField::Value(spec.id)),
            });
        }
    }
    problems
}

fn input_problems_of(graph: &Graph, step: &Step) -> Vec<Problem> {
    if step.kind == StepKind::Trigger {
        return Vec::new();
    }
    let is_reached = graph.connections.iter().any(|link| link.to == step.id);
    if is_reached {
        return Vec::new();
    }
    vec![Problem {
        step_id: step.id,
        line: "Nothing leads to this step".to_string(),
        field: None,
    }]
}

/// Both answers of a condition have to go somewhere. Any other step may end the flow.
fn output_problems_of(graph: &Graph, step: &Step) -> Vec<Problem> {
    if step.kind != StepKind::Condition {
        return Vec::new();
    }
    let outputs = outputs_of(StepKind::Condition).iter();
    let open = outputs.filter(|output| target_of(&graph.connections, step.id, **output).is_none());
    let problems = open.map(|output| Problem {
        step_id: step.id,
        line: format!("{} leads nowhere", output_word_of(*output)),
        field: None,
    });
    problems.collect()
}

pub fn problems_of(graph: &Graph) -> Vec<Problem> {
    let mut problems = Vec::new();
    for step in &graph.steps {
        problems.extend(field_problems_of(step));
        problems.extend(input_problems_of(graph, step));
        problems.extend(output_problems_of(graph, step));
    }
    problems
}

pub fn problems_of_step(problems: &[Problem], step_id: &str) -> Vec<Problem> {
    let own = problems.iter().filter(|problem| problem.step_id == step_id);
    own.cloned().collect()
}

#[derive(Clone, PartialEq)]
pub struct OutputLine {
    pub output: OutputId,
    pub word: &'static str,
    pub target: Option<Step>,
}

/// Where each way out of a step leads, for the inspector and for screen readers.
pub fn output_lines_of(graph: &Graph, step: &Step) -> Vec<OutputLine> {
    let lines = outputs_of(step.kind).iter().map(|output| {
        let target_id = target_of(&graph.connections, step.id, *output);
        let target = step_of(&graph.steps, target_id);
        OutputLine {
            output: *output,
            word: output_word_of(*output),
            target: target.cloned(),
        }
    });
    lines.collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Forward,
    Back,
    Next,
    Previous,
}

fn forward_of(graph: &Graph, id: &str) -> Option<&'static str> {
    let step = step_of(&graph.steps, Some(id))?;
    let outputs = outputs_of(step.kind).iter();
    let mut targets = outputs.filter_map(|output| target_of(&graph.connections, id, *output));
    targets.next()
}

fn back_of(graph: &Graph, id: &str) -> Option<&'static str> {
    let link = graph
        .connections
        .iter()
        .find(|candidate| candidate.to == id)?;
    Some(link.from)
}

/// The steps a fork leads to, in the order of its outputs.
fn siblings_of(graph: &Graph, id: &str) -> Vec<&'static str> {
    let source_id = back_of(graph, id);
    let Some(source) = step_of(&graph.steps, source_id) else {
        return Vec::new();
    };
    let mut siblings = Vec::new();
    for output in outputs_of(source.kind) {
        let target = target_of(&graph.connections, source.id, *output);
        let Some(target) = target else {
            continue;
        };
        if !siblings.contains(&target) {
            siblings.push(target);
        }
    }
    siblings
}

fn sibling_of(graph: &Graph, id: &str, is_after: bool) -> Option<&'static str> {
    let siblings = siblings_of(graph, id);
    let index = siblings.iter().position(|sibling| *sibling == id)?;
    if is_after {
        let next = siblings.get(index + 1)?;
        return Some(*next);
    }
    let before = index.checked_sub(1)?;
    let previous = siblings.get(before)?;
    Some(*previous)
}

/// The step an arrow key moves to: along a connection, or to the other branch of a fork.
pub fn neighbour_of(graph: &Graph, id: &str, step_move: Move) -> Option<&'static str> {
    match step_move {
        Move::Forward => forward_of(graph, id),
        Move::Back => back_of(graph, id),
        Move::Next => sibling_of(graph, id, true),
        Move::Previous => sibling_of(graph, id, false),
    }
}

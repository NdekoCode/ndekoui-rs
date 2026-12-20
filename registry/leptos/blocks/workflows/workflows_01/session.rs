use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::{
    CONNECTIONS, Connection, DEMO_INSTRUCTIONS, FieldId, OutputId, Step, initial_steps,
    output_word_of, outputs_of, shown_name_of,
};
use super::graph::{Graph, Problem, can_connect, problems_of, step_of, target_of};
use super::layout::Cell;

/// How a wire came to be: there from the start, let go by a hand where it now sits, or made from a
/// menu. Only the last one draws itself, since the two others are already where they belong.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    Placed,
    Dropped,
    Drawn,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Wire {
    pub from: &'static str,
    pub output: OutputId,
    pub to: &'static str,
    pub arrival: Arrival,
}

impl Wire {
    fn connection(&self) -> Connection {
        Connection {
            from: self.from,
            output: self.output,
            to: self.to,
        }
    }
}

/// A wire held out of a port: by a pointer, or by the demonstration. `to` is the step it would land
/// on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Wiring {
    pub from: &'static str,
    pub output: OutputId,
    pub to: Option<&'static str>,
}

#[derive(Clone, PartialEq)]
pub struct Removed {
    pub step: Step,
    index: usize,
    wires: Vec<Wire>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PublishState {
    Draft,
    Publishing,
    Live,
}

#[derive(Clone, PartialEq)]
pub struct BuilderState {
    pub steps: Vec<Step>,
    pub wires: Vec<Wire>,
    pub selected_id: Option<&'static str>,
    pub is_inspector_open: bool,
    pub wiring: Option<Wiring>,
    /// The step Undo brings back, with the wires it had.
    pub removed: Option<Removed>,
    pub publish: PublishState,
    /// The last change, said to screen readers.
    pub notice: String,
}

#[derive(Clone)]
pub enum BuilderAction {
    Selected {
        id: Option<&'static str>,
    },
    Opened {
        id: &'static str,
    },
    Closed,
    Renamed {
        id: &'static str,
        name: String,
    },
    FieldChanged {
        id: &'static str,
        field: FieldId,
        value: String,
    },
    WireStarted {
        from: &'static str,
        output: OutputId,
    },
    WireAimed {
        to: Option<&'static str>,
    },
    WireDropped,
    WireCancelled,
    Connected {
        from: &'static str,
        output: OutputId,
        to: &'static str,
    },
    Disconnected {
        from: &'static str,
        output: OutputId,
    },
    Moved {
        id: &'static str,
        cell: Cell,
    },
    Removed {
        id: &'static str,
    },
    Undone,
    UndoDismissed,
    PublishStarted,
    PublishDone,
    Restored,
}

type Beat = SessionStep<BuilderState, BuilderAction>;

fn placed(link: &Connection) -> Wire {
    Wire {
        from: link.from,
        output: link.output,
        to: link.to,
        arrival: Arrival::Placed,
    }
}

fn initial() -> BuilderState {
    let wires = CONNECTIONS.iter().map(placed);
    BuilderState {
        steps: initial_steps(),
        wires: wires.collect(),
        selected_id: None,
        is_inspector_open: false,
        wiring: None,
        removed: None,
        publish: PublishState::Draft,
        notice: String::new(),
    }
}

pub fn graph_of(state: &BuilderState) -> Graph {
    let connections = state.wires.iter().map(Wire::connection);
    Graph {
        steps: state.steps.clone(),
        connections: connections.collect(),
    }
}

fn problems_word_of(count: usize) -> String {
    if count == 1 {
        return "1 problem".to_string();
    }
    format!("{count} problems")
}

fn is_from_output(wire: &Wire, from: &str, output: OutputId) -> bool {
    let is_from = wire.from == from;
    let is_output = wire.output == output;
    is_from && is_output
}

fn touches(wire: &Wire, id: &str) -> bool {
    let is_from = wire.from == id;
    let is_to = wire.to == id;
    is_from || is_to
}

fn has_output(step: &Step, output: OutputId) -> bool {
    outputs_of(step.kind).contains(&output)
}

fn selected(state: &BuilderState, id: Option<&'static str>) -> BuilderState {
    let Some(id) = id else {
        return BuilderState {
            selected_id: None,
            is_inspector_open: false,
            ..state.clone()
        };
    };
    if step_of(&state.steps, Some(id)).is_none() {
        return state.clone();
    }
    BuilderState {
        selected_id: Some(id),
        ..state.clone()
    }
}

fn opened(state: &BuilderState, id: &'static str) -> BuilderState {
    if step_of(&state.steps, Some(id)).is_none() {
        return state.clone();
    }
    BuilderState {
        selected_id: Some(id),
        is_inspector_open: true,
        ..state.clone()
    }
}

fn with_step(state: &BuilderState, id: &str, change: impl Fn(&Step) -> Step) -> BuilderState {
    let steps = state.steps.iter().map(|step| {
        if step.id == id {
            return change(step);
        }
        step.clone()
    });
    BuilderState {
        steps: steps.collect(),
        publish: PublishState::Draft,
        notice: String::new(),
        ..state.clone()
    }
}

fn renamed(step: &Step, name: &str) -> Step {
    Step {
        name: name.to_string(),
        ..step.clone()
    }
}

fn with_value(step: &Step, field: FieldId, value: &str) -> Step {
    let mut values = step.values.clone();
    let found = values.iter_mut().find(|(id, _)| *id == field);
    if let Some((_, current)) = found {
        *current = value.to_string();
    } else {
        values.push((field, value.to_string()));
    }
    Step {
        values,
        ..step.clone()
    }
}

fn wire_started(state: &BuilderState, from: &'static str, output: OutputId) -> BuilderState {
    let source = step_of(&state.steps, Some(from));
    let has_way_out = source.is_some_and(|source| has_output(source, output));
    if !has_way_out {
        return state.clone();
    }
    let wiring = Wiring {
        from,
        output,
        to: None,
    };
    BuilderState {
        wiring: Some(wiring),
        ..state.clone()
    }
}

fn wire_aimed(state: &BuilderState, to: Option<&'static str>) -> BuilderState {
    let Some(wiring) = state.wiring else {
        return state.clone();
    };
    let graph = graph_of(state);
    let target = to.filter(|to| can_connect(&graph, wiring.from, to));
    if target == wiring.to {
        return state.clone();
    }
    let aimed = Wiring {
        to: target,
        ..wiring
    };
    BuilderState {
        wiring: Some(aimed),
        ..state.clone()
    }
}

fn connected_to(state: &BuilderState, link: Connection, arrival: Arrival) -> BuilderState {
    let source = step_of(&state.steps, Some(link.from));
    let target = step_of(&state.steps, Some(link.to));
    let (Some(source), Some(target)) = (source, target) else {
        return state.clone();
    };
    let graph = graph_of(state);
    let has_way_out = has_output(source, link.output);
    let is_allowed = has_way_out && can_connect(&graph, link.from, link.to);
    let current = target_of(&graph.connections, link.from, link.output);
    let is_same = current == Some(link.to);
    if !is_allowed || is_same {
        return state.clone();
    }
    let others = state
        .wires
        .iter()
        .filter(|wire| !is_from_output(wire, link.from, link.output));
    let mut wires: Vec<Wire> = others.copied().collect();
    wires.push(Wire {
        from: link.from,
        output: link.output,
        to: link.to,
        arrival,
    });
    let word = output_word_of(link.output);
    let source_name = shown_name_of(source);
    let target_name = shown_name_of(target);
    BuilderState {
        wires,
        publish: PublishState::Draft,
        notice: format!("{source_name}: {word} now leads to {target_name}"),
        ..state.clone()
    }
}

fn wire_dropped(state: &BuilderState) -> BuilderState {
    let Some(wiring) = state.wiring else {
        return state.clone();
    };
    let released = BuilderState {
        wiring: None,
        ..state.clone()
    };
    let Some(to) = wiring.to else {
        return released;
    };
    let link = Connection {
        from: wiring.from,
        output: wiring.output,
        to,
    };
    connected_to(&released, link, Arrival::Dropped)
}

fn disconnected(state: &BuilderState, from: &str, output: OutputId) -> BuilderState {
    let source = step_of(&state.steps, Some(from));
    let kept = state
        .wires
        .iter()
        .filter(|wire| !is_from_output(wire, from, output));
    let wires: Vec<Wire> = kept.copied().collect();
    let has_changed = wires.len() != state.wires.len();
    let Some(source) = source else {
        return state.clone();
    };
    if !has_changed {
        return state.clone();
    }
    let word = output_word_of(output);
    let name = shown_name_of(source);
    BuilderState {
        wires,
        publish: PublishState::Draft,
        notice: format!("{name}: {word} leads nowhere now"),
        ..state.clone()
    }
}

fn moved_step(step: &Step, id: &str, cell: Cell) -> Step {
    if step.id != id {
        return step.clone();
    }
    Step {
        level: cell.level,
        lane: cell.lane,
        ..step.clone()
    }
}

fn moved(state: &BuilderState, id: &str, cell: Cell) -> BuilderState {
    let Some(step) = step_of(&state.steps, Some(id)) else {
        return state.clone();
    };
    let is_same_level = step.level == cell.level;
    let is_same_lane = step.lane == cell.lane;
    if is_same_level && is_same_lane {
        return state.clone();
    }
    let steps = state
        .steps
        .iter()
        .map(|candidate| moved_step(candidate, id, cell));
    BuilderState {
        steps: steps.collect(),
        ..state.clone()
    }
}

fn removed(state: &BuilderState, id: &str) -> BuilderState {
    let index = state.steps.iter().position(|step| step.id == id);
    let Some(index) = index else {
        return state.clone();
    };
    let step = state.steps[index].clone();
    let cut = state.wires.iter().filter(|wire| touches(wire, id));
    let cut: Vec<Wire> = cut.copied().collect();
    let kept = state.wires.iter().filter(|wire| !touches(wire, id));
    let others = state.steps.iter().filter(|candidate| candidate.id != id);
    let was_selected = state.selected_id == Some(id);
    let mut selected_id = state.selected_id;
    let mut is_inspector_open = state.is_inspector_open;
    if was_selected {
        selected_id = None;
        is_inspector_open = false;
    }
    let notice = format!("{} removed. Undo is available", shown_name_of(&step));
    BuilderState {
        steps: others.cloned().collect(),
        wires: kept.copied().collect(),
        wiring: None,
        selected_id,
        is_inspector_open,
        removed: Some(Removed {
            step,
            index,
            wires: cut,
        }),
        publish: PublishState::Draft,
        notice,
    }
}

/// A wire comes back with its step only where it still fits: its port may have been used since.
fn rewired(state: BuilderState, wire: &Wire) -> BuilderState {
    let graph = graph_of(&state);
    let current = target_of(&graph.connections, wire.from, wire.output);
    let is_free = current.is_none();
    let fits = is_free && can_connect(&graph, wire.from, wire.to);
    if !fits {
        return state;
    }
    let mut wires = state.wires.clone();
    wires.push(placed(&wire.connection()));
    BuilderState { wires, ..state }
}

fn undone(state: &BuilderState) -> BuilderState {
    let Some(lost) = state.removed.clone() else {
        return state.clone();
    };
    let mut steps = state.steps.clone();
    let index = lost.index.min(steps.len());
    steps.insert(index, lost.step.clone());
    let mut next = BuilderState {
        steps,
        removed: None,
        ..state.clone()
    };
    for wire in &lost.wires {
        next = rewired(next, wire);
    }
    let notice = format!("{} is back", shown_name_of(&lost.step));
    BuilderState {
        selected_id: Some(lost.step.id),
        publish: PublishState::Draft,
        notice,
        ..next
    }
}

/// Publish refuses a workflow with problems and opens the first one, so the way on is in view.
fn refused(state: &BuilderState, problems: &[Problem]) -> BuilderState {
    let Some(first) = problems.first() else {
        return state.clone();
    };
    let Some(step) = step_of(&state.steps, Some(first.step_id)) else {
        return state.clone();
    };
    let count = problems_word_of(problems.len());
    let name = shown_name_of(step);
    let notice = format!("{count} to fix before publishing. {name}: {}", first.line);
    BuilderState {
        selected_id: Some(step.id),
        is_inspector_open: true,
        notice,
        ..state.clone()
    }
}

fn publish_started(state: &BuilderState) -> BuilderState {
    let graph = graph_of(state);
    let problems = problems_of(&graph);
    if !problems.is_empty() {
        return refused(state, &problems);
    }
    if state.publish != PublishState::Draft {
        return state.clone();
    }
    BuilderState {
        publish: PublishState::Publishing,
        removed: None,
        notice: String::new(),
        ..state.clone()
    }
}

fn publish_done(state: &BuilderState) -> BuilderState {
    if state.publish != PublishState::Publishing {
        return state.clone();
    }
    BuilderState {
        publish: PublishState::Live,
        notice: "Published. The workflow is live".to_string(),
        ..state.clone()
    }
}

fn reducer(state: &BuilderState, action: &BuilderAction) -> BuilderState {
    match action {
        BuilderAction::Selected { id } => selected(state, *id),
        BuilderAction::Opened { id } => opened(state, id),
        BuilderAction::Closed => BuilderState {
            is_inspector_open: false,
            ..state.clone()
        },
        BuilderAction::Renamed { id, name } => with_step(state, id, |step| renamed(step, name)),
        BuilderAction::FieldChanged { id, field, value } => {
            with_step(state, id, |step| with_value(step, *field, value))
        }
        BuilderAction::WireStarted { from, output } => wire_started(state, from, *output),
        BuilderAction::WireAimed { to } => wire_aimed(state, *to),
        BuilderAction::WireDropped => wire_dropped(state),
        BuilderAction::WireCancelled => BuilderState {
            wiring: None,
            ..state.clone()
        },
        BuilderAction::Connected { from, output, to } => {
            let link = Connection {
                from,
                output: *output,
                to,
            };
            connected_to(state, link, Arrival::Drawn)
        }
        BuilderAction::Disconnected { from, output } => disconnected(state, from, *output),
        BuilderAction::Moved { id, cell } => moved(state, id, *cell),
        BuilderAction::Removed { id } => removed(state, id),
        BuilderAction::Undone => undone(state),
        BuilderAction::UndoDismissed => BuilderState {
            removed: None,
            ..state.clone()
        },
        BuilderAction::PublishStarted => publish_started(state),
        BuilderAction::PublishDone => publish_done(state),
        BuilderAction::Restored => BuilderState {
            notice: "The sample workflow is back".to_string(),
            ..initial()
        },
    }
}

/// How long publishing takes before the workflow is live.
pub const PUBLISH_MS: u64 = 1400;

fn connecting_steps() -> Vec<Beat> {
    let started = BuilderAction::WireStarted {
        from: "size",
        output: OutputId::No,
    };
    let aimed = BuilderAction::WireAimed {
        to: Some("welcome"),
    };
    vec![
        SessionStep::new(1700.0, started)
            .by(StepBy::Demo)
            .press("port-size-no"),
        SessionStep::new(520.0, aimed).by(StepBy::Demo),
        SessionStep::new(900.0, BuilderAction::WireDropped).by(StepBy::Demo),
    ]
}

/// One problem is left, so this press is refused and opens the step that has it.
fn refused_step() -> Beat {
    SessionStep::new(1500.0, BuilderAction::PublishStarted)
        .by(StepBy::Demo)
        .press("publish")
}

/// The text arrives a few letters at a time: the whole builder renders again on each beat.
const TYPED_LETTERS: usize = 3;

fn ends_group(index: usize, last: usize) -> bool {
    let is_group_end = index % TYPED_LETTERS == TYPED_LETTERS - 1;
    let is_last = index == last;
    is_group_end || is_last
}

fn typed_texts_of(text: &str) -> Vec<String> {
    let prefixes = prefixes_of(text);
    let last = prefixes.len().saturating_sub(1);
    let numbered = prefixes.into_iter().enumerate();
    let kept = numbered.filter(|(index, _)| ends_group(*index, last));
    let texts = kept.map(|(_, prefix)| prefix);
    texts.collect()
}

fn typing_step_of(index: usize, value: String) -> Beat {
    let after = key_delay_of(index, 1300, 96);
    let action = BuilderAction::FieldChanged {
        id: "enrich",
        field: FieldId::Instructions,
        value,
    };
    SessionStep::new(after as f64, action).by(StepBy::Demo)
}

fn typing_steps() -> Vec<Beat> {
    let texts = typed_texts_of(DEMO_INSTRUCTIONS);
    let numbered = texts.into_iter().enumerate();
    let steps = numbered.map(|(index, value)| typing_step_of(index, value));
    steps.collect()
}

/// The last step is the system's answer, so it plays even once a person has taken over.
fn publishing_steps() -> Vec<Beat> {
    vec![
        SessionStep::new(1100.0, BuilderAction::PublishStarted)
            .by(StepBy::Demo)
            .press("publish"),
        SessionStep::new(PUBLISH_MS as f64, BuilderAction::PublishDone),
    ]
}

fn script() -> Vec<Beat> {
    let mut steps = connecting_steps();
    steps.push(refused_step());
    steps.extend(typing_steps());
    steps.extend(publishing_steps());
    steps
}

fn placed_again(wire: &Wire) -> Wire {
    Wire {
        arrival: Arrival::Placed,
        ..*wire
    }
}

/// Under reduced motion the builder rests on the most telling moment: every wire in place, one
/// problem left and the inspector open on the field that has it.
fn resting() -> BuilderState {
    let mut state = initial();
    let mut beats = connecting_steps();
    beats.push(refused_step());
    for beat in beats {
        state = reducer(&state, &beat.action);
    }
    let wires = state.wires.iter().map(placed_again);
    BuilderState {
        wires: wires.collect(),
        notice: String::new(),
        ..state
    }
}

const LOOP_AFTER_MS: f64 = 4200.0;

/// The session of the builder: the demonstration wires the No answer, is refused once, types the
/// missing instructions and publishes.
pub fn session() -> SessionConfig<BuilderState, BuilderAction> {
    SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
}

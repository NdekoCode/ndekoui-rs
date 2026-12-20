use std::collections::HashMap;

use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::ask::{ASK_EXAMPLE, wells_of_question};
use super::data::{DimensionId, FieldId, MeasureId};
use super::pivot::{
    Aggregation, EMPTY_WELLS, ValueSpec, WellId, Wells, placed, removed, swapped, with_aggregation,
    with_filter_value,
};

/// A field held over a well: the table already shows what dropping it
/// there gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preview {
    pub field: FieldId,
    pub well: WellId,
}

/// The drops of each field: a dropped chip lands where it was let go, it
/// does not fly from the list.
pub type Drops = HashMap<FieldId, u32>;

#[derive(Clone, Debug, PartialEq)]
pub struct PivotState {
    pub wells: Wells,
    pub preview: Option<Preview>,
    /// The groups whose rows are folded.
    pub collapsed: Vec<String>,
    pub question: String,
    pub has_ask_failed: bool,
    pub drops: Drops,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PivotAction {
    Previewed(Option<Preview>),
    Placed {
        field: FieldId,
        well: WellId,
        is_drop: bool,
    },
    Removed(FieldId),
    Aggregated {
        measure: MeasureId,
        aggregation: Aggregation,
    },
    FilterValue {
        field: DimensionId,
        value: &'static str,
    },
    Swapped,
    Cleared,
    FiltersCleared,
    GroupToggled(String),
    QuestionTyped(String),
    Asked,
}

type Step = SessionStep<PivotState, PivotAction>;

fn first_wells() -> Wells {
    Wells {
        filters: Vec::new(),
        columns: Vec::new(),
        rows: vec![DimensionId::Agent],
        values: vec![ValueSpec {
            measure: MeasureId::Cost,
            aggregation: Aggregation::Sum,
        }],
    }
}

pub fn initial() -> PivotState {
    PivotState {
        wells: first_wells(),
        preview: None,
        collapsed: Vec::new(),
        question: String::new(),
        has_ask_failed: false,
        drops: HashMap::new(),
    }
}

/// The wells the table is drawn from: the committed ones, or what the held
/// field would give.
pub fn shown_wells_of(wells: &Wells, preview: Option<Preview>) -> Wells {
    let Some(preview) = preview else {
        return wells.clone();
    };
    placed(wells, preview.field, preview.well)
}

/// Folded groups belong to the rows they were folded in.
fn with_wells(state: &PivotState, wells: Wells) -> PivotState {
    let is_same_rows = state.wells.rows == wells.rows;
    if is_same_rows {
        return PivotState {
            wells,
            preview: None,
            ..state.clone()
        };
    }
    PivotState {
        wells,
        preview: None,
        collapsed: Vec::new(),
        ..state.clone()
    }
}

fn placed_in(state: &PivotState, field: FieldId, well: WellId, is_drop: bool) -> PivotState {
    let wells = placed(&state.wells, field, well);
    let next = with_wells(state, wells);
    if !is_drop {
        return next;
    }
    let drop_count = state.drops.get(&field);
    let drop_count = drop_count.copied().unwrap_or_default();
    let mut drops = state.drops.clone();
    drops.insert(field, drop_count + 1);
    PivotState { drops, ..next }
}

fn group_toggled(state: &PivotState, key: &str) -> PivotState {
    let is_folded = state.collapsed.iter().any(|candidate| candidate == key);
    if is_folded {
        let kept = state.collapsed.iter().filter(|candidate| *candidate != key);
        let collapsed = kept.cloned().collect();
        return PivotState {
            collapsed,
            ..state.clone()
        };
    }
    let mut collapsed = state.collapsed.clone();
    collapsed.push(key.to_string());
    PivotState {
        collapsed,
        ..state.clone()
    }
}

fn asked(state: &PivotState) -> PivotState {
    let wells = wells_of_question(&state.question);
    let Some(wells) = wells else {
        return PivotState {
            has_ask_failed: true,
            ..state.clone()
        };
    };
    let next = with_wells(state, wells);
    PivotState {
        has_ask_failed: false,
        ..next
    }
}

pub fn reducer(state: &PivotState, action: &PivotAction) -> PivotState {
    match action {
        PivotAction::Previewed(preview) => PivotState {
            preview: *preview,
            ..state.clone()
        },
        PivotAction::Placed {
            field,
            well,
            is_drop,
        } => placed_in(state, *field, *well, *is_drop),
        PivotAction::Removed(field) => {
            let wells = removed(&state.wells, *field);
            with_wells(state, wells)
        }
        PivotAction::Aggregated {
            measure,
            aggregation,
        } => {
            let wells = with_aggregation(&state.wells, *measure, *aggregation);
            with_wells(state, wells)
        }
        PivotAction::FilterValue { field, value } => {
            let wells = with_filter_value(&state.wells, *field, value);
            with_wells(state, wells)
        }
        PivotAction::Swapped => {
            let wells = swapped(&state.wells);
            with_wells(state, wells)
        }
        PivotAction::Cleared => with_wells(state, EMPTY_WELLS),
        PivotAction::FiltersCleared => {
            let wells = Wells {
                filters: Vec::new(),
                ..state.wells.clone()
            };
            with_wells(state, wells)
        }
        PivotAction::GroupToggled(key) => group_toggled(state, key),
        PivotAction::QuestionTyped(text) => PivotState {
            question: text.clone(),
            has_ask_failed: false,
            ..state.clone()
        },
        PivotAction::Asked => asked(state),
    }
}

const CHUNK: usize = 3;

fn delay_of_chunk(index: usize) -> f64 {
    if index == 0 {
        return 1700.0;
    }
    70.0
}

fn demo_step(after: f64, action: PivotAction) -> Step {
    let step = SessionStep::new(after, action);
    step.by(StepBy::Demo)
}

fn pressing_step(after: f64, press: &'static str, action: PivotAction) -> Step {
    let step = demo_step(after, action);
    step.press(press)
}

/// The example question typed three letters at a time.
fn typing_steps() -> Vec<Step> {
    let mut steps = Vec::new();
    let length = ASK_EXAMPLE.len();
    let last = length + CHUNK;
    let ends = (CHUNK..last).step_by(CHUNK);
    for end in ends {
        let typed_end = end.min(length);
        let text = ASK_EXAMPLE[..typed_end].to_string();
        let after = delay_of_chunk(steps.len());
        let step = demo_step(after, PivotAction::QuestionTyped(text));
        steps.push(step);
    }
    steps
}

/// How long the demonstration holds a field over a well before it lets go.
const HOLD_MS: f64 = 1000.0;

/// Holds a field over a well, where the table already regroups, then drops
/// it there. `press` is the field's chip, `field-{key}`.
fn drag_steps(after: f64, press: &'static str, field: FieldId, well: WellId) -> Vec<Step> {
    let preview = Preview { field, well };
    let held = pressing_step(after, press, PivotAction::Previewed(Some(preview)));
    let dropped = demo_step(
        HOLD_MS,
        PivotAction::Placed {
            field,
            well,
            is_drop: false,
        },
    );
    vec![held, dropped]
}

fn building() -> Vec<Step> {
    let day = FieldId::Dimension(DimensionId::Day);
    let model = FieldId::Dimension(DimensionId::Model);
    let day_steps = drag_steps(1400.0, "field-day", day, WellId::Columns);
    let model_steps = drag_steps(1500.0, "field-model", model, WellId::Rows);
    [day_steps, model_steps].concat()
}

pub fn script() -> Vec<Step> {
    let coder = String::from("Coder");
    let folded = pressing_step(1700.0, "group-Coder", PivotAction::GroupToggled(coder));
    let asked = pressing_step(500.0, "ask", PivotAction::Asked);
    let swapped = pressing_step(2400.0, "swap", PivotAction::Swapped);
    [
        building(),
        vec![folded],
        typing_steps(),
        vec![asked, swapped],
    ]
    .concat()
}

/// Under reduced motion the table rests on cost by agent and model per
/// day, groups open.
pub fn resting() -> PivotState {
    let mut state = initial();
    for step in building() {
        state = reducer(&state, &step.action);
    }
    state
}

pub const LOOP_AFTER_MS: f64 = 3800.0;

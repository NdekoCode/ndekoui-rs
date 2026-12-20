use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::approval_card::ApprovalCard;
use super::catalog::PaletteEntry;
use super::flow::{Placed, node_press_key_of, placement_of};
use super::insert_button::InsertButton;
use super::layout::{Box, InsertPoint, NODE_HEIGHT, NODE_WIDTH};
use super::model::{ApprovalStep, InsertAt, Step, Workflow};
use super::node_card::NodeCard;
use super::run::{Decision, StepRun, StepStatus};
use super::samples::Sample;

fn asking_of(step: &Step, is_waiting: bool) -> Option<ApprovalStep> {
    let Step::Approval(approval) = step else {
        return None;
    };
    if !is_waiting {
        return None;
    }
    Some(approval.clone())
}

/// The step that waits sits above the ones under it, so its card covers them and not the other way round.
fn layer_of(is_waiting: bool) -> &'static str {
    if is_waiting {
        return "z-10";
    }
    "z-0"
}

fn is_waiting_of(step_run: Option<&StepRun>) -> bool {
    let status = step_run.map(|step_run| step_run.status);
    status == Some(StepStatus::Waiting)
}

/// The card of a step and what hangs from it take their size from the layout, so the two never disagree.
fn place_style_of(step_box: &Box) -> String {
    let place = format!("translate:{}px {}px", step_box.x, step_box.y);
    let size = format!("--step-width:{NODE_WIDTH}px;--step-height:{NODE_HEIGHT}px");
    format!("{place};{size}")
}

/// The points that hang from a step, placed from its corner. A point that moves is drawn again.
fn shifted_of(inserts: &[InsertPoint], step_box: &Box) -> Vec<InsertPoint> {
    let mut shifted = Vec::new();
    for insert in inserts {
        let moved = InsertPoint {
            x: insert.x - step_box.x,
            y: insert.y - step_box.y,
            ..insert.clone()
        };
        shifted.push(moved);
    }
    shifted
}

pub fn insert_key_of(insert: &InsertPoint) -> String {
    format!("{} {} {}", insert.id, insert.x, insert.y)
}

#[derive(Clone, Copy)]
pub struct StepActions {
    pub on_select: Callback<(String, bool)>,
    pub on_remove: Callback<String>,
    pub on_duplicate: Callback<String>,
    pub on_insert: Callback<(InsertAt, PaletteEntry)>,
    pub on_decide: Callback<Decision>,
}

/// One plus that adds a step at its point, with the words of the place it adds to.
pub fn insert_button_of(
    insert: InsertPoint,
    workflow: Signal<Workflow>,
    on_insert: Callback<(InsertAt, PaletteEntry)>,
) -> impl IntoView {
    let at = StoredValue::new(insert.at);
    let placement = Signal::derive(move || {
        let current = at.get_value();
        workflow.with(|workflow| placement_of(workflow, &current))
    });
    let pick = Callback::new(move |entry: PaletteEntry| {
        let current = at.get_value();
        on_insert.run((current, entry));
    });
    view! { <InsertButton x=insert.x y=insert.y placement=placement on_pick=pick /> }
}

/// One step of the list, with what the keyboard reaches right after it: its card when it waits for
/// a person, then the points where a step can be added before the next one.
#[component]
pub fn FlowStep(
    #[prop(into)] placed: Signal<Placed>,
    #[prop(into)] total: Signal<usize>,
    #[prop(into)] step_box: Signal<Box>,
    #[prop(into)] inserts: Signal<Vec<InsertPoint>>,
    #[prop(into)] workflow: Signal<Workflow>,
    /// The mark of this step in the run: a beat that touches another step leaves this one as it is.
    #[prop(into)]
    step_run: Signal<Option<StepRun>>,
    #[prop(into)] sample: Signal<&'static Sample>,
    #[prop(into)] is_selected: Signal<bool>,
    #[prop(into)] is_arrived: Signal<bool>,
    #[prop(into)] is_renaming: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    actions: StepActions,
    on_reveal: Callback<String>,
    on_start_rename: Callback<String>,
    on_settle_rename: Callback<(String, Option<String>, bool)>,
) -> impl IntoView {
    let step = Memo::new(move |_| placed.with(|placed| placed.step.clone()));
    let position = Memo::new(move |_| placed.with(|placed| placed.position));
    let branch_label = Memo::new(move |_| placed.with(|placed| placed.branch_label.clone()));
    let is_waiting = Memo::new(move |_| step_run.with(|step_run| is_waiting_of(step_run.as_ref())));
    let asking = Memo::new(move |_| {
        let waits = is_waiting.get();
        step.with(|step| asking_of(step, waits))
    });
    let is_pressed = Signal::derive(move || {
        let key = step.with(|step| node_press_key_of(step.id()));
        pressed.get() == Some(key.as_str())
    });
    let place_style = move || step_box.with(place_style_of);
    let place_class = move || {
        let base =
            "absolute top-0 left-0 transition-[translate] duration-300 ease-(--ease-out-strong)";
        cn(&[base, layer_of(is_waiting.get())])
    };
    let workflow_name = Signal::derive(move || workflow.with(|workflow| workflow.name.clone()));
    let approval_card = move || {
        let first = asking.get_untracked()?;
        let kept = StoredValue::new(first);
        let live = Signal::derive(move || {
            let current = asking.get();
            current.unwrap_or_else(|| kept.get_value())
        });
        let card = view! {
            <ApprovalCard
                step=live
                sample=sample
                workflow_name=workflow_name
                pressed=pressed
                on_decide=actions.on_decide
            />
        };
        Some(card)
    };
    let shifted = move || {
        let current_box = step_box.get();
        inserts.with(|inserts| shifted_of(inserts, &current_box))
    };
    let insert_button =
        move |insert: InsertPoint| insert_button_of(insert, workflow, actions.on_insert);
    view! {
        <li style=place_style class=place_class>
            <NodeCard
                step=step
                position=position
                total=total
                branch_label=branch_label
                step_run=step_run
                is_selected=is_selected
                is_arrived=is_arrived
                is_pressed=is_pressed
                is_renaming=is_renaming
                on_select=actions.on_select
                on_reveal=on_reveal
                on_remove=actions.on_remove
                on_duplicate=actions.on_duplicate
                on_start_rename=on_start_rename
                on_settle_rename=on_settle_rename
            />
            <Show when=move || asking.with(Option::is_some)>{approval_card}</Show>
            <For each=shifted key=insert_key_of children=insert_button />
        </li>
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::approval_card::ApprovalCard;
use super::catalog::PaletteEntry;
use super::flow::{Placed, node_press_key_of, placement_of};
use super::insert_button::InsertButton;
use super::layout::{self, InsertPoint, NODE_HEIGHT, NODE_WIDTH};
use super::model::{ApprovalStep, InsertAt, Step, Workflow};
use super::node_card::NodeCard;
use super::run::{Decision, StepRun, StepStatus};
use super::samples::SampleId;

fn asking_of(step: &Step, is_waiting: bool) -> Option<ApprovalStep> {
    if !is_waiting {
        return None;
    }
    let Step::Approval(approval) = step else {
        return None;
    };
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
    let status = step_run.map(|shown| shown.status);
    status == Some(StepStatus::Waiting)
}

/// One step of the list, with what the keyboard reaches right after it: its card when it waits for
/// a person, then the points where a step can be added before the next one. `area` is the box the
/// layout gives the step; `step_run` is the mark of this step in the run, so a beat that touches
/// another step leaves this one as it is.
#[component]
pub fn FlowStep(
    placed: Placed,
    total: usize,
    area: layout::Box,
    inserts: Vec<InsertPoint>,
    workflow: Workflow,
    #[props(!optional)] step_run: Option<StepRun>,
    sample_id: SampleId,
    is_selected: bool,
    is_arrived: bool,
    is_renaming: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_select: EventHandler<(String, bool)>,
    on_remove: EventHandler<String>,
    on_duplicate: EventHandler<String>,
    on_insert: EventHandler<(InsertAt, PaletteEntry)>,
    on_decide: EventHandler<Decision>,
    on_reveal: EventHandler<String>,
    on_start_rename: EventHandler<String>,
    on_settle_rename: EventHandler<(String, Option<String>, bool)>,
) -> Element {
    let step = placed.step;
    let is_waiting = is_waiting_of(step_run.as_ref());
    let asking = asking_of(&step, is_waiting);
    let press_key = node_press_key_of(step.id());
    let is_pressed = pressed == Some(press_key.as_str());
    let place_style = format!(
        "translate:{}px {}px;--step-width:{NODE_WIDTH}px;--step-height:{NODE_HEIGHT}px",
        area.x, area.y
    );
    let class = cn(&[
        "absolute top-0 left-0 transition-[translate] duration-300 ease-(--ease-out-strong)",
        layer_of(is_waiting),
    ]);
    let insert_buttons = inserts.into_iter().map(|insert| {
        let x = insert.x - area.x;
        let y = insert.y - area.y;
        let placement = placement_of(&workflow, &insert.at);
        let at = insert.at;
        let pick = move |entry: PaletteEntry| on_insert.call((at.clone(), entry));
        rsx! {
            InsertButton {
                key: "{insert.id}",
                x,
                y,
                placement,
                on_pick: pick,
            }
        }
    });
    rsx! {
        li { style: "{place_style}", class,
            NodeCard {
                step: step.clone(),
                position: placed.position,
                total,
                branch_label: placed.branch_label,
                step_run,
                is_selected,
                is_arrived,
                is_pressed,
                is_renaming,
                on_select,
                on_reveal,
                on_remove,
                on_duplicate,
                on_start_rename,
                on_settle_rename,
            }
            if let Some(asking) = asking {
                ApprovalCard {
                    step: asking,
                    sample_id,
                    workflow_name: workflow.name.clone(),
                    pressed,
                    on_decide,
                }
            }
            {insert_buttons}
        }
    }
}

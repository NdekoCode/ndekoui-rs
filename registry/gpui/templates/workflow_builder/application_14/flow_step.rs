use ndekoui_gpui::frames::BoxProbe;
use ndekoui_gpui::prelude::*;

use super::approval_card::ApprovalCard;
use super::catalog::PaletteEntry;
use super::flow::{Placed, node_press_key_of, placement_of};
use super::insert_button::InsertButton;
use super::layout;
use super::layout::InsertPoint;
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

fn layer_of(is_waiting: bool) -> Look {
    if is_waiting {
        return Look::new().z(10);
    }
    Look::new().z(0)
}

pub fn is_waiting_of(step_run: Option<&StepRun>) -> bool {
    let status = step_run.map(|shown| shown.status);
    status == Some(StepStatus::Waiting)
}

pub struct FlowStep {
    key: Key,
    placed: Placed,
    total: usize,
    area: layout::Box,
    inserts: Vec<InsertPoint>,
    workflow: Workflow,
    step_run: Option<StepRun>,
    sample_id: SampleId,
    is_selected: bool,
    is_arrived: bool,
    is_renaming: bool,
    pressed: Option<&'static str>,
    approval: BoxProbe,
    on_select: EventHandler<(String, bool)>,
    on_remove: EventHandler<String>,
    on_duplicate: EventHandler<String>,
    on_insert: EventHandler<(InsertAt, PaletteEntry)>,
    on_decide: EventHandler<Decision>,
    on_reveal: EventHandler<String>,
    on_start_rename: EventHandler<String>,
    on_settle_rename: EventHandler<(String, Option<String>, bool)>,
}

component!(FlowStep);

#[allow(dead_code)]
impl FlowStep {
    #[track_caller]
    pub fn new(
        placed: Placed,
        area: layout::Box,
        inserts: Vec<InsertPoint>,
        workflow: Workflow,
        sample_id: SampleId,
        approval: BoxProbe,
    ) -> Self {
        Self {
            key: Key::here(),
            placed,
            total: 0,
            area,
            inserts,
            workflow,
            step_run: None,
            sample_id,
            is_selected: false,
            is_arrived: false,
            is_renaming: false,
            pressed: None,
            approval,
            on_select: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            on_duplicate: Callback::new(|_| {}),
            on_insert: Callback::new(|_| {}),
            on_decide: Callback::new(|_| {}),
            on_reveal: Callback::new(|_| {}),
            on_start_rename: Callback::new(|_| {}),
            on_settle_rename: Callback::new(|_| {}),
        }
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    pub fn step_run(mut self, step_run: Option<StepRun>) -> Self {
        self.step_run = step_run;
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn is_arrived(mut self, is_arrived: bool) -> Self {
        self.is_arrived = is_arrived;
        self
    }

    pub fn is_renaming(mut self, is_renaming: bool) -> Self {
        self.is_renaming = is_renaming;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn((String, bool)) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn on_duplicate(mut self, on_duplicate: impl Fn(String) + 'static) -> Self {
        self.on_duplicate = Callback::new(on_duplicate);
        self
    }

    pub fn on_insert(mut self, on_insert: impl Fn((InsertAt, PaletteEntry)) + 'static) -> Self {
        self.on_insert = Callback::new(on_insert);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }

    pub fn on_reveal(mut self, on_reveal: impl Fn(String) + 'static) -> Self {
        self.on_reveal = Callback::new(on_reveal);
        self
    }

    pub fn on_start_rename(mut self, on_start_rename: impl Fn(String) + 'static) -> Self {
        self.on_start_rename = Callback::new(on_start_rename);
        self
    }

    pub fn on_settle_rename(
        mut self,
        on_settle_rename: impl Fn((String, Option<String>, bool)) + 'static,
    ) -> Self {
        self.on_settle_rename = Callback::new(on_settle_rename);
        self
    }
}

impl RenderOnce for FlowStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            placed,
            total,
            area,
            inserts,
            workflow,
            step_run,
            sample_id,
            is_selected,
            is_arrived,
            is_renaming,
            pressed,
            approval,
            on_select,
            on_remove,
            on_duplicate,
            on_insert,
            on_decide,
            on_reveal,
            on_start_rename,
            on_settle_rename,
            ..
        } = self;

        let step = placed.step;
        let is_waiting = is_waiting_of(step_run.as_ref());
        let asking = asking_of(&step, is_waiting);
        let press_key = node_press_key_of(step.id());
        let is_pressed = pressed == Some(press_key.as_str());
        let place_style = Look::new().translate(px(area.x as f32), px(area.y as f32));
        let look = cn([
            Look::new()
                .absolute()
                .top_0()
                .left_0()
                .transition(Moves::MOVE, 300, Curve::OutStrong),
            layer_of(is_waiting),
        ]);
        let insert_buttons = inserts.into_iter().map(|insert| {
            let x = insert.x - area.x;
            let y = insert.y - area.y;
            let placement = placement_of(&workflow, &insert.at);
            let at = insert.at;
            let pick = {
                let on_insert = on_insert.clone();
                move |entry: PaletteEntry| on_insert.call((at.clone(), entry))
            };
            InsertButton::new()
                .key(insert.id.clone())
                .x(x)
                .y(y)
                .placement(placement)
                .on_pick(pick)
                .into_any_element()
        });
        div()
            .look(cn([look, place_style]))
            .child(
                NodeCard::new(step.clone())
                    .position(placed.position)
                    .total(total)
                    .when_some(placed.branch_label, |parent, branch_label| {
                        parent.branch_label(branch_label)
                    })
                    .when_some(step_run, |parent, step_run| parent.step_run(step_run))
                    .is_selected(is_selected)
                    .is_arrived(is_arrived)
                    .is_pressed(is_pressed)
                    .is_renaming(is_renaming)
                    .on_select(move |event| on_select.call(event))
                    .on_reveal(move |event| on_reveal.call(event))
                    .on_remove(move |event| on_remove.call(event))
                    .on_duplicate(move |event| on_duplicate.call(event))
                    .on_start_rename(move |event| on_start_rename.call(event))
                    .on_settle_rename(move |event| on_settle_rename.call(event)),
            )
            .when_some(asking, |parent, asking| {
                parent.child(
                    ApprovalCard::new(asking, sample_id, approval)
                        .workflow_name(workflow.name.clone())
                        .pressed(pressed)
                        .on_decide(move |event| on_decide.call(event)),
                )
            })
            .children(insert_buttons)
    }
}

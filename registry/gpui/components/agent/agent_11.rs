use std::f64::consts::PI;

use gpui::Role;
use ndekoui_gpui::icons::{ChevronDownIcon, CircleIcon};
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::agent_run::RunAgent;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::crew::researcher;
use super::parts::use_open_state::use_open_state;

const HEADER_RING_SIZE: f64 = 28.0;

const HEADER_RING_STROKE: f64 = 3.0;

const STEP_RING_SIZE: f64 = 18.0;

const STEP_RING_STROKE: f64 = 2.5;

const TITLE: &str = "Prepare the Q3 vendor review";

const PROGRESS_STOPS: [f64; 3] = [22.0, 58.0, 86.0];

const LOOP_AFTER_MS: f64 = 3000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChecklistStepStatus {
    Pending,
    Running,
    Done,
}

impl ChecklistStepStatus {
    const fn name(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Done => "done",
        }
    }

    const fn word(self) -> &'static str {
        match self {
            Self::Pending => "Not started",
            Self::Running => "Running",
            Self::Done => "Done",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChecklistStep {
    pub id: &'static str,
    pub title: &'static str,
    pub status: ChecklistStepStatus,
    pub progress: Option<f64>,
    pub detail: Option<&'static str>,
}

#[derive(Clone)]
struct StepSpec {
    id: &'static str,
    title: &'static str,
    detail: &'static str,
}

const SPECS: [StepSpec; 5] = [
    StepSpec {
        id: "collect",
        title: "Collect the Q3 invoices",
        detail: "Reading 117 invoice lines",
    },
    StepSpec {
        id: "match",
        title: "Match each line to the price list",
        detail: "Comparing 42 products",
    },
    StepSpec {
        id: "flag",
        title: "Flag the lines above the list price",
        detail: "Checking 9 suspect lines",
    },
    StepSpec {
        id: "draft",
        title: "Draft the credit request",
        detail: "Writing to Brightmoor accounts",
    },
    StepSpec {
        id: "send",
        title: "Send the summary to finance",
        detail: "Preparing one email",
    },
];

fn circumference_of(size: f64, stroke: f64) -> f64 {
    let radius = (size - stroke) / 2.0;
    2.0 * PI * radius
}

fn is_done(step: &ChecklistStep) -> bool {
    step.status == ChecklistStepStatus::Done
}

fn progress_of(step: &ChecklistStep) -> f64 {
    step.progress.unwrap_or(0.0)
}

fn done_count_of(steps: &[ChecklistStep]) -> usize {
    let done = steps.iter().filter(|step| is_done(step));
    done.count()
}

fn whole_share_of(steps: &[ChecklistStep]) -> f64 {
    if steps.is_empty() {
        return 0.0;
    }
    let mut total = 0.0;
    for step in steps {
        if is_done(step) {
            total += 100.0;
        }
        if step.status == ChecklistStepStatus::Running {
            total += progress_of(step);
        }
    }
    let whole = steps.len() as f64 * 100.0;
    total / whole
}

fn is_complete_of(steps: &[ChecklistStep]) -> bool {
    let has_steps = !steps.is_empty();
    let done_count = done_count_of(steps);
    has_steps && done_count == steps.len()
}

fn title_tone_of(status: ChecklistStepStatus) -> Look {
    match status {
        ChecklistStepStatus::Done => Look::new().text_color(theme().muted_foreground),
        ChecklistStepStatus::Running => Look::new().text_color(theme().foreground),
        ChecklistStepStatus::Pending => Look::new().text_color(theme().foreground.opacity(0.7)),
    }
}

fn strike_of(status: ChecklistStepStatus) -> Look {
    if status == ChecklistStepStatus::Done {
        return Look::new().scale_x(1.0);
    }
    Look::new().scale_x(0.0)
}

fn ring_fill_of(is_complete: bool) -> Look {
    if is_complete {
        return Look::new().stroke(theme().success);
    }
    Look::new().stroke(theme().primary)
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn bounded_of(share: f64) -> f64 {
    let floored = share.max(0.0);
    floored.min(1.0)
}

struct Ring {
    key: Key,
    size: f64,
    stroke: f64,
    share: f64,
    fill_look: Look,
}

component!(Ring);

impl Ring {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            size: 0.0,
            stroke: 0.0,
            share: 0.0,
            fill_look: Look::new(),
        }
    }

    pub fn size(mut self, size: f64) -> Self {
        self.size = size;
        self
    }

    pub fn stroke(mut self, stroke: f64) -> Self {
        self.stroke = stroke;
        self
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }

    pub fn fill_look(mut self, fill_look: Look) -> Self {
        self.fill_look = fill_look;
        self
    }
}

impl RenderOnce for Ring {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            size,
            stroke,
            share,
            fill_look,
            ..
        } = self;

        let radius = (size - stroke) / 2.0;
        let center = size / 2.0;
        let circumference = circumference_of(size, stroke);
        let bounded = bounded_of(share);
        let dash_offset = circumference * (1.0 - bounded);
        let view_box = format!("0 0 {size} {size}");
        let fill = cn([
            Look::new()
                .transition(Moves::SIZE | Moves::COLORS, 500, Curve::OutStrong)
                .motion_reduce(|look| look.no_transition()),
            fill_look,
        ]);
        paint::vector_in(&view_box)
            .look(cn([
                Look::new().h(px(size as f32)),
                Look::new().w(px(size as f32)),
                Look::new().rotate(-90.0),
            ]))
            .data("aria-hidden", true)
            .shape(
                paint::circle(center as f32, center as f32, radius as f32)
                    .look(Look::new().stroke(theme().foreground.opacity(0.1)))
                    .attribute("fill", "none")
                    .attribute("stroke-width", stroke),
            )
            .shape(
                paint::circle(center as f32, center as f32, radius as f32)
                    .look(fill)
                    .attribute("fill", "none")
                    .attribute("stroke-width", stroke)
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-dasharray", circumference)
                    .attribute("stroke-dashoffset", dash_offset),
            )
    }
}

struct StepGlyph {
    key: Key,
    step: ChecklistStep,
}

component!(StepGlyph);

impl StepGlyph {
    #[track_caller]
    pub fn new(step: ChecklistStep) -> Self {
        Self {
            key: Key::here(),
            step,
        }
    }
}

impl RenderOnce for StepGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step, .. } = self;

        match step.status {
            ChecklistStepStatus::Pending => CircleIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground.opacity(0.6))
                        .size_4(),
                )
                .into_any_element(),
            ChecklistStepStatus::Running => Ring::new()
                .size(STEP_RING_SIZE)
                .stroke(STEP_RING_STROKE)
                .share(progress_of(&step) / 100.0)
                .fill_look(Look::new().stroke(theme().primary))
                .into_any_element(),
            ChecklistStepStatus::Done => DrawnCheck::new()
                .tone(DrawnCheckTone::Success)
                .entrance(DrawnCheckEntrance::Draw)
                .into_any_element(),
        }
    }
}

struct StepMark {
    key: Key,
    step: ChecklistStep,
}

component!(StepMark);

impl StepMark {
    #[track_caller]
    pub fn new(step: ChecklistStep) -> Self {
        Self {
            key: Key::here(),
            step,
        }
    }
}

impl RenderOnce for StepMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step, .. } = self;

        let word = step.status.word();
        div()
            .look(
                Look::new()
                    .flex()
                    .size_5()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center(),
            )
            .child(
                Swap::new()
                    .look(Look::new().size_5().justify_center())
                    .swap_key(step.status.name())
                    .content(move || StepGlyph::new(step.clone())),
            )
            .child(div().look(Look::new().sr_only()).child(word))
    }
}

fn shows_detail_of(step: &ChecklistStep) -> bool {
    let is_running = step.status == ChecklistStepStatus::Running;
    let has_detail = step.detail.is_some();
    is_running && has_detail
}

struct StepRow {
    key: Key,
    step: ChecklistStep,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(step: ChecklistStep) -> Self {
        Self {
            key: Key::here(),
            step,
        }
    }
}

impl RenderOnce for StepRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { step, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_presence = row_presence_of(should_reduce_motion());
        let is_running = step.status == ChecklistStepStatus::Running;
        let shows_detail = shows_detail_of(&step);
        let percent = progress_of(&step).round();
        let detail_presence = use_presence(window, cx, shows_detail, row_presence);
        let percent_presence = use_presence(window, cx, is_running, row_presence);
        let detail = step.detail.unwrap_or_default();
        let own_title_look = cn([
            Look::new()
                .block()
                .truncate()
                .text_size(px(13.0))
                .line_height(rems(1.25))
                .transition(Moves::COLORS, 300, Curve::OutStrong),
            title_tone_of(step.status),
        ]);
        let strike_look = cn([
            Look::new()
                .bg(theme().muted_foreground.opacity(0.7))
                .absolute()
                .left_0()
                .right_0()
                .top_2p5()
                .h_px()
                .origin(0.0, 0.5)
                .transition(Moves::MOVE, 300, Curve::OutStrong)
                .motion_reduce(|look| look.no_transition()),
            strike_of(step.status),
        ]);
        div()
            .look(Look::new().flex().items_start().gap_3().py_1p5())
            .child(StepMark::new(step.clone()))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(Look::new().relative().w_fit().max_w_full())
                            .child(div().look(own_title_look).child(step.title))
                            .child(div().look(strike_look).data("aria-hidden", true)),
                    )
                    .when(detail_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .block()
                                        .overflow_hidden()
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                    detail_presence.look(),
                                ]))
                                .child(detail)
                                .carried(detail_presence),
                        )
                    }),
            )
            .when(percent_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .flex_shrink_0()
                                .text_xs()
                                .line_height(rems(1.25)),
                            percent_presence.look(),
                        ]))
                        .child(MotionNumber::new().value(percent).suffix("%"))
                        .carried(percent_presence),
                )
            })
    }
}

#[derive(Clone, Debug, PartialEq)]
struct ChecklistState {
    steps: Vec<ChecklistStep>,
    is_open: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum ChecklistAction {
    Start(&'static str),
    Progress(&'static str, f64),
    Finish(&'static str),
    Open(bool),
    Hold,
}

fn pending_step(spec: &StepSpec) -> ChecklistStep {
    ChecklistStep {
        id: spec.id,
        title: spec.title,
        status: ChecklistStepStatus::Pending,
        progress: None,
        detail: None,
    }
}

fn initial() -> ChecklistState {
    let steps = SPECS.iter().map(pending_step);
    ChecklistState {
        steps: steps.collect(),
        is_open: true,
    }
}

fn with_step(
    state: &ChecklistState,
    id: &str,
    change: impl Fn(&ChecklistStep) -> ChecklistStep,
) -> ChecklistState {
    let steps = state.steps.iter().map(|step| {
        if step.id == id {
            return change(step);
        }
        step.clone()
    });
    ChecklistState {
        steps: steps.collect(),
        is_open: state.is_open,
    }
}

fn detail_of(id: &str) -> Option<&'static str> {
    let spec = SPECS.iter().find(|candidate| candidate.id == id);
    spec.map(|spec| spec.detail)
}

fn reducer(state: &ChecklistState, action: &ChecklistAction) -> ChecklistState {
    match action {
        ChecklistAction::Start(id) => with_step(state, id, |step| ChecklistStep {
            status: ChecklistStepStatus::Running,
            progress: Some(0.0),
            detail: detail_of(step.id),
            ..step.clone()
        }),
        ChecklistAction::Progress(id, percent) => with_step(state, id, |step| ChecklistStep {
            progress: Some(*percent),
            ..step.clone()
        }),
        ChecklistAction::Finish(id) => with_step(state, id, |step| ChecklistStep {
            status: ChecklistStepStatus::Done,
            progress: Some(100.0),
            detail: None,
            ..step.clone()
        }),
        ChecklistAction::Open(is_open) => ChecklistState {
            is_open: *is_open,
            ..state.clone()
        },
        ChecklistAction::Hold => state.clone(),
    }
}

type ChecklistScriptStep = SessionStep<ChecklistState, ChecklistAction>;

fn script_of_step(id: &'static str) -> Vec<ChecklistScriptStep> {
    let mut steps = vec![SessionStep::new(500.0, ChecklistAction::Start(id))];
    for percent in PROGRESS_STOPS {
        let progress = ChecklistAction::Progress(id, percent);
        steps.push(SessionStep::new(500.0, progress));
    }
    steps.push(SessionStep::new(450.0, ChecklistAction::Finish(id)));
    steps
}

fn script() -> Vec<ChecklistScriptStep> {
    let mut steps = Vec::new();
    for spec in &SPECS {
        let of_step = script_of_step(spec.id);
        steps.extend(of_step);
    }
    let close = SessionStep::new(1400.0, ChecklistAction::Open(false))
        .by(StepBy::Demo)
        .press("toggle");
    steps.push(close);
    steps.push(SessionStep::new(2600.0, ChecklistAction::Hold));
    steps
}

fn resting_step_of(index: usize, spec: &StepSpec) -> ChecklistStep {
    let pending = pending_step(spec);
    if index < 3 {
        return ChecklistStep {
            status: ChecklistStepStatus::Done,
            progress: Some(100.0),
            ..pending
        };
    }
    if index == 3 {
        return ChecklistStep {
            status: ChecklistStepStatus::Running,
            progress: Some(58.0),
            detail: Some(spec.detail),
            ..pending
        };
    }
    pending
}

fn resting() -> ChecklistState {
    let steps = SPECS
        .iter()
        .enumerate()
        .map(|(index, spec)| resting_step_of(index, spec));
    ChecklistState {
        steps: steps.collect(),
        is_open: true,
    }
}

fn announcement_of(steps: &[ChecklistStep]) -> String {
    let running = steps
        .iter()
        .position(|step| step.status == ChecklistStepStatus::Running);
    if let Some(index) = running {
        let position = index + 1;
        let title = steps[index].title;
        return format!("Step {position} of {}: {title}", steps.len());
    }
    let done_count = done_count_of(steps);
    if done_count == steps.len() {
        return "The checklist is done".to_string();
    }
    String::new()
}

pub struct Agent11 {
    key: Key,
}

component!(Agent11);
ndekoui_gpui::default_new!(Agent11);

#[allow(dead_code)]
impl Agent11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_over = state.steps.iter().all(is_done);
        let is_script_over = session.is_finished();
        let is_person_left = !is_autoplaying;
        let is_settled = is_script_over && is_person_left;
        let can_replay = is_over && is_settled;
        let announcement = announcement_of(&state.steps);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let is_toggle_pressed = session.pressed() == Some("toggle");
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(22.0))
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    TaskChecklist::new(researcher(), state.steps)
                        .title(TITLE)
                        .is_open(state.is_open)
                        .on_open_change({
                            let session = session.clone();
                            move |is_open: bool| session.act(ChecklistAction::Open(is_open))
                        })
                        .is_toggle_pressed(is_toggle_pressed),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay({
                        let session = session.clone();
                        move |_| session.restart()
                    })),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

struct TaskChecklist {
    key: Key,
    title: String,
    agent: RunAgent,
    steps: Vec<ChecklistStep>,
    is_open: Option<bool>,
    on_open_change: Option<EventHandler<bool>>,
    is_toggle_pressed: bool,
    look: Option<Look>,
}

component!(TaskChecklist);

impl TaskChecklist {
    #[track_caller]
    pub fn new(agent: RunAgent, steps: Vec<ChecklistStep>) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            agent,
            steps,
            is_open: None,
            on_open_change: None,
            is_toggle_pressed: false,
            look: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = Some(is_open);
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Some(Callback::new(on_open_change));
        self
    }

    pub fn is_toggle_pressed(mut self, is_toggle_pressed: bool) -> Self {
        self.is_toggle_pressed = is_toggle_pressed;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for TaskChecklist {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            agent,
            steps,
            is_open,
            on_open_change,
            is_toggle_pressed,
            look,
            ..
        } = self;

        let list_id = use_id(window, cx);
        let open_state = use_open_state(window, cx, is_open, true, on_open_change);
        let is_open = open_state.is_open;
        let done_count = done_count_of(&steps) as f64;
        let step_count = steps.len() as f64;
        let share = whole_share_of(&steps);
        let is_complete = is_complete_of(&steps);
        let ring_fill = ring_fill_of(is_complete);
        let label = format!("{}'s checklist: {title}", agent.name);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new()
                .bg(theme().card)
                .ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .p_2()
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ]),
            caller_looks,
        ]);
        let button_look = cn([
            Look::new()
                .flex()
                .min_h_12()
                .w_full()
                .cursor_pointer()
                .items_center()
                .gap_3()
                .rounded(theme().radius_lg)
                .px_2()
                .py_2()
                .text_left()
                .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
                .hover(|look| look.bg(theme().foreground.opacity(0.03)))
                .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
            pressed_quiet_of(is_toggle_pressed),
        ]);
        let chevron_look = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .size_4()
                .flex_shrink_0()
                .transition(Moves::MOVE, 200, Curve::OutStrong),
            chevron_turn_of(is_open),
        ]);
        div()
            .look(looks)
            .role(Role::Region)
            .aria_label(label)
            .child(
                html::button()
                    .look(button_look)
                    .aria_expanded(is_open)
                    .on_click(move |_| open_state.toggle())
                    .child(
                        AgentTile::new(agent.series)
                            .name(agent.name.clone())
                            .size(AgentTileSize::Lg),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(title),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(MotionNumber::new().value(done_count))
                                    .child(" of ")
                                    .child(MotionNumber::new().value(step_count))
                                    .child(" done"),
                            ),
                    )
                    .child(
                        Ring::new()
                            .size(HEADER_RING_SIZE)
                            .stroke(HEADER_RING_STROKE)
                            .share(share)
                            .fill_look(ring_fill),
                    )
                    .child(ChevronDownIcon::new().look(chevron_look)),
            )
            .child(
                Fold::new().open(is_open).id(list_id.clone()).child(
                    div()
                        .look(Look::new().flex().flex_col().px_2().pt_1().pb_2())
                        .role(Role::List)
                        .aria_label("Steps")
                        .children(
                            steps
                                .into_iter()
                                .map(|step| StepRow::new(step.clone()).key(step.id)),
                        ),
                ),
            )
    }
}

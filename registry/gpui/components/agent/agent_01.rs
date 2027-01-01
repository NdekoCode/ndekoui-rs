use std::collections::HashMap;

use gpui::{ClickEvent, Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArrowDownIcon, ArrowUpIcon, CheckIcon, ChevronDownIcon, ChevronsUpDownIcon, CircleCheckIcon,
    CircleIcon, CircleXIcon, ListCollapseIcon, LoaderIcon, MinusIcon, PencilIcon, PlusIcon, XIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Transition, TravelGroup, use_layout_slide,
    use_presence, use_presence_list, use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::{
    ApprovalDecision, ApprovalRequest, ApprovalStatus, PlanStep, PlanStepPatch, RiskLevel,
    RunAgent, RunEvent, RunOutcome, RunSnapshot, RunStatus, StepStatus, Timespan, format_duration,
    series_color_of,
};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::{fade_presence, row_presence_of, spring_of};
use crate::components::lib::words::{count_of, noun_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::chip::Chip;
use crate::components::ui::input::Input;
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::progress::{Progress, ProgressLabel};
use crate::components::ui::replay_button::ReplayButton;

use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::crew::{PAGE_ERROR, RUN_TITLE, planner};
use super::parts::demo::DECIDE_AFTER_MS;
use super::parts::focus_later::focus_later;
use super::parts::keyed_height::KeyedHeight;
use super::parts::relative_time::RelativeTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ChangeKind {
    Added,
    Skipped,
}

impl ChangeKind {
    const fn word(self) -> &'static str {
        match self {
            Self::Added => "Added",
            Self::Skipped => "Skipped",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct PlanChange {
    step_id: String,
    kind: ChangeKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlanPhase {
    Waiting,
    Editing,
    Running,
    Revised,
    Done,
    Failed,
    Stopped,
}

impl PlanPhase {
    const fn name(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Editing => "editing",
            Self::Running => "running",
            Self::Revised => "revised",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Waiting => "Needs your approval",
            Self::Editing => "Editing",
            Self::Running => "Running",
            Self::Revised => "Revised",
            Self::Done => "Done",
            Self::Failed => "Failed",
            Self::Stopped => "Stopped",
        }
    }

    const fn variant(self) -> BadgeVariant {
        match self {
            Self::Waiting => BadgeVariant::Warning,
            Self::Editing => BadgeVariant::Secondary,
            Self::Running => BadgeVariant::Info,
            Self::Revised => BadgeVariant::Info,
            Self::Done => BadgeVariant::Success,
            Self::Failed => BadgeVariant::Destructive,
            Self::Stopped => BadgeVariant::Secondary,
        }
    }
}

const fn step_status_word(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "Upcoming",
        StepStatus::Running => "Running",
        StepStatus::Done => "Done",
        StepStatus::Failed => "Failed",
        StepStatus::Skipped => "Skipped",
    }
}

fn plan_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_full()
        .items_start()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
}

fn step_button_look() -> Look {
    Look::new()
        .cursor_pointer()
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn highlight_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .absolute()
        .inset_0()
        .z(-10)
        .rounded(theme().radius_lg)
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn step_title_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .line_height(rems(1.25))
        .line_through()
        .transition(Moves::COLORS, 300, Curve::OutStrong)
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .mt_0p5()
        .size_4()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn add_step_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .text_color(theme().muted_foreground)
        .flex()
        .h_9()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .border_dashed()
        .px_3()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.text_color(theme().foreground)
                .bg(theme().foreground.opacity(0.03))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const TOGGLE_SELECTOR: &str = "[data-plan-toggle]";

fn is_pending_approval(approval: Option<&ApprovalRequest>) -> bool {
    approval.is_some_and(|request| request.status == ApprovalStatus::Pending)
}

fn phase_of(
    status: RunStatus,
    approval: Option<&ApprovalRequest>,
    changes: &[PlanChange],
    is_editing: bool,
) -> PlanPhase {
    if is_editing {
        return PlanPhase::Editing;
    }
    if is_pending_approval(approval) {
        return PlanPhase::Waiting;
    }
    if status == RunStatus::Done {
        return PlanPhase::Done;
    }
    if status == RunStatus::Failed {
        return PlanPhase::Failed;
    }
    if status == RunStatus::Cancelled {
        return PlanPhase::Stopped;
    }
    let has_changes = !changes.is_empty();
    if has_changes {
        return PlanPhase::Revised;
    }
    PlanPhase::Running
}

fn is_counted(step: &PlanStep) -> bool {
    step.status != StepStatus::Skipped
}

fn counted_steps_of(steps: &[PlanStep]) -> Vec<&PlanStep> {
    let counted = steps.iter().filter(|step| is_counted(step));
    counted.collect()
}

fn count_with_status(steps: &[&PlanStep], status: StepStatus) -> usize {
    let matching = steps.iter().filter(|step| step.status == status);
    matching.count()
}

fn share_of(part: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    let ratio = part as f64 / total as f64;
    ratio * 100.0
}

#[derive(Clone, Debug, PartialEq)]
struct CurrentStep {
    step: PlanStep,
    position: usize,
    total: usize,
}

fn current_step_of(steps: &[PlanStep]) -> Option<CurrentStep> {
    let counted = counted_steps_of(steps);
    let running_index = counted
        .iter()
        .position(|step| step.status == StepStatus::Running);
    let upcoming_index = counted
        .iter()
        .position(|step| step.status == StepStatus::Upcoming);
    let index = running_index.or(upcoming_index)?;
    let step = counted.get(index)?;
    let current = CurrentStep {
        step: PlanStep::clone(step),
        position: index + 1,
        total: counted.len(),
    };
    Some(current)
}

fn change_of(changes: &[PlanChange], step_id: &str) -> Option<PlanChange> {
    let found = changes.iter().find(|change| change.step_id == step_id);
    found.cloned()
}

fn listed<T>(item: Option<T>) -> Vec<T> {
    item.into_iter().collect()
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn title_tone_of(status: StepStatus) -> Look {
    if status == StepStatus::Skipped {
        return Look::new()
            .text_color(theme().muted_foreground)
            .text_decoration_color(theme().muted_foreground.opacity(0.7));
    }
    if status == StepStatus::Upcoming {
        return Look::new()
            .text_color(theme().foreground.opacity(0.7))
            .text_decoration_color(transparent_black());
    }
    Look::new()
        .text_color(theme().foreground)
        .text_decoration_color(transparent_black())
}

fn glyph_of(status: StepStatus) -> AnyElement {
    match status {
        StepStatus::Upcoming => CircleIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground.opacity(0.6))
                    .size_4(),
            )
            .into_any_element(),
        StepStatus::Running => LoaderIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_4()
                    .animate(Animation::Spin),
            )
            .into_any_element(),
        StepStatus::Done => CircleCheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground).size_4())
            .into_any_element(),
        StepStatus::Failed => CircleXIcon::new()
            .look(Look::new().text_color(theme().destructive_ink).size_4())
            .into_any_element(),
        StepStatus::Skipped => MinusIcon::new()
            .look(Look::new().text_color(theme().muted_foreground).size_4())
            .into_any_element(),
    }
}

fn failure_of(step: &PlanStep) -> Option<String> {
    let is_failed = step.status == StepStatus::Failed;
    let failure = step.detail.clone().unwrap_or_default();
    let has_failure = !failure.is_empty();
    let shows_failure = is_failed && has_failure;
    shows_failure.then_some(failure)
}

struct StepMark {
    key: Key,
    status: StepStatus,
}

component!(StepMark);

impl StepMark {
    #[track_caller]
    pub fn new(status: StepStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StepMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let word = step_status_word(status);
        div()
            .look(Look::new().flex().size_4().flex_shrink_0().mt_0p5())
            .child(
                Swap::new()
                    .look(Look::new().size_4())
                    .swap_key(status.name())
                    .content(move || glyph_of(status)),
            )
            .child(div().look(Look::new().sr_only()).child(word))
    }
}

struct StepTime {
    key: Key,
    step: PlanStep,
}

component!(StepTime);

impl StepTime {
    #[track_caller]
    pub fn new(step: PlanStep) -> Self {
        Self {
            key: Key::here(),
            step,
        }
    }
}

impl RenderOnce for StepTime {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step, .. } = self;

        let has_started = step.started_at.is_some();
        let is_running = step.status == StepStatus::Running;
        let item = step.timespan();
        if has_started {
            LiveDuration::new()
                .look(step_time_look())
                .item(item)
                .is_running(is_running)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

fn step_time_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .min_w_8()
        .flex_shrink_0()
        .text_right()
        .text_xs()
        .line_height(rems(1.25))
}

struct SubstepRow {
    key: Key,
    substep: PlanStep,
}

component!(SubstepRow);

impl SubstepRow {
    #[track_caller]
    pub fn new(substep: PlanStep) -> Self {
        Self {
            key: Key::here(),
            substep,
        }
    }
}

impl RenderOnce for SubstepRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { substep, .. } = self;

        let title_look = cn([
            Look::new().min_w_0().flex_1().line_height(rems(1.25)),
            title_tone_of(substep.status),
        ]);
        let title = substep.title.clone();
        div()
            .look(
                Look::new()
                    .flex()
                    .items_start()
                    .gap_2p5()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(StepMark::new(substep.status))
            .child(div().look(title_look).child(title))
            .child(StepTime::new(substep))
    }
}

struct SubstepList {
    key: Key,
    substeps: Vec<PlanStep>,
}

component!(SubstepList);

impl SubstepList {
    #[track_caller]
    pub fn new(substeps: Vec<PlanStep>) -> Self {
        Self {
            key: Key::here(),
            substeps,
        }
    }
}

impl RenderOnce for SubstepList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { substeps, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .pl_9()
                    .pr_2()
                    .pt_0p5()
                    .pb_2(),
            )
            .role(Role::List)
            .children(
                substeps
                    .into_iter()
                    .map(|substep| SubstepRow::new(substep.clone()).key(substep.id.clone())),
            )
    }
}

struct Highlight {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Highlight);

impl Highlight {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Highlight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div()
            .look(highlight_look())
            .data("aria-hidden", true)
            .carried(mark)
    }
}

struct ChangeChip {
    key: Key,
    kind: ChangeKind,
    presence: PresenceRow,
    motion: PresenceMotion,
    name: String,
    color: Hsla,
}

component!(ChangeChip);

impl ChangeChip {
    #[track_caller]
    pub fn new(
        kind: ChangeKind,
        color: Hsla,
        presence: PresenceRow,
        motion: PresenceMotion,
    ) -> Self {
        Self {
            key: Key::here(),
            kind,
            presence,
            motion,
            name: String::new(),
            color,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}

impl RenderOnce for ChangeChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            kind,
            presence,
            motion,
            name,
            color,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let word = kind.word();
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(Chip::new().color(color).child(format!("{word} by {name}")))
            .carried(presence)
    }
}

struct FailureLine {
    key: Key,
    text: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FailureLine);

impl FailureLine {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            presence,
            motion,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for FailureLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new()
                    .text_color(theme().destructive_ink)
                    .block()
                    .overflow_hidden()
                    .text_xs()
                    .line_height(rems(1.25)),
                presence.look(),
            ]))
            .child(text)
            .carried(presence)
    }
}

struct StepContent {
    key: Key,
    step: PlanStep,
    change: Option<PlanChange>,
    agent: RunAgent,
    has_substeps: bool,
    is_open: bool,
    is_current: bool,
    highlight: TravelGroup,
}

roots!(StepContent);

impl StepContent {
    #[track_caller]
    pub fn new(step: PlanStep, agent: RunAgent, highlight: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            step,
            change: None,
            agent,
            has_substeps: false,
            is_open: false,
            is_current: false,
            highlight,
        }
    }

    pub fn change(mut self, change: PlanChange) -> Self {
        self.change = Some(change);
        self
    }

    pub fn has_substeps(mut self, has_substeps: bool) -> Self {
        self.has_substeps = has_substeps;
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }
}

impl RenderRoots for StepContent {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            step,
            change,
            agent,
            has_substeps,
            is_open,
            is_current,
            highlight,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let row_motion = row_presence_of(reduce);
        let spring = spring_of(reduce);
        let fade = fade_presence();
        let failure = failure_of(&step);
        let failures = listed(failure);
        let failure_list = use_presence_list(
            window,
            cx,
            &failures,
            |_: &String| "failure",
            PresenceMode::Sync,
        );
        let failure_rows = failure_list.rows();
        let shown_changes = listed(change);
        let change_list = use_presence_list(
            window,
            cx,
            &shown_changes,
            |shown: &PlanChange| shown.kind,
            PresenceMode::Sync,
        );
        let change_rows = change_list.rows();
        let title_look = cn([step_title_look(), title_tone_of(step.status)]);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_open)]);
        let title = step.title.clone();
        let name = agent.name.clone();
        let color = series_color_of(agent.series);
        Roots::new()
            .when(is_current, |parent| {
                parent.child(Highlight::new(highlight, spring))
            })
            .child(StepMark::new(step.status))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_2()
                                    .gap_y_1(),
                            )
                            .child(div().look(title_look).child(title))
                            .children(change_rows.into_iter().map(|row| {
                                ChangeChip::new(row.item.kind, color, row.presence, fade)
                                    .key(format!("{:?}", row.key))
                                    .name(name.clone())
                            })),
                    )
                    .children(failure_rows.into_iter().map(|row| {
                        FailureLine::new(row.presence, row_motion)
                            .key(row.key)
                            .text(row.item.clone())
                    })),
            )
            .child(StepTime::new(step.clone()))
            .when(has_substeps, |parent| {
                parent.child(ChevronDownIcon::new().look(own_chevron_look))
            })
    }
}

struct StepItem {
    key: Key,
    step: PlanStep,
    presence: PresenceRow,
    motion: PresenceMotion,
    changes: Vec<PlanChange>,
    agent: RunAgent,
    current_id: Option<String>,
    toggled: Signal<HashMap<String, bool>>,
    highlight: TravelGroup,
}

component!(StepItem);

impl StepItem {
    #[track_caller]
    pub fn new(
        step: PlanStep,
        presence: PresenceRow,
        motion: PresenceMotion,
        changes: Vec<PlanChange>,
        agent: RunAgent,
        toggled: Signal<HashMap<String, bool>>,
        highlight: TravelGroup,
    ) -> Self {
        Self {
            key: Key::here(),
            step,
            presence,
            motion,
            changes,
            agent,
            current_id: None,
            toggled,
            highlight,
        }
    }

    pub fn current_id(mut self, current_id: impl Into<String>) -> Self {
        self.current_id = Some(current_id.into());
        self
    }
}

impl RenderOnce for StepItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            presence,
            motion,
            changes,
            agent,
            current_id,
            toggled,
            highlight,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let panel_id = use_id(window, cx);
        let substeps = step.substeps.clone().unwrap_or_default();
        let has_substeps = !substeps.is_empty();
        let is_plain = !has_substeps;
        let is_running = step.status == StepStatus::Running;
        let chosen = toggled.read().get(&step.id).copied();
        let is_open = chosen.unwrap_or(is_running);
        let change = change_of(&changes, &step.id);
        let is_current = current_id.as_deref() == Some(step.id.as_str());
        let toggled_id = step.id.clone();
        let toggle = {
            let is_open = is_open.clone();
            move |_: ClickEvent| {
                let chosen_open = toggled;
                let next = !is_open;
                chosen_open.with_mut(|all| {
                    all.insert(toggled_id.clone(), next);
                });
            }
        };
        let expanded = is_open.to_string();
        let button_look = cn([row_look(), step_button_look()]);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .when(has_substeps, |parent| {
                        parent.child(
                            html::button()
                                .look(button_look)
                                .aria_expanded(expanded == "true")
                                .on_click(toggle)
                                .children(
                                    StepContent::new(step.clone(), agent.clone(), highlight)
                                        .when_some(change.clone(), |parent, change| {
                                            parent.change(change)
                                        })
                                        .has_substeps(has_substeps)
                                        .is_open(is_open)
                                        .is_current(is_current)
                                        .roots(window, cx),
                                ),
                        )
                    })
                    .when(is_plain, |parent| {
                        parent.child(
                            div().look(row_look()).children(
                                StepContent::new(step.clone(), agent.clone(), highlight)
                                    .when_some(change.clone(), |parent, change| {
                                        parent.change(change)
                                    })
                                    .has_substeps(has_substeps)
                                    .is_open(is_open)
                                    .is_current(is_current)
                                    .roots(window, cx),
                            ),
                        )
                    })
                    .when(has_substeps, |parent| {
                        parent.child(
                            Fold::new()
                                .open(is_open)
                                .id(panel_id)
                                .child(SubstepList::new(substeps.clone())),
                        )
                    }),
            )
            .carried(presence)
    }
}

struct StepList {
    key: Key,
    steps: Vec<PlanStep>,
    changes: Vec<PlanChange>,
    agent: RunAgent,
    current_id: Option<String>,
}

component!(StepList);

impl StepList {
    #[track_caller]
    pub fn new(steps: Vec<PlanStep>, changes: Vec<PlanChange>, agent: RunAgent) -> Self {
        Self {
            key: Key::here(),
            steps,
            changes,
            agent,
            current_id: None,
        }
    }

    pub fn current_id(mut self, current_id: impl Into<String>) -> Self {
        self.current_id = Some(current_id.into());
        self
    }
}

impl RenderOnce for StepList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            steps,
            changes,
            agent,
            current_id,
            ..
        } = self;

        let toggled = use_signal(window, cx, HashMap::<String, bool>::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let highlight = use_travel_group(window, cx);
        let list = use_presence_list(
            window,
            cx,
            &steps,
            |step: &PlanStep| step.id.clone(),
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(Look::new().mx_neg_2().flex().flex_col())
            .role(Role::List)
            .aria_label("Steps")
            .children(rows.into_iter().map(|row| {
                StepItem::new(
                    row.item,
                    row.presence,
                    motion,
                    changes.clone(),
                    agent.clone(),
                    toggled,
                    highlight,
                )
                .key(row.key.clone())
                .when_some(current_id.clone(), |parent, current_id| {
                    parent.current_id(current_id)
                })
            }))
    }
}

#[derive(Clone, Debug, PartialEq)]
struct DraftStep {
    id: String,
    title: String,
    substeps: Option<Vec<PlanStep>>,
}

fn draft_of(step: &PlanStep) -> DraftStep {
    DraftStep {
        id: step.id.clone(),
        title: step.title.clone(),
        substeps: step.substeps.clone(),
    }
}

fn plan_step_of(draft: &DraftStep) -> PlanStep {
    let title = draft.title.trim().to_string();
    PlanStep {
        id: draft.id.clone(),
        title,
        status: StepStatus::Upcoming,
        substeps: draft.substeps.clone(),
        ..PlanStep::default()
    }
}

fn is_blank(draft: &DraftStep) -> bool {
    draft.title.trim().is_empty()
}

fn field_label_of(draft: &DraftStep, index: usize) -> String {
    if is_blank(draft) {
        let number = index + 1;
        return format!("step {number}");
    }
    draft.title.clone()
}

fn field_selector_of(step_id: &str) -> String {
    format!("[data-field=\"{step_id}\"]")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
}

impl Direction {
    const fn name(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

fn target_of(index: usize, direction: Direction, count: usize) -> Option<usize> {
    if direction == Direction::Up {
        return index.checked_sub(1);
    }
    let target = index + 1;
    let fits = target < count;
    fits.then_some(target)
}

fn moved_to(draft: Vec<DraftStep>, index: usize, target: usize) -> Vec<DraftStep> {
    let mut next = draft;
    let moved = next.remove(index);
    next.insert(target, moved);
    next
}

fn landing_button_of(target: usize, count: usize, direction: Direction) -> Direction {
    let is_at_top = target == 0;
    let is_at_bottom = target + 1 == count;
    if is_at_top {
        return Direction::Down;
    }
    if is_at_bottom {
        return Direction::Up;
    }
    direction
}

fn index_of(draft: &[DraftStep], step_id: &str) -> Option<usize> {
    draft.iter().position(|step| step.id == step_id)
}

fn neighbour_of(next: &[DraftStep], index: usize) -> Option<&DraftStep> {
    let at_place = next.get(index);
    if at_place.is_some() {
        return at_place;
    }
    let before = index.checked_sub(1)?;
    next.get(before)
}

fn selector_after_remove_of(neighbour: Option<&DraftStep>) -> String {
    let Some(neighbour) = neighbour else {
        return "[data-add-step]".to_string();
    };
    field_selector_of(&neighbour.id)
}

fn step_label_of(index: usize) -> String {
    let number = index + 1;
    format!("Step {number}")
}

#[derive(Clone, Debug, PartialEq)]
struct EditorRow {
    step: DraftStep,
    index: usize,
    count: usize,
}

fn order_key_of(draft: &[DraftStep]) -> String {
    let ids: Vec<&str> = draft.iter().map(|step| step.id.as_str()).collect();
    ids.join(" ")
}

fn editor_rows_of(draft: &[DraftStep]) -> Vec<EditorRow> {
    let count = draft.len();
    let rows = draft.iter().enumerate().map(|(index, step)| EditorRow {
        step: step.clone(),
        index,
        count,
    });
    rows.collect()
}

#[allow(dead_code)]
struct EditorItem {
    key: Key,
    row: EditorRow,
    presence: PresenceRow,
    motion: PresenceMotion,
    shows_errors: bool,
    error_id: String,
    is_last_step: bool,
    on_rename: EventHandler<(String, String)>,
    on_move: EventHandler<(String, Direction)>,
    on_remove: EventHandler<String>,
    on_save: EventHandler<()>,
}

component!(EditorItem);

#[allow(dead_code)]
impl EditorItem {
    #[track_caller]
    pub fn new(row: EditorRow, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            row,
            presence,
            motion,
            shows_errors: false,
            error_id: String::new(),
            is_last_step: false,
            on_rename: Callback::new(|_| {}),
            on_move: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn shows_errors(mut self, shows_errors: bool) -> Self {
        self.shows_errors = shows_errors;
        self
    }

    pub fn error_id(mut self, error_id: impl Into<String>) -> Self {
        self.error_id = error_id.into();
        self
    }

    pub fn is_last_step(mut self, is_last_step: bool) -> Self {
        self.is_last_step = is_last_step;
        self
    }

    pub fn on_rename(mut self, on_rename: impl Fn((String, String)) + 'static) -> Self {
        self.on_rename = Callback::new(on_rename);
        self
    }

    pub fn on_move(mut self, on_move: impl Fn((String, Direction)) + 'static) -> Self {
        self.on_move = Callback::new(on_move);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for EditorItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            presence,
            motion,
            shows_errors,
            is_last_step,
            on_rename,
            on_move,
            on_remove,
            on_save,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let id = row.step.id.clone();
        let substep_count = row.step.substeps.as_ref().map_or(0, Vec::len);
        let has_substeps = substep_count > 0;
        let kept = count_of(substep_count, "sub-step", None);
        let number = row.index + 1;
        let is_first = row.index == 0;
        let is_last = row.index + 1 == row.count;
        let label = field_label_of(&row.step, row.index);
        let field_label = step_label_of(row.index);
        let is_empty = is_blank(&row.step);
        let is_invalid = shows_errors && is_empty;
        let invalid = is_invalid.to_string();
        let title = row.step.title.clone();
        let renamed_id = id.clone();
        let rename = move |text: String| on_rename.call((renamed_id.clone(), text));
        let save_on_enter = move |event: KeyDownEvent| {
            if html::key_of(&event) != WebKey::Enter {
                return;
            }
            prevent_default();
            on_save.call(());
        };
        let up_id = id.clone();
        let move_up = {
            let on_move = on_move.clone();
            move |_: ClickEvent| on_move.call((up_id.clone(), Direction::Up))
        };
        let down_id = id.clone();
        let move_down = move |_: ClickEvent| on_move.call((down_id.clone(), Direction::Down));
        let removed_id = id.clone();
        let remove = move |_: ClickEvent| on_remove.call(removed_id.clone());
        let up_label = format!("Move {label} up");
        let down_label = format!("Move {label} down");
        let remove_label = format!("Remove {label}");
        let up_mark = format!("{id}-up");
        let down_mark = format!("{id}-down");
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2().px_1().py_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_4()
                                    .flex_shrink_0()
                                    .pt_2()
                                    .text_right()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(number.to_string()),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                Input::new()
                                    .value(title)
                                    .on_value_change(rename)
                                    .on_key_down(save_on_enter)
                                    .aria_label(field_label)
                                    .aria_invalid(invalid == "true")
                                    .placeholder("Name the step")
                                    .data("field", true)
                                    .data(format!("field={id}"), true),
                            )
                            .when(has_substeps, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .mt_1()
                                                .pl_0p5()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(format!("Keeps its {kept}")),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_shrink_0().items_center().pt_0p5())
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .disabled(is_first)
                                    .on_click(move_up)
                                    .aria_label(up_label)
                                    .data(format!("move={up_mark}"), true)
                                    .child(ArrowUpIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .disabled(is_last)
                                    .on_click(move_down)
                                    .aria_label(down_label)
                                    .data(format!("move={down_mark}"), true)
                                    .child(ArrowDownIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .disabled(is_last_step)
                                    .on_click(remove)
                                    .aria_label(remove_label)
                                    .child(XIcon::new()),
                            ),
                    ),
            )
            .carried(presence)
    }
}

struct PlanEditor {
    key: Key,
    steps: Vec<PlanStep>,
    on_cancel: EventHandler<()>,
    on_save: EventHandler<Vec<PlanStep>>,
}

component!(PlanEditor);

impl PlanEditor {
    #[track_caller]
    pub fn new(steps: Vec<PlanStep>) -> Self {
        Self {
            key: Key::here(),
            steps,
            on_cancel: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(Vec<PlanStep>) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for PlanEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            steps,
            on_cancel,
            on_save,
            ..
        } = self;

        let draft = use_signal(window, cx, || {
            let first_draft: Vec<DraftStep> = steps.iter().map(draft_of).collect();
            first_draft
        });
        let shows_errors = use_signal(window, cx, || false);
        let error_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let motion = row_presence_of(reduce);
        let spring = spring_of(reduce);
        let current = draft();
        let order_key = order_key_of(&current);
        let slide = use_layout_slide(window, cx);
        slide.follow(&order_key, &spring, reduce);
        let editor_rows = editor_rows_of(&current);
        let list = use_presence_list(
            window,
            cx,
            &editor_rows,
            |row: &EditorRow| row.step.id.clone(),
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let has_blank = current.iter().any(is_blank);
        let shows = shows_errors();
        let shows_blank_error = shows && has_blank;
        let is_last_step = current.len() == 1;
        let blank_presence = use_presence(window, cx, shows_blank_error, motion);
        use_effect(window, cx, || focus_later("[data-field]".to_string()));
        let rename = {
            let draft = draft.clone();
            move |(step_id, title): (String, String)| {
                draft.with_mut(|all| {
                    let found = all.iter_mut().find(|step| step.id == step_id);
                    if let Some(step) = found {
                        step.title = title;
                    }
                });
            }
        };
        let move_step = {
            let draft = draft.clone();
            move |(step_id, direction): (String, Direction)| {
                let current = draft.peek().clone();
                let Some(index) = index_of(&current, &step_id) else {
                    return;
                };
                let Some(target) = target_of(index, direction, current.len()) else {
                    return;
                };
                let next = moved_to(current, index, target);
                let count = next.len();
                draft.set(next);
                let landing = landing_button_of(target, count, direction);
                let selector = format!("[data-move=\"{step_id}-{}\"]", landing.name());
                focus_later(selector);
            }
        };
        let remove_step = {
            let draft = draft.clone();
            move |step_id: String| {
                let current = draft.peek().clone();
                let Some(index) = index_of(&current, &step_id) else {
                    return;
                };
                let next: Vec<DraftStep> = current
                    .into_iter()
                    .filter(|step| step.id != step_id)
                    .collect();
                let neighbour = neighbour_of(&next, index);
                let selector = selector_after_remove_of(neighbour);
                draft.set(next);
                focus_later(selector);
            }
        };
        let add_step = {
            let draft = draft.clone();
            move |_: ClickEvent| {
                let stamp = now_ms().floor();
                let id = format!("added-{stamp}");
                let selector = field_selector_of(&id);
                let added = DraftStep {
                    id,
                    title: String::new(),
                    substeps: None,
                };
                draft.with_mut(|all| all.push(added));
                focus_later(selector);
            }
        };
        let save = move |()| {
            let current = draft.peek().clone();
            let blank = current.iter().find(|step| is_blank(step));
            if let Some(blank) = blank {
                shows_errors.set(true);
                let selector = field_selector_of(&blank.id);
                focus_later(selector);
                return;
            }
            let plan_steps = current.iter().map(plan_step_of).collect();
            on_save.call(plan_steps);
        };
        let handle_keys = {
            let on_cancel = on_cancel.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) != WebKey::Escape {
                    return;
                }
                prevent_default();
                on_cancel.call(());
            }
        };
        html::tag()
            .look(Look::new().flex().flex_col().gap_3())
            .on_key_down(handle_keys)
            .child(
                div()
                    .look(Look::new().mx_neg_1().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Steps to edit")
                    .children(rows.into_iter().map(|row| {
                        EditorItem::new(row.item, row.presence, motion)
                            .key(row.key.clone())
                            .shows_errors(shows)
                            .error_id(error_id.clone())
                            .is_last_step(is_last_step)
                            .on_rename(rename)
                            .on_move(move_step)
                            .on_remove(remove_step)
                            .on_save(save.clone())
                    })),
            )
            .child(
                html::button()
                    .look(add_step_look())
                    .on_click(add_step)
                    .data("add-step", true)
                    .child(PlusIcon::new().look(Look::new().size_4()))
                    .child("Add a step"),
            )
            .when(blank_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .overflow_hidden()
                                .text_xs()
                                .line_height(rems(1.0)),
                            blank_presence.look(),
                        ]))
                        .child("Name every step, or remove the empty one")
                        .carried(blank_presence),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_end()
                            .gap_2(),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_cancel.call(()))
                            .child("Cancel"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .on_click(move |_| save(()))
                            .child(CheckIcon::new())
                            .child("Save plan"),
                    ),
            )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tally {
    total: usize,
    done: usize,
    failed: usize,
}

fn tally_of(steps: &[PlanStep]) -> Tally {
    let counted = counted_steps_of(steps);
    Tally {
        total: counted.len(),
        done: count_with_status(&counted, StepStatus::Done),
        failed: count_with_status(&counted, StepStatus::Failed),
    }
}

fn settled_share_of(tally: Tally) -> f64 {
    let settled = tally.done + tally.failed;
    share_of(settled, tally.total)
}

struct PlanProgress {
    key: Key,
    steps: Vec<PlanStep>,
    started_at: Option<f64>,
    ended_at: Option<f64>,
    is_live: bool,
}

component!(PlanProgress);

impl PlanProgress {
    #[track_caller]
    pub fn new(steps: Vec<PlanStep>) -> Self {
        Self {
            key: Key::here(),
            steps,
            started_at: None,
            ended_at: None,
            is_live: false,
        }
    }

    pub fn started_at(mut self, started_at: f64) -> Self {
        self.started_at = Some(started_at);
        self
    }

    pub fn ended_at(mut self, ended_at: f64) -> Self {
        self.ended_at = Some(ended_at);
        self
    }

    pub fn is_live(mut self, is_live: bool) -> Self {
        self.is_live = is_live;
        self
    }
}

impl RenderOnce for PlanProgress {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            steps,
            started_at,
            ended_at,
            is_live,
            ..
        } = self;

        let tally = tally_of(&steps);
        let value = settled_share_of(tally);
        let done = tally.done as f64;
        let total = tally.total as f64;
        let noun = noun_of(tally.total, "step", None);
        let failed = tally.failed;
        let has_failed = failed > 0;
        let has_started = started_at.is_some();
        let timespan = Timespan {
            started_at,
            ended_at,
        };
        Progress::new().value(value).child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .gap_3(),
                )
                .child(
                    ProgressLabel::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0))
                                .font_weight(FontWeight::NORMAL),
                        )
                        .child(MotionNumber::new().value(done))
                        .child(" of ")
                        .child(MotionNumber::new().value(total))
                        .child(format!(" {noun}"))
                        .when(has_failed, |parent| {
                            parent.child(
                                div()
                                    .look(Look::new().text_color(theme().destructive_ink))
                                    .child(format!(", {failed} failed")),
                            )
                        }),
                )
                .when(has_started, |parent| {
                    parent.child(
                        LiveDuration::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_8()
                                    .text_right()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .item(timespan)
                            .is_running(is_live),
                    )
                }),
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
struct FoldedView {
    key: String,
    phase: PlanPhase,
    step_count: usize,
    current: Option<CurrentStep>,
    run: Timespan,
}

fn folded_key_of(phase: PlanPhase, current: Option<&CurrentStep>) -> String {
    let step_key = current.map_or("none", |shown| shown.step.id.as_str());
    format!("{}-{step_key}", phase.name())
}

fn folded_view_of(phase: PlanPhase, steps: &[PlanStep], run: Timespan) -> FoldedView {
    let counted = counted_steps_of(steps);
    let current = current_step_of(steps);
    let key = folded_key_of(phase, current.as_ref());
    FoldedView {
        key,
        phase,
        step_count: counted.len(),
        current,
        run,
    }
}

fn folded_line_of(line: FoldedView) -> Roots {
    let step_count = count_of(line.step_count, "step", None);
    if line.phase == PlanPhase::Waiting {
        return Roots::new().child(format!("Plan of {step_count} waits for your approval"));
    }
    if line.phase == PlanPhase::Done {
        let end = line.run.ended_at.unwrap_or(0.0);
        let start = line.run.started_at.unwrap_or(0.0);
        let elapsed = end - start;
        let duration = format_duration(elapsed);
        return Roots::new().child(format!("Done: {step_count} in {duration}"));
    }
    let Some(current) = line.current else {
        let label = line.phase.label();
        return Roots::new().child(label);
    };
    let is_running = current.step.status == StepStatus::Running;
    let item = current.step.timespan();
    let position = current.position;
    let total = current.total;
    let title = current.step.title;
    Roots::new()
        .child(
            div()
                .look(Look::new().font_weight(FontWeight::MEDIUM))
                .child(format!("Step {position} of {total}:")),
        )
        .child(format!(" {title}"))
        .when(is_running, |parent| {
            parent.child(", ").child(
                LiveDuration::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .item(item)
                    .is_running(true),
            )
        })
}

struct FoldedLineRow {
    key: Key,
    line: FoldedView,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FoldedLineRow);

impl FoldedLineRow {
    #[track_caller]
    pub fn new(line: FoldedView, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            line,
            presence,
            motion,
        }
    }
}

impl RenderOnce for FoldedLineRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            line,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().block().truncate(), presence.look()]))
            .children(folded_line_of(line))
            .carried(presence)
    }
}

struct FoldedPlan {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    agent: RunAgent,
    phase: PlanPhase,
    steps: Vec<PlanStep>,
    started_at: Option<f64>,
    ended_at: Option<f64>,
}

component!(FoldedPlan);

impl FoldedPlan {
    #[track_caller]
    pub fn new(
        presence: PresenceRow,
        motion: PresenceMotion,
        agent: RunAgent,
        phase: PlanPhase,
        steps: Vec<PlanStep>,
    ) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            agent,
            phase,
            steps,
            started_at: None,
            ended_at: None,
        }
    }

    pub fn started_at(mut self, started_at: f64) -> Self {
        self.started_at = Some(started_at);
        self
    }

    pub fn ended_at(mut self, ended_at: f64) -> Self {
        self.ended_at = Some(ended_at);
        self
    }
}

impl RenderOnce for FoldedPlan {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            agent,
            phase,
            steps,
            started_at,
            ended_at,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let run = Timespan {
            started_at,
            ended_at,
        };
        let folded = folded_view_of(phase, &steps, run);
        let lines = use_swap(window, cx, &folded, |line: &FoldedView| line.key.clone());
        let line_rows = lines.rows();
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h_12()
                    .items_center()
                    .gap_2p5()
                    .py_2()
                    .pl_3()
                    .pr_12(),
                presence.look(),
            ]))
            .child(AgentTile::new(agent.series).name(agent.name.clone()))
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .children(line_rows.into_iter().map(|row| {
                        FoldedLineRow::new(row.item, row.presence, motion).key(row.key.clone())
                    })),
            )
            .carried(presence)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Pane {
    Steps,
    Editor,
}

fn pane_of(is_editing: bool) -> Pane {
    if is_editing {
        return Pane::Editor;
    }
    Pane::Steps
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Notice {
    Ask,
    Trace(f64),
}

impl Notice {
    const fn key(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Trace(_) => "trace",
        }
    }
}

fn notices_of(is_waiting: bool, shows_trace: bool, resolved_at: f64) -> Vec<Notice> {
    let mut notices = Vec::new();
    if is_waiting {
        notices.push(Notice::Ask);
    }
    if shows_trace {
        notices.push(Notice::Trace(resolved_at));
    }
    notices
}

struct PaneRow {
    key: Key,
    pane: Pane,
    presence: PresenceRow,
    motion: PresenceMotion,
    steps: Vec<PlanStep>,
    changes: Vec<PlanChange>,
    agent: RunAgent,
    current_id: Option<String>,
    on_cancel: EventHandler<()>,
    on_save: EventHandler<Vec<PlanStep>>,
}

component!(PaneRow);

impl PaneRow {
    #[track_caller]
    pub fn new(
        pane: Pane,
        presence: PresenceRow,
        motion: PresenceMotion,
        steps: Vec<PlanStep>,
        changes: Vec<PlanChange>,
        agent: RunAgent,
    ) -> Self {
        Self {
            key: Key::here(),
            pane,
            presence,
            motion,
            steps,
            changes,
            agent,
            current_id: None,
            on_cancel: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn current_id(mut self, current_id: impl Into<String>) -> Self {
        self.current_id = Some(current_id.into());
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(Vec<PlanStep>) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for PaneRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            pane,
            presence,
            motion,
            steps,
            changes,
            agent,
            current_id,
            on_cancel,
            on_save,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let is_editor = pane == Pane::Editor;
        let is_steps = !is_editor;
        div()
            .look(presence.look())
            .when(is_editor, |parent| {
                parent.child(
                    PlanEditor::new(steps.clone())
                        .on_cancel(move |event| on_cancel.call(event))
                        .on_save(move |event| on_save.call(event)),
                )
            })
            .when(is_steps, |parent| {
                parent.child(
                    StepList::new(steps.clone(), changes.clone(), agent.clone())
                        .when_some(current_id.clone(), |parent, current_id| {
                            parent.current_id(current_id)
                        }),
                )
            })
            .carried(presence)
    }
}

struct NoticeRow {
    key: Key,
    notice: Notice,
    presence: PresenceRow,
    motion: PresenceMotion,
    agent_name: String,
    is_approve_pressed: bool,
    on_edit: EventHandler<()>,
    on_approve: EventHandler<()>,
}

component!(NoticeRow);

impl NoticeRow {
    #[track_caller]
    pub fn new(notice: Notice, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            notice,
            presence,
            motion,
            agent_name: String::new(),
            is_approve_pressed: false,
            on_edit: Callback::new(|_| {}),
            on_approve: Callback::new(|_| {}),
        }
    }

    pub fn agent_name(mut self, agent_name: impl Into<String>) -> Self {
        self.agent_name = agent_name.into();
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(()) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }
}

impl RenderOnce for NoticeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            notice,
            presence,
            motion,
            agent_name,
            is_approve_pressed,
            on_edit,
            on_approve,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let Notice::Trace(resolved_at) = notice else {
            let approve_look = pressed_solid_of(is_approve_pressed);
            return div()
                .look(cn([
                    Look::new()
                        .flex()
                        .min_h_8()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_x_3()
                        .gap_y_2(),
                    presence.look(),
                ]))
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(format!("{agent_name} starts once you approve")),
                )
                .child(
                    div()
                        .look(Look::new().flex().items_center().gap_2())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_edit.call(()))
                                .data("plan-action=edit", true)
                                .child(PencilIcon::new())
                                .child("Edit plan"),
                        )
                        .child(
                            Button::new()
                                .look(approve_look)
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_approve.call(()))
                                .data("plan-action=approve", true)
                                .child(CheckIcon::new())
                                .child("Approve plan"),
                        ),
                )
                .carried(presence)
                .into_any_element();
        };
        div()
            .look(cn([
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .min_h_8()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0)),
                presence.look(),
            ]))
            .child(
                CheckIcon::new().look(
                    Look::new()
                        .text_color(theme().success_foreground)
                        .size_3p5()
                        .flex_shrink_0(),
                ),
            )
            .child(
                html::inline()
                    .child("You approved this plan, ")
                    .child(RelativeTime::new().at(resolved_at)),
            )
            .carried(presence)
            .into_any_element()
    }
}

#[allow(dead_code)]
struct FullPlan {
    key: Key,
    body_id: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    goal: &'static str,
    agent: RunAgent,
    phase: PlanPhase,
    steps: Vec<PlanStep>,
    changes: Vec<PlanChange>,
    current_id: Option<String>,
    started_at: Option<f64>,
    ended_at: Option<f64>,
    is_live: bool,
    is_editing: bool,
    notices: Vec<Notice>,
    is_approve_pressed: bool,
    on_edit: EventHandler<()>,
    on_approve: EventHandler<()>,
    on_cancel: EventHandler<()>,
    on_save: EventHandler<Vec<PlanStep>>,
}

component!(FullPlan);

#[allow(dead_code)]
impl FullPlan {
    #[track_caller]
    pub fn new(
        presence: PresenceRow,
        motion: PresenceMotion,
        agent: RunAgent,
        phase: PlanPhase,
        steps: Vec<PlanStep>,
        changes: Vec<PlanChange>,
        notices: Vec<Notice>,
    ) -> Self {
        Self {
            key: Key::here(),
            body_id: String::new(),
            presence,
            motion,
            goal: "",
            agent,
            phase,
            steps,
            changes,
            current_id: None,
            started_at: None,
            ended_at: None,
            is_live: false,
            is_editing: false,
            notices,
            is_approve_pressed: false,
            on_edit: Callback::new(|_| {}),
            on_approve: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn body_id(mut self, body_id: impl Into<String>) -> Self {
        self.body_id = body_id.into();
        self
    }

    pub fn goal(mut self, goal: &'static str) -> Self {
        self.goal = goal;
        self
    }

    pub fn current_id(mut self, current_id: impl Into<String>) -> Self {
        self.current_id = Some(current_id.into());
        self
    }

    pub fn started_at(mut self, started_at: f64) -> Self {
        self.started_at = Some(started_at);
        self
    }

    pub fn ended_at(mut self, ended_at: f64) -> Self {
        self.ended_at = Some(ended_at);
        self
    }

    pub fn is_live(mut self, is_live: bool) -> Self {
        self.is_live = is_live;
        self
    }

    pub fn is_editing(mut self, is_editing: bool) -> Self {
        self.is_editing = is_editing;
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(()) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(Vec<PlanStep>) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for FullPlan {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            goal,
            agent,
            phase,
            steps,
            changes,
            current_id,
            started_at,
            ended_at,
            is_live,
            is_editing,
            notices,
            is_approve_pressed,
            on_edit,
            on_approve,
            on_cancel,
            on_save,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let pane = pane_of(is_editing);
        let panes = use_swap(window, cx, &pane, |shown: &Pane| *shown);
        let pane_rows = panes.rows();
        let notice_list = use_presence_list(
            window,
            cx,
            &notices,
            |notice: &Notice| notice.key(),
            PresenceMode::PopLayout,
        );
        let notice_rows = notice_list.rows();
        let name = agent.name.clone();
        let tile_name = agent.name.clone();
        let series = agent.series;
        let label = phase.label();
        div()
            .look(cn([
                Look::new().flex().flex_col().gap_4().p_4(),
                presence.look(),
            ]))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3().pr_8())
                    .child(
                        AgentTile::new(series)
                            .name(tile_name)
                            .size(AgentTileSize::Lg),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                html::tag()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .title(goal)
                                    .child(goal),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mt_1()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(format!("{name}’s plan")),
                                    )
                                    .child(Swap::new().swap_key(phase.name()).content(move || {
                                        Badge::new().variant(phase.variant()).child(label)
                                    })),
                            ),
                    ),
            )
            .child(
                PlanProgress::new(steps.clone())
                    .when_some(started_at, |parent, started_at| {
                        parent.started_at(started_at)
                    })
                    .when_some(ended_at, |parent, ended_at| parent.ended_at(ended_at))
                    .is_live(is_live),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .children(pane_rows.into_iter().map(|row| {
                        PaneRow::new(
                            row.item,
                            row.presence,
                            motion,
                            steps.clone(),
                            changes.clone(),
                            agent.clone(),
                        )
                        .key(format!("{:?}", row.key))
                        .when_some(current_id.clone(), |parent, current_id| {
                            parent.current_id(current_id)
                        })
                        .on_cancel({
                            let on_cancel = on_cancel.clone();
                            move |event| on_cancel.call(event)
                        })
                        .on_save({
                            let on_save = on_save.clone();
                            move |event| on_save.call(event)
                        })
                    })),
            )
            .children(notice_rows.into_iter().map(|row| {
                NoticeRow::new(row.item, row.presence, motion)
                    .key(row.key)
                    .agent_name(name.clone())
                    .is_approve_pressed(is_approve_pressed)
                    .on_edit({
                        let on_edit = on_edit.clone();
                        move |event| on_edit.call(event)
                    })
                    .on_approve({
                        let on_approve = on_approve.clone();
                        move |event| on_approve.call(event)
                    })
            }))
            .carried(presence)
    }
}

fn toggle_label_of(is_folded: bool) -> &'static str {
    if is_folded {
        return "Unfold the plan";
    }
    "Fold the plan into one line"
}

fn toggle_glyph_of(is_folded: bool) -> AnyElement {
    if is_folded {
        return ChevronsUpDownIcon::new().into_any_element();
    }
    ListCollapseIcon::new().into_any_element()
}

fn is_live_status(status: RunStatus) -> bool {
    let is_running = status == RunStatus::Running;
    let is_waiting = status == RunStatus::Waiting;
    is_running || is_waiting
}

fn current_id_of(steps: &[PlanStep], is_live: bool) -> Option<String> {
    if is_live {
        let current = current_step_of(steps);
        return current.map(|shown| shown.step.id);
    }
    let running = steps.iter().find(|step| step.status == StepStatus::Running);
    running.map(|step| step.id.clone())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Appearance {
    Folded,
    Full,
}

fn look_of(is_folded: bool) -> Appearance {
    if is_folded {
        return Appearance::Folded;
    }
    Appearance::Full
}

fn resolved_at_of(approval: Option<&ApprovalRequest>) -> f64 {
    let resolved_at = approval.and_then(|request| request.resolved_at);
    resolved_at.unwrap_or(0.0)
}

fn was_approved(approval: Option<&ApprovalRequest>) -> bool {
    approval.is_some_and(|request| request.status == ApprovalStatus::Approved)
}

struct AgentPlan {
    key: Key,
    goal: &'static str,
    agent: RunAgent,
    steps: Vec<PlanStep>,
    status: RunStatus,
    approval: Option<ApprovalRequest>,
    changes: Vec<PlanChange>,
    started_at: Option<f64>,
    ended_at: Option<f64>,
    on_approve: EventHandler<()>,
    on_save: EventHandler<Vec<PlanStep>>,
    is_approve_pressed: bool,
}

component!(AgentPlan);

impl AgentPlan {
    #[track_caller]
    pub fn new(
        agent: RunAgent,
        steps: Vec<PlanStep>,
        status: RunStatus,
        changes: Vec<PlanChange>,
    ) -> Self {
        Self {
            key: Key::here(),
            goal: "",
            agent,
            steps,
            status,
            approval: None,
            changes,
            started_at: None,
            ended_at: None,
            on_approve: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
            is_approve_pressed: false,
        }
    }

    pub fn goal(mut self, goal: &'static str) -> Self {
        self.goal = goal;
        self
    }

    pub fn approval(mut self, approval: ApprovalRequest) -> Self {
        self.approval = Some(approval);
        self
    }

    pub fn started_at(mut self, started_at: f64) -> Self {
        self.started_at = Some(started_at);
        self
    }

    pub fn ended_at(mut self, ended_at: f64) -> Self {
        self.ended_at = Some(ended_at);
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(()) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(Vec<PlanStep>) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }
}

impl RenderOnce for AgentPlan {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            goal,
            agent,
            steps,
            status,
            approval,
            changes,
            started_at,
            ended_at,
            on_approve,
            on_save,
            is_approve_pressed,
            ..
        } = self;

        let is_folded = use_signal(window, cx, || false);
        let is_editing = use_signal(window, cx, || false);
        let body_id = use_id(window, cx);
        let folded = is_folded();
        let editing = is_editing();
        let phase = phase_of(status, approval.as_ref(), &changes, editing);
        let is_waiting = phase == PlanPhase::Waiting;
        let is_approved = was_approved(approval.as_ref());
        let shows_trace = is_approved && !editing;
        let resolved_at = resolved_at_of(approval.as_ref());
        let notices = notices_of(is_waiting, shows_trace, resolved_at);
        let is_live = is_live_status(status);
        let current_id = current_id_of(&steps, is_live);
        let section_label = format!("{}'s plan: {goal}", agent.name);
        let shows_toggle = !editing;
        let toggle_label = toggle_label_of(folded);
        let is_open = !folded;
        let expanded = is_open.to_string();
        let folded_key = folded.to_string();
        let shape_key = format!("{folded}-{editing}");
        let toggle_folded = {
            let folded = folded.clone();
            move |_: ClickEvent| is_folded.set(!folded)
        };
        let approve = move |()| {
            on_approve.call(());
            focus_later(TOGGLE_SELECTOR.to_string());
        };
        let start_editing = {
            let is_editing = is_editing.clone();
            move |()| is_editing.set(true)
        };
        let cancel_editing = {
            let is_editing = is_editing.clone();
            move |()| {
                is_editing.set(false);
                focus_later("[data-plan-action=\"edit\"]".to_string());
            }
        };
        let save_editing = move |next_steps: Vec<PlanStep>| {
            on_save.call(next_steps);
            is_editing.set(false);
            focus_later("[data-plan-action=\"approve\"]".to_string());
        };
        let look = look_of(folded);
        let looks = use_swap(window, cx, &look, |shown: &Appearance| *shown);
        let look_rows = looks.rows();
        let fade = fade_presence();
        div()
            .look(plan_card_look())
            .role(Role::Region)
            .aria_label(section_label)
            .when(shows_toggle, |parent| {
                parent.child(
                    Button::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .absolute()
                                .right_2p5()
                                .top_2p5()
                                .z(10),
                        )
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .aria_expanded(expanded == "true")
                        .aria_label(toggle_label)
                        .on_click(toggle_folded)
                        .data("plan-toggle", true)
                        .child(
                            Swap::new()
                                .swap_key(folded_key)
                                .content(move || toggle_glyph_of(folded)),
                        ),
                )
            })
            .child(
                KeyedHeight::new().change_key(shape_key).child(
                    div()
                        .look(Look::new().relative())
                        .children(look_rows.into_iter().map(|row| {
                            match row.item {
                                Appearance::Folded => FoldedPlan::new(
                                    row.presence,
                                    fade,
                                    agent.clone(),
                                    phase,
                                    steps.clone(),
                                )
                                .key(format!("{:?}", row.key))
                                .when_some(started_at, |parent, started_at| {
                                    parent.started_at(started_at)
                                })
                                .when_some(ended_at, |parent, ended_at| parent.ended_at(ended_at))
                                .into_any_element(),
                                Appearance::Full => FullPlan::new(
                                    row.presence,
                                    fade,
                                    agent.clone(),
                                    phase,
                                    steps.clone(),
                                    changes.clone(),
                                    notices.clone(),
                                )
                                .key(format!("{:?}", row.key))
                                .body_id(body_id.clone())
                                .goal(goal)
                                .when_some(current_id.clone(), |parent, current_id| {
                                    parent.current_id(current_id)
                                })
                                .when_some(started_at, |parent, started_at| {
                                    parent.started_at(started_at)
                                })
                                .when_some(ended_at, |parent, ended_at| parent.ended_at(ended_at))
                                .is_live(is_live)
                                .is_editing(editing)
                                .is_approve_pressed(is_approve_pressed)
                                .on_edit(start_editing)
                                .on_approve(approve.clone())
                                .on_cancel(cancel_editing)
                                .on_save(save_editing.clone())
                                .into_any_element(),
                            }
                        })),
                ),
            )
    }
}

const GOAL: &str = "Find where Brightmoor overcharged us in Q3 and ask for a credit";

const FAILING_STEP_ID: &str = "page";

const ADDED_STEP_ID: &str = "ask-list";

const DROPPED_STEP_ID: &str = "page-check";

const PLAN_APPROVAL_ID: &str = "plan";

const STEP_GAP_MS: u64 = 300;

const REVISION_PAUSE_MS: u64 = 900;

const DEFAULT_STEP_MS: u64 = 1600;

const LAST_CHECK_MS: u64 = 600;

const LOOP_AFTER_MS: f64 = 3000.0;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn upcoming(id: &str, title: &str) -> PlanStep {
    PlanStep {
        id: id.to_string(),
        title: title.to_string(),
        status: StepStatus::Upcoming,
        ..PlanStep::default()
    }
}

fn with_substeps(step: PlanStep, substeps: Vec<PlanStep>) -> PlanStep {
    PlanStep {
        substeps: Some(substeps),
        ..step
    }
}

fn plan() -> Vec<PlanStep> {
    let gather = upcoming("gather", "Gather the Q3 invoices from the finance drive");
    let gather_substeps = vec![
        upcoming(
            "gather-list",
            "List the invoice files for July to September",
        ),
        upcoming("gather-read", "Read the 117 invoice lines"),
    ];
    let compare = upcoming("compare", "Compare each invoice line with the list price");
    let compare_substeps = vec![
        upcoming("compare-match", "Match the items by SKU"),
        upcoming("compare-flag", "Flag the lines above the list price"),
        upcoming("compare-sum", "Add up what was overpaid"),
    ];
    vec![
        with_substeps(gather, gather_substeps),
        upcoming("page", "Read the Brightmoor pricing page"),
        with_substeps(compare, compare_substeps),
        upcoming("contract", "Check the bulk discounts in the contract"),
        upcoming("page-check", "Confirm the page prices against the contract"),
        upcoming("draft", "Draft the credit request to Brightmoor accounts"),
        upcoming("summary", "Write a summary for the finance team"),
    ]
}

fn added_step() -> PlanStep {
    upcoming(
        ADDED_STEP_ID,
        "Ask Brightmoor accounts for their price list",
    )
}

fn plan_approval() -> ApprovalRequest {
    ApprovalRequest {
        id: PLAN_APPROVAL_ID.to_string(),
        title: "Run this plan".to_string(),
        risk: RiskLevel::Low,
        status: ApprovalStatus::Pending,
        agent_id: Some(planner().id),
        ..ApprovalRequest::default()
    }
}

fn initial_run() -> RunSnapshot {
    RunSnapshot {
        id: "brightmoor-plan".to_string(),
        title: RUN_TITLE.to_string(),
        agents: vec![planner()],
        plan: plan(),
        approvals: vec![plan_approval()],
        ..RunSnapshot::default()
    }
}

fn step_ms_of(step_id: &str) -> u64 {
    match step_id {
        "gather" => 2000,
        "page" => 1300,
        "ask-list" => 1900,
        "compare" => 2700,
        "contract" => 1500,
        "draft" => 2300,
        "summary" => 1500,
        _ => DEFAULT_STEP_MS,
    }
}

fn step_to(step_id: &str, status: StepStatus) -> RunEvent {
    let patch = PlanStepPatch {
        status: Some(status),
        ..PlanStepPatch::default()
    };
    RunEvent::StepUpdated {
        id: step_id.to_string(),
        patch,
    }
}

fn scripted(after: u64, event: RunEvent) -> RunScriptStep {
    RunScriptStep { after, event }
}

fn has_step(plan: &[PlanStep], step_id: &str) -> bool {
    plan.iter().any(|step| step.id == step_id)
}

fn with_revision_slot(plan: Vec<PlanStep>) -> Vec<PlanStep> {
    let has_revision = has_step(&plan, ADDED_STEP_ID);
    if has_revision {
        return plan;
    }
    let failing_index = plan.iter().position(|step| step.id == FAILING_STEP_ID);
    let Some(failing_index) = failing_index else {
        return plan;
    };
    let mut revised = plan;
    revised.insert(failing_index + 1, added_step());
    revised
}

fn substep_events_of(substeps: &[PlanStep], duration: u64) -> Vec<RunScriptStep> {
    let count = substeps.len() as f64;
    let exact_share = duration as f64 / count;
    let share = exact_share.round() as u64;
    let mut events = Vec::new();
    for substep in substeps {
        events.push(scripted(0, step_to(&substep.id, StepStatus::Running)));
        events.push(scripted(share, step_to(&substep.id, StepStatus::Done)));
    }
    events
}

fn failure_events_of(plan: &[PlanStep], duration: u64) -> Vec<RunScriptStep> {
    let patch = PlanStepPatch {
        status: Some(StepStatus::Failed),
        detail: Some(PAGE_ERROR.to_string()),
        ..PlanStepPatch::default()
    };
    let failure = RunEvent::StepUpdated {
        id: FAILING_STEP_ID.to_string(),
        patch,
    };
    let mut events = vec![
        scripted(STEP_GAP_MS, step_to(FAILING_STEP_ID, StepStatus::Running)),
        scripted(duration, failure),
    ];
    let can_drop = has_step(plan, DROPPED_STEP_ID);
    if can_drop {
        events.push(scripted(
            REVISION_PAUSE_MS,
            step_to(DROPPED_STEP_ID, StepStatus::Skipped),
        ));
    }
    events
}

fn events_of_step(step: &PlanStep, plan: &[PlanStep]) -> Vec<RunScriptStep> {
    let duration = step_ms_of(&step.id);
    if step.id == FAILING_STEP_ID {
        return failure_events_of(plan, duration);
    }
    let is_dropped = step.id == DROPPED_STEP_ID;
    let is_revised_plan = has_step(plan, ADDED_STEP_ID);
    let is_left_out = is_dropped && is_revised_plan;
    if is_left_out {
        return Vec::new();
    }
    let start = scripted(STEP_GAP_MS, step_to(&step.id, StepStatus::Running));
    let substeps = step.substeps.as_deref().unwrap_or_default();
    if substeps.is_empty() {
        let end = scripted(duration, step_to(&step.id, StepStatus::Done));
        return vec![start, end];
    }
    let mut events = vec![start];
    let substep_events = substep_events_of(substeps, duration);
    events.extend(substep_events);
    events.push(scripted(0, step_to(&step.id, StepStatus::Done)));
    events
}

fn script_of(plan: &[PlanStep]) -> Vec<RunScriptStep> {
    let started = RunEvent::RunStarted { title: None };
    let mut script = vec![scripted(400, started)];
    for step in plan {
        let events = events_of_step(step, plan);
        script.extend(events);
    }
    let finished = RunEvent::RunFinished(RunOutcome::Done);
    script.push(scripted(500, finished));
    script
}

fn is_revised_run(plan: &[PlanStep]) -> bool {
    let failing = plan.iter().find(|step| step.id == FAILING_STEP_ID);
    failing.is_some_and(|step| step.status == StepStatus::Failed)
}

fn visible_steps_of(plan: &[PlanStep]) -> Vec<PlanStep> {
    if is_revised_run(plan) {
        return plan.to_vec();
    }
    let shown = plan.iter().filter(|step| step.id != ADDED_STEP_ID);
    shown.cloned().collect()
}

fn changes_of(plan: &[PlanStep]) -> Vec<PlanChange> {
    if !is_revised_run(plan) {
        return Vec::new();
    }
    let mut changes = Vec::new();
    if has_step(plan, ADDED_STEP_ID) {
        changes.push(PlanChange {
            step_id: ADDED_STEP_ID.to_string(),
            kind: ChangeKind::Added,
        });
    }
    let dropped = plan.iter().find(|step| step.id == DROPPED_STEP_ID);
    let is_dropped = dropped.is_some_and(|step| step.status == StepStatus::Skipped);
    if is_dropped {
        changes.push(PlanChange {
            step_id: DROPPED_STEP_ID.to_string(),
            kind: ChangeKind::Skipped,
        });
    }
    changes
}

fn is_added_step(changes: &[PlanChange], step_id: &str) -> bool {
    let change = change_of(changes, step_id);
    change.is_some_and(|shown| shown.kind == ChangeKind::Added)
}

fn announcement_of(run: &RunSnapshot, steps: &[PlanStep], changes: &[PlanChange]) -> String {
    let name = planner().name;
    let approval = run.approvals.first();
    if is_pending_approval(approval) {
        let step_count = count_of(steps.len(), "step", None);
        return format!("{name} proposes a plan of {step_count} and waits for your approval");
    }
    if run.status == RunStatus::Done {
        return "The plan is done".to_string();
    }
    let Some(current) = current_step_of(steps) else {
        return String::new();
    };
    let position = format!(
        "Step {} of {}: {}",
        current.position, current.total, current.step.title
    );
    if is_added_step(changes, &current.step.id) {
        return format!("The pricing page failed, so {name} revised the plan. {position}");
    }
    position
}

fn duration_of(script: &[RunScriptStep]) -> u64 {
    script.iter().map(|step| step.after).sum()
}

fn demo_run_ms_of() -> f64 {
    let demo_plan = with_revision_slot(plan());
    let demo_script = script_of(&demo_plan);
    let run_ms = duration_of(&demo_script) + LAST_CHECK_MS;
    run_ms as f64
}

fn plan_approved() -> RunEvent {
    RunEvent::ApprovalResolved {
        id: PLAN_APPROVAL_ID.to_string(),
        decision: ApprovalDecision::Approved,
        scope: None,
    }
}

struct PlanRunner {
    key: Key,
    script: Vec<RunScriptStep>,
    initial: RunSnapshot,
    is_active: bool,
    on_change: EventHandler<RunSnapshot>,
}

component!(PlanRunner);

impl PlanRunner {
    #[track_caller]
    pub fn new(script: Vec<RunScriptStep>, initial: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            script,
            initial,
            is_active: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(RunSnapshot) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for PlanRunner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            script,
            initial,
            is_active,
            on_change,
            ..
        } = self;

        let options = RunScriptOptions {
            initial,
            is_active,
            loop_after: None,
        };
        let played = use_run_script(window, cx, script, options);
        let snapshot = played.snapshot;
        use_reactive_effect(window, cx, (snapshot.clone(),), move |(snapshot,)| {
            on_change.call(snapshot)
        });
        Empty.into_any_element()
    }
}

pub struct Agent01 {
    key: Key,
}

component!(Agent01);
ndekoui_gpui::default_new!(Agent01);

#[allow(dead_code)]
impl Agent01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let proposal = use_run_script(window, cx, Vec::new(), RunScriptOptions::new(initial_run()));
        let store = proposal.store;
        let snapshot = proposal.snapshot;
        let restart_run = proposal.restart.clone();
        let script = use_signal(window, cx, || None::<Vec<RunScriptStep>>);
        let (pressed, press) = use_press::<()>(window, cx);
        let approve_store = store.clone();
        let approve = use_callback(window, cx, {
            let script = script.clone();
            move |()| {
                let current = approve_store.snapshot();
                let plan = with_revision_slot(current.plan);
                let played = script_of(&plan);
                approve_store.dispatch(RunEvent::PlanSet(plan));
                approve_store.dispatch(plan_approved());
                script.set(Some(played));
            }
        });
        let save_store = store.clone();
        let save = use_callback(window, cx, move |next_steps: Vec<PlanStep>| {
            save_store.dispatch(RunEvent::PlanSet(next_steps))
        });
        let demo_run_ms = use_hook(window, cx, demo_run_ms_of);
        let steps = vec![
            AutoplayStep::new(DECIDE_AFTER_MS, move || press.call(())),
            AutoplayStep::new(PRESS_LEAD, {
                let approve = approve.clone();
                move || approve.call(())
            }),
            AutoplayStep::new(demo_run_ms, hold),
        ];
        let options = AutoplayOptions::new().loop_after(LOOP_AFTER_MS).on_reset({
            let script = script.clone();
            move || {
                script.set(None);
                restart_run.call(());
            }
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let is_in_view = use_memo(window, cx, {
            let autoplay = autoplay.clone();
            move || autoplay.is_in_view()
        });
        let is_autoplaying = autoplay.is_autoplaying();
        let kept = use_kept_height(window, cx);
        let shown_steps = visible_steps_of(&snapshot.plan);
        let changes = changes_of(&snapshot.plan);
        let approval = snapshot.approvals.first().cloned();
        let is_ended = snapshot.ended_at.is_some();
        let can_replay = is_ended && !is_autoplaying;
        let announcement = announcement_of(&snapshot, &shown_steps, &changes);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let is_approve_pressed = pressed().is_some();
        let hand_on = move |next: RunSnapshot| store.dispatch(RunEvent::Reset(next));
        let played = script();
        let runner = played.map(|steps| {
            PlanRunner::new(steps, snapshot.clone())
                .is_active(is_in_view())
                .on_change(hand_on)
                .into_any_element()
        });
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(38.5))
                    .w_full()
                    .max_w(rems(34.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(is_in_view()).child(
                    AgentPlan::new(planner(), shown_steps, snapshot.status, changes)
                        .goal(GOAL)
                        .when_some(approval, |parent, approval| parent.approval(approval))
                        .when_some(snapshot.started_at, |parent, started_at| {
                            parent.started_at(started_at)
                        })
                        .when_some(snapshot.ended_at, |parent, ended_at| {
                            parent.ended_at(ended_at)
                        })
                        .on_approve(move |event| approve.call(event))
                        .on_save(move |event| save.call(event))
                        .is_approve_pressed(is_approve_pressed),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(
                        ReplayButton::new()
                            .is_shown(can_replay)
                            .on_replay({
                                let autoplay = autoplay.clone();
                                move |_| autoplay.restart()
                            })
                            .label("Replay the plan"),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .children(runner)
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

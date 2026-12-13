use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowDownIcon, ArrowUpIcon, CheckIcon, ChevronDownIcon, ChevronsUpDownIcon, CircleCheckIcon,
    CircleIcon, CircleXIcon, ListCollapseIcon, LoaderIcon, MinusIcon, PencilIcon, PlusIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Transition, TravelGroup, use_layout_slide,
    use_presence, use_presence_list, use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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

/// A step the agent added or skipped while it worked.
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

/// Where the plan stands, as a person reads it.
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

const PLAN_CARD: &str =
    "bg-card hairline-ring ring-border relative rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROW: &str = "relative isolate flex w-full items-start gap-3 rounded-lg px-2 py-2";

const STEP_BUTTON: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 cursor-pointer text-start outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const HIGHLIGHT: &str =
    "bg-foreground/[0.04] dark:bg-foreground/[0.06] absolute inset-0 -z-10 rounded-lg";

const STEP_TITLE: &str = "text-[13px] leading-5 line-through transition-[color,text-decoration-color] duration-300 ease-(--ease-out-strong)";

const CHEVRON: &str = "text-muted-foreground mt-0.5 size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const ADD_STEP: &str = "hairline-border border-foreground/20 text-muted-foreground hover:text-foreground hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex h-9 w-full cursor-pointer items-center gap-2 rounded-lg border-dashed px-3 text-[13px] transition-colors outline-none focus-visible:ring-[3px]";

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

/// The running step, or between two steps the next one, so the folded line
/// never blinks empty.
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

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn title_tone_of(status: StepStatus) -> &'static str {
    if status == StepStatus::Skipped {
        return "text-muted-foreground decoration-muted-foreground/70";
    }
    if status == StepStatus::Upcoming {
        return "text-foreground/70 decoration-transparent";
    }
    "text-foreground decoration-transparent"
}

fn glyph_of(status: StepStatus) -> Element {
    match status {
        StepStatus::Upcoming => rsx! {
            CircleIcon { class: "text-muted-foreground/60 size-4" }
        },
        StepStatus::Running => {
            rsx! {
                LoaderIcon { class: "text-muted-foreground size-4 animate-spin" }
            }
        }
        StepStatus::Done => rsx! {
            CircleCheckIcon { class: "text-success-foreground size-4" }
        },
        StepStatus::Failed => rsx! {
            CircleXIcon { class: "text-destructive-ink size-4" }
        },
        StepStatus::Skipped => rsx! {
            MinusIcon { class: "text-muted-foreground size-4" }
        },
    }
}

/// The failure a failed step shows, when it says one.
fn failure_of(step: &PlanStep) -> Option<String> {
    let is_failed = step.status == StepStatus::Failed;
    let failure = step.detail.clone().unwrap_or_default();
    let has_failure = !failure.is_empty();
    let shows_failure = is_failed && has_failure;
    shows_failure.then_some(failure)
}

/// The mark of a step's status, swapped as the status changes, and its word
/// for assistive technology.
#[component]
fn StepMark(status: StepStatus) -> Element {
    let word = step_status_word(status);
    rsx! {
        span { class: "inline-flex size-4 shrink-0 mt-0.5",
            Swap { swap_key: status.name(), class: "size-4", {glyph_of(status)} }
            span { class: "sr-only", "{word}" }
        }
    }
}

/// A duration that ticks keeps its width, so the title beside it never
/// shifts.
#[component]
fn StepTime(step: PlanStep) -> Element {
    let has_started = step.started_at.is_some();
    let is_running = step.status == StepStatus::Running;
    let item = step.timespan();
    rsx! {
        if has_started {
            LiveDuration { item, is_running, class: STEP_TIME }
        }
    }
}

const STEP_TIME: &str = "text-muted-foreground min-w-8 shrink-0 text-end text-xs leading-5";

/// One sub-step, kept current as it runs.
#[component]
fn SubstepRow(substep: PlanStep) -> Element {
    let title_class = cn(&["min-w-0 flex-1 leading-5", title_tone_of(substep.status)]);
    let title = substep.title.clone();
    rsx! {
        li { class: "flex items-start gap-2.5 text-xs",
            StepMark { status: substep.status }
            span { class: title_class, "{title}" }
            StepTime { step: substep }
        }
    }
}

/// The sub-steps of a step, under its title.
#[component]
fn SubstepList(substeps: Vec<PlanStep>) -> Element {
    rsx! {
        ol { class: "flex flex-col gap-1 ps-9 pe-2 pt-0.5 pb-2",
            for substep in substeps {
                SubstepRow { key: "{substep.id}", substep: substep.clone() }
            }
        }
    }
}

/// The soft highlight of the row the agent is on. It travels from row to
/// row, as a `layoutId` does.
#[component]
fn Highlight(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            class: HIGHLIGHT,
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

/// The note on a step the agent changed, fading in and out.
#[component]
fn ChangeChip(
    kind: ChangeKind,
    presence: PresenceRow,
    motion: PresenceMotion,
    name: String,
    color: &'static str,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let word = kind.word();
    rsx! {
        span {
            class: "inline-flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Chip { color, "{word} by {name}" }
        }
    }
}

/// Why a step failed, opening under its title.
#[component]
fn FailureLine(text: String, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "text-destructive-ink block overflow-hidden text-xs leading-5",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{text}"
        }
    }
}

/// What a step row draws: the highlight when the agent is on it, the mark,
/// the title with its change, the failure, the time and the chevron.
#[component]
fn StepContent(
    step: PlanStep,
    change: Option<PlanChange>,
    agent: RunAgent,
    has_substeps: bool,
    is_open: bool,
    /// The step the agent is on: the one that runs, or the next one in the
    /// breath between two steps.
    is_current: bool,
    highlight: TravelGroup,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let row_motion = row_presence_of(reduce);
    let spring = spring_of(reduce);
    let fade = fade_presence();
    let failure = failure_of(&step);
    let failures = listed(failure);
    let failure_list = use_presence_list(&failures, |_: &String| "failure", PresenceMode::Sync);
    let failure_rows = failure_list.rows();
    let shown_changes = listed(change);
    let change_list = use_presence_list(
        &shown_changes,
        |shown: &PlanChange| shown.kind,
        PresenceMode::Sync,
    );
    let change_rows = change_list.rows();
    let title_class = cn(&[STEP_TITLE, title_tone_of(step.status)]);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_open)]);
    let title = step.title.clone();
    let name = agent.name.clone();
    let color = series_color_of(agent.series);
    rsx! {
        if is_current {
            Highlight { travel: highlight, transition: spring }
        }
        StepMark { status: step.status }
        span { class: "flex min-w-0 flex-1 flex-col gap-1",
            span { class: "flex flex-wrap items-center gap-x-2 gap-y-1",
                span { class: title_class, "{title}" }
                for row in change_rows {
                    ChangeChip {
                        key: "{row.key:?}",
                        kind: row.item.kind,
                        presence: row.presence,
                        motion: fade,
                        name: name.clone(),
                        color,
                    }
                }
            }
            for row in failure_rows {
                FailureLine {
                    key: "{row.key}",
                    text: row.item,
                    presence: row.presence,
                    motion: row_motion,
                }
            }
        }
        StepTime { step: step.clone() }
        if has_substeps {
            ChevronDownIcon { class: chevron_class }
        }
    }
}

/// A step of the list, entering and leaving its place. A step with sub-steps
/// is a button that folds them open.
#[component]
fn StepItem(
    step: PlanStep,
    presence: PresenceRow,
    motion: PresenceMotion,
    changes: Vec<PlanChange>,
    agent: RunAgent,
    current_id: Option<String>,
    toggled: Signal<HashMap<String, bool>>,
    highlight: TravelGroup,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let panel_id = use_id();
    let substeps = step.substeps.clone().unwrap_or_default();
    let has_substeps = !substeps.is_empty();
    let is_plain = !has_substeps;
    let is_running = step.status == StepStatus::Running;
    let chosen = toggled.read().get(&step.id).copied();
    let is_open = chosen.unwrap_or(is_running);
    let change = change_of(&changes, &step.id);
    let is_current = current_id.as_deref() == Some(step.id.as_str());
    let status_name = step.status.name();
    let toggled_id = step.id.clone();
    let toggle = move |_: MouseEvent| {
        let mut chosen_open = toggled;
        let next = !is_open;
        chosen_open.with_mut(|all| {
            all.insert(toggled_id.clone(), next);
        });
    };
    let expanded = is_open.to_string();
    let button_class = cn(&[ROW, STEP_BUTTON]);
    let controls_id = panel_id.clone();
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { "data-status": status_name,
                if has_substeps {
                    button {
                        r#type: "button",
                        "aria-expanded": expanded,
                        "aria-controls": controls_id,
                        onclick: toggle,
                        class: button_class,
                        StepContent {
                            step: step.clone(),
                            change: change.clone(),
                            agent: agent.clone(),
                            has_substeps,
                            is_open,
                            is_current,
                            highlight,
                        }
                    }
                }
                if is_plain {
                    div { class: ROW,
                        StepContent {
                            step: step.clone(),
                            change: change.clone(),
                            agent: agent.clone(),
                            has_substeps,
                            is_open,
                            is_current,
                            highlight,
                        }
                    }
                }
                if has_substeps {
                    Fold { open: is_open, id: panel_id,
                        SubstepList { substeps: substeps.clone() }
                    }
                }
            }
        }
    }
}

/// The steps of the plan, each entering and leaving its place, with the
/// highlight on the one the agent is on.
#[component]
fn StepList(
    steps: Vec<PlanStep>,
    changes: Vec<PlanChange>,
    agent: RunAgent,
    current_id: Option<String>,
) -> Element {
    let toggled = use_signal(HashMap::<String, bool>::new);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let highlight = use_travel_group();
    let list = use_presence_list(
        &steps,
        |step: &PlanStep| step.id.clone(),
        PresenceMode::Sync,
    );
    let rows = list.rows();
    rsx! {
        ol { "aria-label": "Steps", class: "-mx-2 flex flex-col",
            for row in rows {
                StepItem {
                    key: "{row.key}",
                    step: row.item,
                    presence: row.presence,
                    motion,
                    changes: changes.clone(),
                    agent: agent.clone(),
                    current_id: current_id.clone(),
                    toggled,
                    highlight,
                }
            }
        }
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

fn described_by_of(is_invalid: bool, error_id: &str) -> Option<String> {
    if is_invalid {
        return Some(error_id.to_string());
    }
    None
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

/// Which way a step moves in the editor.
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

/// Where a step at `index` lands, when there is room.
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

/// A row moved to an end loses the button that moved it, so focus lands on
/// the one still enabled.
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

/// A step of the editor as its row draws it.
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

/// A step of the editor: its name, and the buttons that move and remove it.
#[component]
fn EditorItem(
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
) -> Element {
    let presence = use_row_presence(presence, motion);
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
    let described_by = described_by_of(is_invalid, &error_id);
    let title = row.step.title.clone();
    let renamed_id = id.clone();
    let rename = move |text: String| on_rename.call((renamed_id.clone(), text));
    let save_on_enter = move |event: KeyboardEvent| {
        if event.key() != Key::Enter {
            return;
        }
        event.prevent_default();
        on_save.call(());
    };
    let up_id = id.clone();
    let move_up = move |_: MouseEvent| on_move.call((up_id.clone(), Direction::Up));
    let down_id = id.clone();
    let move_down = move |_: MouseEvent| on_move.call((down_id.clone(), Direction::Down));
    let removed_id = id.clone();
    let remove = move |_: MouseEvent| on_remove.call(removed_id.clone());
    let up_label = format!("Move {label} up");
    let down_label = format!("Move {label} down");
    let remove_label = format!("Remove {label}");
    let up_mark = format!("{id}-up");
    let down_mark = format!("{id}-down");
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-start gap-2 px-1 py-1",
                span { class: "text-muted-foreground w-4 shrink-0 pt-2 text-end text-xs tabular-nums",
                    "{number}"
                }
                div { class: "min-w-0 flex-1",
                    Input {
                        value: title,
                        on_value_change: rename,
                        onkeydown: save_on_enter,
                        "aria-label": field_label,
                        "aria-invalid": invalid,
                        "aria-describedby": described_by,
                        placeholder: "Name the step",
                        "data-field": id,
                    }
                    if has_substeps {
                        p { class: "text-muted-foreground mt-1 ps-0.5 text-xs", "Keeps its {kept}" }
                    }
                }
                div { class: "flex shrink-0 items-center pt-0.5",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        disabled: is_first,
                        onclick: move_up,
                        "aria-label": up_label,
                        "data-move": up_mark,
                        class: "text-muted-foreground",
                        ArrowUpIcon {}
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        disabled: is_last,
                        onclick: move_down,
                        "aria-label": down_label,
                        "data-move": down_mark,
                        class: "text-muted-foreground",
                        ArrowDownIcon {}
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        disabled: is_last_step,
                        onclick: remove,
                        "aria-label": remove_label,
                        class: "text-muted-foreground",
                        XIcon {}
                    }
                }
            }
        }
    }
}

/// The plan made editable: rename, move, remove and add steps, then save
/// or cancel. Escape cancels and Enter in a field saves.
#[component]
fn PlanEditor(
    steps: Vec<PlanStep>,
    on_cancel: EventHandler<()>,
    on_save: EventHandler<Vec<PlanStep>>,
) -> Element {
    let mut draft = use_signal(|| {
        let first_draft: Vec<DraftStep> = steps.iter().map(draft_of).collect();
        first_draft
    });
    let mut shows_errors = use_signal(|| false);
    let error_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let motion = row_presence_of(reduce);
    let spring = spring_of(reduce);
    let current = draft();
    let order_key = order_key_of(&current);
    let slide = use_layout_slide();
    // The rows slide to their new places when the order changes, as with
    // `layout='position'`, measured before the list below changes the page.
    slide.follow(&order_key, &spring, reduce);
    let editor_rows = editor_rows_of(&current);
    let list = use_presence_list(
        &editor_rows,
        |row: &EditorRow| row.step.id.clone(),
        PresenceMode::Sync,
    );
    let rows = list.rows();
    let has_blank = current.iter().any(is_blank);
    let shows = shows_errors();
    let shows_blank_error = shows && has_blank;
    let is_last_step = current.len() == 1;
    let blank_presence = use_presence(shows_blank_error, motion);
    // Effects run after mount, and never on the server. The first field
    // takes focus, as with `autoFocus`.
    use_effect(|| focus_later("[data-field]".to_string()));
    let rename = move |(step_id, title): (String, String)| {
        draft.with_mut(|all| {
            let found = all.iter_mut().find(|step| step.id == step_id);
            if let Some(step) = found {
                step.title = title;
            }
        });
    };
    let move_step = move |(step_id, direction): (String, Direction)| {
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
    };
    let remove_step = move |step_id: String| {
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
    };
    let add_step = move |_: MouseEvent| {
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
    };
    let mut save = move |()| {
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
    let handle_keys = move |event: KeyboardEvent| {
        if event.key() != Key::Escape {
            return;
        }
        event.prevent_default();
        on_cancel.call(());
    };
    rsx! {
        div { onkeydown: handle_keys, class: "flex flex-col gap-3",
            ol {
                "aria-label": "Steps to edit",
                class: "-mx-1 flex flex-col",
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                for row in rows {
                    EditorItem {
                        key: "{row.key}",
                        row: row.item,
                        presence: row.presence,
                        motion,
                        shows_errors: shows,
                        error_id: error_id.clone(),
                        is_last_step,
                        on_rename: rename,
                        on_move: move_step,
                        on_remove: remove_step,
                        on_save: save,
                    }
                }
            }
            button {
                r#type: "button",
                onclick: add_step,
                "data-add-step": "true",
                class: ADD_STEP,
                PlusIcon { class: "size-4" }
                "Add a step"
            }
            if blank_presence.is_mounted() {
                p {
                    id: error_id.clone(),
                    class: "text-destructive-ink overflow-hidden text-xs",
                    style: blank_presence.style(),
                    "data-ndekoui-presence": blank_presence.mark(),
                    onmounted: move |event| blank_presence.on_mounted(event),
                    "Name every step, or remove the empty one"
                }
            }
            div { class: "flex flex-wrap items-center justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_cancel.call(()),
                    "Cancel"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| save(()),
                    CheckIcon {}
                    "Save plan"
                }
            }
        }
    }
}

/// How far the plan has come: a bar, the steps done out of all, the failed
/// ones, and the time the run has taken.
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

/// The bar of steps settled, the count of steps done and failed, and the
/// time the run has taken.
#[component]
fn PlanProgress(
    steps: Vec<PlanStep>,
    started_at: Option<f64>,
    ended_at: Option<f64>,
    is_live: bool,
) -> Element {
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
    rsx! {
        Progress { value,
            div { class: "flex items-baseline justify-between gap-3",
                ProgressLabel { class: "text-muted-foreground text-xs font-normal",
                    MotionNumber { value: done }
                    " of "
                    MotionNumber { value: total }
                    " "
                    "{noun}"
                    if has_failed {
                        span { class: "text-destructive-ink", ", {failed} failed" }
                    }
                }
                if has_started {
                    LiveDuration {
                        item: timespan,
                        is_running: is_live,
                        class: "text-muted-foreground min-w-8 text-end text-xs",
                    }
                }
            }
        }
    }
}

/// The folded line, kept whole so a line that leaves keeps its look.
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

/// The plan said in one line: the request, the end, or the step it is on.
fn folded_line_of(line: FoldedView) -> Element {
    let step_count = count_of(line.step_count, "step", None);
    if line.phase == PlanPhase::Waiting {
        return rsx! { "Plan of {step_count} waits for your approval" };
    }
    if line.phase == PlanPhase::Done {
        let end = line.run.ended_at.unwrap_or(0.0);
        let start = line.run.started_at.unwrap_or(0.0);
        let elapsed = end - start;
        let duration = format_duration(elapsed);
        return rsx! { "Done: {step_count} in {duration}" };
    }
    let Some(current) = line.current else {
        let label = line.phase.label();
        return rsx! { "{label}" };
    };
    let is_running = current.step.status == StepStatus::Running;
    let item = current.step.timespan();
    let position = current.position;
    let total = current.total;
    let title = current.step.title;
    rsx! {
        span { class: "font-medium", "Step {position} of {total}:" }
        " {title}"
        if is_running {
            ", "
            LiveDuration { item, is_running: true, class: "text-muted-foreground" }
        }
    }
}

/// One folded line, entering, at rest or leaving.
#[component]
fn FoldedLineRow(line: FoldedView, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "block truncate",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {folded_line_of(line)}
        }
    }
}

/// The plan folded into one line.
#[component]
fn FoldedPlan(
    presence: PresenceRow,
    motion: PresenceMotion,
    agent: RunAgent,
    phase: PlanPhase,
    steps: Vec<PlanStep>,
    started_at: Option<f64>,
    ended_at: Option<f64>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let run = Timespan {
        started_at,
        ended_at,
    };
    let folded = folded_view_of(phase, &steps, run);
    let lines = use_swap(&folded, |line: &FoldedView| line.key.clone());
    let line_rows = lines.rows();
    rsx! {
        div {
            class: "flex min-h-12 items-center gap-2.5 py-2 ps-3 pe-12",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            AgentTile { name: agent.name.clone(), series: agent.series }
            p { class: "relative min-w-0 flex-1 truncate text-[13px] leading-5",
                for row in line_rows {
                    FoldedLineRow {
                        key: "{row.key}",
                        line: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
        }
    }
}

/// The list of steps or the editor in its place.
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

/// What shows under the steps: the request for approval, or the trace of
/// the approval given.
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

/// The list of steps or the editor in its place, entering and leaving.
#[component]
fn PaneRow(
    pane: Pane,
    presence: PresenceRow,
    motion: PresenceMotion,
    steps: Vec<PlanStep>,
    changes: Vec<PlanChange>,
    agent: RunAgent,
    current_id: Option<String>,
    on_cancel: EventHandler<()>,
    on_save: EventHandler<Vec<PlanStep>>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let is_editor = pane == Pane::Editor;
    let is_steps = !is_editor;
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_editor {
                PlanEditor { steps: steps.clone(), on_cancel, on_save }
            }
            if is_steps {
                StepList {
                    steps: steps.clone(),
                    changes: changes.clone(),
                    agent: agent.clone(),
                    current_id: current_id.clone(),
                }
            }
        }
    }
}

/// The request for approval or its trace, entering and leaving.
#[component]
fn NoticeRow(
    notice: Notice,
    presence: PresenceRow,
    motion: PresenceMotion,
    agent_name: String,
    is_approve_pressed: bool,
    on_edit: EventHandler<()>,
    on_approve: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let Notice::Trace(resolved_at) = notice else {
        let approve_class = pressed_solid_of(is_approve_pressed);
        return rsx! {
            div {
                class: "flex min-h-8 flex-wrap items-center justify-between gap-x-3 gap-y-2",
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                p { class: "text-muted-foreground text-xs", "{agent_name} starts once you approve" }
                div { class: "flex items-center gap-2",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_edit.call(()),
                        "data-plan-action": "edit",
                        PencilIcon {}
                        "Edit plan"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        onclick: move |_| on_approve.call(()),
                        "data-plan-action": "approve",
                        class: approve_class,
                        CheckIcon {}
                        "Approve plan"
                    }
                }
            }
        };
    };
    rsx! {
        p {
            class: "text-muted-foreground flex min-h-8 items-center gap-1.5 text-xs",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            CheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
            span {
                "You approved this plan, "
                RelativeTime { at: resolved_at }
            }
        }
    }
}

/// The whole plan: the goal, the progress, the steps or the editor, and the
/// request for approval or its trace.
#[component]
fn FullPlan(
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
) -> Element {
    let presence = use_row_presence(presence, motion);
    let pane = pane_of(is_editing);
    let panes = use_swap(&pane, |shown: &Pane| *shown);
    let pane_rows = panes.rows();
    let notice_list = use_presence_list(
        &notices,
        |notice: &Notice| notice.key(),
        PresenceMode::PopLayout,
    );
    let notice_rows = notice_list.rows();
    let name = agent.name.clone();
    let tile_name = agent.name.clone();
    let series = agent.series;
    let label = phase.label();
    rsx! {
        div {
            id: body_id,
            class: "flex flex-col gap-4 p-4",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            header { class: "flex items-start gap-3 pe-8",
                AgentTile { name: tile_name, series, size: AgentTileSize::Lg }
                div { class: "min-w-0 flex-1",
                    h3 { class: "truncate text-sm font-medium", title: goal, "{goal}" }
                    div { class: "mt-1 flex flex-wrap items-center gap-2",
                        span { class: "text-muted-foreground text-xs", "{name}’s plan" }
                        Swap { swap_key: phase.name(),
                            Badge { variant: phase.variant(), "{label}" }
                        }
                    }
                }
            }
            PlanProgress {
                steps: steps.clone(),
                started_at,
                ended_at,
                is_live,
            }
            div { class: "relative",
                for row in pane_rows {
                    PaneRow {
                        key: "{row.key:?}",
                        pane: row.item,
                        presence: row.presence,
                        motion,
                        steps: steps.clone(),
                        changes: changes.clone(),
                        agent: agent.clone(),
                        current_id: current_id.clone(),
                        on_cancel,
                        on_save,
                    }
                }
            }
            for row in notice_rows {
                NoticeRow {
                    key: "{row.key}",
                    notice: row.item,
                    presence: row.presence,
                    motion,
                    agent_name: name.clone(),
                    is_approve_pressed,
                    on_edit,
                    on_approve,
                }
            }
        }
    }
}

fn toggle_label_of(is_folded: bool) -> &'static str {
    if is_folded {
        return "Unfold the plan";
    }
    "Fold the plan into one line"
}

fn toggle_glyph_of(is_folded: bool) -> Element {
    if is_folded {
        return rsx! {
            ChevronsUpDownIcon {}
        };
    }
    rsx! {
        ListCollapseIcon {}
    }
}

fn is_live_status(status: RunStatus) -> bool {
    let is_running = status == RunStatus::Running;
    let is_waiting = status == RunStatus::Waiting;
    is_running || is_waiting
}

/// The row the agent is on. While the run is live it is the step that runs
/// or, between two steps, the next one: the mark of the step that just ended
/// and the highlight of the one that starts then move in the same instant.
fn current_id_of(steps: &[PlanStep], is_live: bool) -> Option<String> {
    if is_live {
        let current = current_step_of(steps);
        return current.map(|shown| shown.step.id);
    }
    let running = steps.iter().find(|step| step.status == StepStatus::Running);
    running.map(|step| step.id.clone())
}

/// Folded into one line or whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Look {
    Folded,
    Full,
}

fn look_of(is_folded: bool) -> Look {
    if is_folded {
        return Look::Folded;
    }
    Look::Full
}

fn resolved_at_of(approval: Option<&ApprovalRequest>) -> f64 {
    let resolved_at = approval.and_then(|request| request.resolved_at);
    resolved_at.unwrap_or(0.0)
}

fn was_approved(approval: Option<&ApprovalRequest>) -> bool {
    approval.is_some_and(|request| request.status == ApprovalStatus::Approved)
}

/// An agent's plan, shown before it runs and followed as it runs. While the
/// person's go-ahead is pending, the plan waits with Approve plan and Edit
/// plan. The demonstration always passes every option, so the ones it never
/// sets are left out.
#[component]
fn AgentPlan(
    goal: &'static str,
    agent: RunAgent,
    steps: Vec<PlanStep>,
    status: RunStatus,
    approval: Option<ApprovalRequest>,
    /// Steps the agent added or skipped while it worked.
    changes: Vec<PlanChange>,
    started_at: Option<f64>,
    ended_at: Option<f64>,
    on_approve: EventHandler<()>,
    on_save: EventHandler<Vec<PlanStep>>,
    /// Shows Approve plan held down, for a demonstration that presses it.
    is_approve_pressed: bool,
) -> Element {
    let mut is_folded = use_signal(|| false);
    let mut is_editing = use_signal(|| false);
    let body_id = use_id();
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
    let toggle_folded = move |_: MouseEvent| is_folded.set(!folded);
    let approve = move |()| {
        on_approve.call(());
        focus_later(TOGGLE_SELECTOR.to_string());
    };
    let start_editing = move |()| is_editing.set(true);
    let cancel_editing = move |()| {
        is_editing.set(false);
        focus_later("[data-plan-action=\"edit\"]".to_string());
    };
    let save_editing = move |next_steps: Vec<PlanStep>| {
        on_save.call(next_steps);
        is_editing.set(false);
        focus_later("[data-plan-action=\"approve\"]".to_string());
    };
    let look = look_of(folded);
    let looks = use_swap(&look, |shown: &Look| *shown);
    let look_rows = looks.rows();
    let fade = fade_presence();
    rsx! {
        section { "aria-label": section_label, class: PLAN_CARD,
            if shows_toggle {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    "aria-expanded": expanded,
                    "aria-controls": body_id.clone(),
                    "aria-label": toggle_label,
                    onclick: toggle_folded,
                    "data-plan-toggle": "true",
                    class: "text-muted-foreground absolute end-2.5 top-2.5 z-10",
                    Swap { swap_key: folded_key, {toggle_glyph_of(folded)} }
                }
            }
            KeyedHeight { change_key: shape_key,
                div { class: "relative",
                    for row in look_rows {
                        {
                            match row.item {
                                Look::Folded => rsx! {
                                    FoldedPlan {
                                        key: "{row.key:?}",
                                        presence: row.presence,
                                        motion: fade,
                                        agent: agent.clone(),
                                        phase,
                                        steps: steps.clone(),
                                        started_at,
                                        ended_at,
                                    }
                                },
                                Look::Full => rsx! {
                                    FullPlan {
                                        key: "{row.key:?}",
                                        body_id: body_id.clone(),
                                        presence: row.presence,
                                        motion: fade,
                                        goal,
                                        agent: agent.clone(),
                                        phase,
                                        steps: steps.clone(),
                                        changes: changes.clone(),
                                        current_id: current_id.clone(),
                                        started_at,
                                        ended_at,
                                        is_live,
                                        is_editing: editing,
                                        notices: notices.clone(),
                                        is_approve_pressed,
                                        on_edit: start_editing,
                                        on_approve: approve,
                                        on_cancel: cancel_editing,
                                        on_save: save_editing,
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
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

/// The agent's revision is planned with the rest, out of sight until the
/// step it answers fails.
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

/// The run follows the plan as approved, edits included: renamed, moved,
/// removed and added steps.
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

/// The demonstration approves the plan as it was proposed, so it knows how
/// long that run takes: it holds for as long, then a moment more so the
/// last check is seen landing, before the next round.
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

/// Plays the script of the plan a person approved into the plan's run. The
/// run hook keeps the script it starts with, where React swaps it, so each
/// approval mounts a runner of its own that hands the run each snapshot.
#[component]
fn PlanRunner(
    script: Vec<RunScriptStep>,
    initial: RunSnapshot,
    is_active: bool,
    on_change: EventHandler<RunSnapshot>,
) -> Element {
    let options = RunScriptOptions {
        initial,
        is_active,
        loop_after: None,
    };
    let played = use_run_script(script, options);
    let snapshot = played.snapshot;
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|snapshot| on_change.call(snapshot)));
    rsx! {}
}

/// An agent's plan, approved and then followed step by step, with a step
/// that fails and the revision the agent makes. The run is built from the
/// plan a person approves, edits included, so its script is not known
/// ahead: it plays into the run, and the demonstration only presses Approve
/// plan and waits.
#[component]
pub fn Agent01() -> Element {
    let proposal = use_run_script(Vec::new(), RunScriptOptions::new(initial_run()));
    let store = proposal.store;
    let snapshot = proposal.snapshot;
    let restart_run = proposal.restart;
    let mut script = use_signal(|| None::<Vec<RunScriptStep>>);
    let (pressed, press) = use_press::<()>();
    let approve_store = store.clone();
    let approve = use_callback(move |()| {
        let current = approve_store.snapshot();
        let plan = with_revision_slot(current.plan);
        let played = script_of(&plan);
        approve_store.dispatch(RunEvent::PlanSet(plan));
        approve_store.dispatch(plan_approved());
        script.set(Some(played));
    });
    let save_store = store.clone();
    let save = use_callback(move |next_steps: Vec<PlanStep>| {
        save_store.dispatch(RunEvent::PlanSet(next_steps))
    });
    let demo_run_ms = use_hook(demo_run_ms_of);
    let steps = vec![
        AutoplayStep::new(DECIDE_AFTER_MS, move || press.call(())),
        AutoplayStep::new(PRESS_LEAD, move || approve.call(())),
        AutoplayStep::new(demo_run_ms, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || {
            script.set(None);
            restart_run.call(());
        });
    let autoplay = use_autoplay(steps, options);
    let is_in_view = use_memo(move || autoplay.is_in_view());
    let gate: ReadSignal<bool> = is_in_view.into();
    let is_autoplaying = autoplay.is_autoplaying();
    let kept = use_kept_height();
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
        rsx! {
            PlanRunner {
                script: steps,
                initial: snapshot.clone(),
                is_active: is_in_view(),
                on_change: hand_on,
            }
        }
    });
    rsx! {
        div {
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[38.5rem] w-full max-w-[34rem] flex-col gap-2",
            ClockGate { is_active: gate,
                AgentPlan {
                    goal: GOAL,
                    agent: planner(),
                    steps: shown_steps,
                    status: snapshot.status,
                    approval,
                    changes,
                    started_at: snapshot.started_at,
                    ended_at: snapshot.ended_at,
                    on_approve: approve,
                    on_save: save,
                    is_approve_pressed,
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: move |_| autoplay.restart(),
                    label: "Replay the plan",
                }
            }
            LiveRegion { message: spoken }
            {runner}
        }
    }
}

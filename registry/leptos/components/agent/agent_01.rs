use std::collections::HashMap;

use leptos::ev;
use leptos::html::{Div, Section};
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ArrowDownIcon, ArrowUpIcon, CheckIcon, ChevronDownIcon, ChevronsUpDownIcon, CircleCheckIcon,
    CircleIcon, CircleXIcon, ListCollapseIcon, LoaderIcon, MinusIcon, PencilIcon, PlusIcon, XIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Transition, TravelGroup, use_layout_slide,
    use_presence, use_presence_list, use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::{
    ApprovalDecision, ApprovalRequest, ApprovalStatus, PlanStep, PlanStepPatch, RiskLevel,
    RunAgent, RunEvent, RunOutcome, RunSnapshot, RunStatus, RunStore, StepStatus, Timespan,
    format_duration, series_color_of,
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

fn step_by_id(steps: &[PlanStep], step_id: &str) -> Option<PlanStep> {
    let found = steps.iter().find(|step| step.id == step_id);
    found.cloned()
}

/// What a row shows: its latest state while the list still holds it, the
/// last one while it leaves, as React keeps a leaving element's last render.
fn held_of<T: Clone>(found: Option<T>, previous: Option<&T>, first: &T) -> T {
    if let Some(found) = found {
        return found;
    }
    if let Some(previous) = previous {
        return previous.clone();
    }
    first.clone()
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

fn glyph_of(status: StepStatus) -> AnyView {
    match status {
        StepStatus::Upcoming => {
            view! { <CircleIcon class="text-muted-foreground/60 size-4" /> }.into_any()
        }
        StepStatus::Running => {
            view! { <LoaderIcon class="text-muted-foreground size-4 animate-spin" /> }.into_any()
        }
        StepStatus::Done => {
            view! { <CircleCheckIcon class="text-success-foreground size-4" /> }.into_any()
        }
        StepStatus::Failed => {
            view! { <CircleXIcon class="text-destructive-ink size-4" /> }.into_any()
        }
        StepStatus::Skipped => {
            view! { <MinusIcon class="text-muted-foreground size-4" /> }.into_any()
        }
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
fn StepMark(#[prop(into)] status: Signal<StepStatus>) -> impl IntoView {
    let swap_key = Signal::derive(move || status.get().name().to_string());
    let glyph = move || glyph_of(status.get());
    let word = move || step_status_word(status.get());
    view! {
        <span class="inline-flex size-4 shrink-0 mt-0.5">
            <Swap swap_key=swap_key class="size-4">
                {glyph}
            </Swap>
            <span class="sr-only">{word}</span>
        </span>
    }
}

/// A duration that ticks keeps its width, so the title beside it never
/// shifts.
#[component]
fn StepTime(step: Memo<PlanStep>) -> impl IntoView {
    let has_started = Memo::new(move |_| step.with(|shown| shown.started_at.is_some()));
    let item = Signal::derive(move || step.with(PlanStep::timespan));
    let is_running = Signal::derive(move || step.with(|shown| shown.status == StepStatus::Running));
    move || {
        let shows = has_started.get();
        shows.then(|| view! { <LiveDuration item=item is_running=is_running class=STEP_TIME /> })
    }
}

const STEP_TIME: &str = "text-muted-foreground min-w-8 shrink-0 text-end text-xs leading-5";

/// One sub-step, kept current as it runs.
#[component]
fn SubstepRow(first: PlanStep, substeps: Memo<Vec<PlanStep>>) -> impl IntoView {
    let id = first.id.clone();
    let substep = Memo::new(move |previous: Option<&PlanStep>| {
        let found = substeps.with(|all| step_by_id(all, &id));
        held_of(found, previous, &first)
    });
    let status = Signal::derive(move || substep.with(|shown| shown.status));
    let title_class = move || cn(&["min-w-0 flex-1 leading-5", title_tone_of(status.get())]);
    let title = move || substep.with(|shown| shown.title.clone());
    view! {
        <li class="flex items-start gap-2.5 text-xs">
            <StepMark status=status />
            <span class=title_class>{title}</span>
            <StepTime step=substep />
        </li>
    }
}

/// The sub-steps of a step, under its title.
#[component]
fn SubstepList(substeps: Memo<Vec<PlanStep>>) -> impl IntoView {
    view! {
        <ol class="flex flex-col gap-1 ps-9 pe-2 pt-0.5 pb-2">
            <For each=move || substeps.get() key=|substep| substep.id.clone() let:substep>
                <SubstepRow first=substep substeps=substeps />
            </For>
        </ol>
    }
}

/// The soft highlight of the row the agent is on. It travels from row to
/// row, as a `layoutId` does.
#[component]
fn Highlight(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span aria-hidden="true" class=HIGHLIGHT node_ref=mark.node()></span> }
}

/// The note on a step the agent changed, fading in and out.
#[component]
fn ChangeChip(
    kind: ChangeKind,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    agent: StoredValue<RunAgent>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let name = agent.with_value(|shown| shown.name.clone());
    let series = agent.with_value(|shown| shown.series);
    let color = series_color_of(series).to_string();
    view! {
        <span class="inline-flex" style=move || presence.style() node_ref=presence.node()>
            <Chip color=color>{kind.word()} " by " {name}</Chip>
        </span>
    }
}

/// Why a step failed, opening under its title.
#[component]
fn FailureLine(
    text: String,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span
            class="text-destructive-ink block overflow-hidden text-xs leading-5"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {text}
        </span>
    }
}

/// What a step row draws: the highlight when the agent is on it, the mark,
/// the title with its change, the failure, the time and the chevron.
#[component]
fn StepContent(
    step: Memo<PlanStep>,
    change: Memo<Option<PlanChange>>,
    agent: StoredValue<RunAgent>,
    has_substeps: bool,
    is_open: Memo<bool>,
    /// The step the agent is on: the one that runs, or the next one in the
    /// breath between two steps.
    is_current: Memo<bool>,
    highlight: TravelGroup,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let spring = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let fade = Signal::derive(fade_presence);
    let status = Signal::derive(move || step.with(|shown| shown.status));
    let failure = Memo::new(move |_| step.with(failure_of));
    let failures = Signal::derive(move || listed(failure.get()));
    let failure_rows = use_presence_list(failures, |_: &String| "failure", PresenceMode::Sync);
    let shown_changes = Signal::derive(move || listed(change.get()));
    let change_rows = use_presence_list(
        shown_changes,
        |shown: &PlanChange| shown.kind,
        PresenceMode::Sync,
    );
    let title_class = move || cn(&[STEP_TITLE, title_tone_of(status.get())]);
    let title = move || step.with(|shown| shown.title.clone());
    let highlight_view = move || {
        let is_on = is_current.get();
        is_on.then(|| view! { <Highlight travel=highlight transition=spring /> })
    };
    let chevron = has_substeps.then(|| {
        let classes = Signal::derive(move || cn(&[CHEVRON, chevron_turn_of(is_open.get())]));
        view! { <ChevronDownIcon class=classes /> }
    });
    view! {
        {highlight_view}
        <StepMark status=status />
        <span class="flex min-w-0 flex-1 flex-col gap-1">
            <span class="flex flex-wrap items-center gap-x-2 gap-y-1">
                <span class=title_class>{title}</span>
                <For each=move || change_rows.rows() key=|row| row.key let:row>
                    <ChangeChip kind=row.item.kind presence=row.presence motion=fade agent=agent />
                </For>
            </span>
            <For each=move || failure_rows.rows() key=|row| row.key let:row>
                <FailureLine text=row.item presence=row.presence motion=row_motion />
            </For>
        </span>
        <StepTime step=step />
        {chevron}
    }
    .into_any()
}

/// A step of the list, entering and leaving its place. A step with sub-steps
/// is a button that folds them open.
#[component]
fn StepItem(
    first: PlanStep,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    steps: Signal<Vec<PlanStep>>,
    changes: Signal<Vec<PlanChange>>,
    agent: StoredValue<RunAgent>,
    current_id: Memo<Option<String>>,
    toggled: RwSignal<HashMap<String, bool>>,
    highlight: TravelGroup,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let panel_id = use_id();
    let id = first.id.clone();
    let substep_count = first.substeps.as_ref().map_or(0, Vec::len);
    let has_substeps = substep_count > 0;
    let step_id = id.clone();
    let step = Memo::new(move |previous: Option<&PlanStep>| {
        let found = steps.with(|all| step_by_id(all, &step_id));
        held_of(found, previous, &first)
    });
    let open_id = id.clone();
    let is_open = Memo::new(move |_| {
        let is_running = step.with(|shown| shown.status == StepStatus::Running);
        let chosen = toggled.with(|all| all.get(&open_id).copied());
        chosen.unwrap_or(is_running)
    });
    let change_id = id.clone();
    let change = Memo::new(move |_| changes.with(|all| change_of(all, &change_id)));
    let current_of_row = id.clone();
    let is_current = Memo::new(move |_| {
        current_id.with(|current| current.as_deref() == Some(current_of_row.as_str()))
    });
    let substeps =
        Memo::new(move |_| step.with(|shown| shown.substeps.clone().unwrap_or_default()));
    let status_name = move || step.with(|shown| shown.status.name());
    let toggle = move |_: ev::MouseEvent| {
        let next = !is_open.get_untracked();
        toggled.update(|all| {
            all.insert(id.clone(), next);
        });
    };
    let expanded = move || is_open.get().to_string();
    let is_plain = !has_substeps;
    let controls_id = panel_id.clone();
    let button = has_substeps.then(|| {
        let button_class = cn(&[ROW, STEP_BUTTON]);
        view! {
            <button type="button" aria-expanded=expanded aria-controls=controls_id on:click=toggle class=button_class>
                <StepContent
                    step=step
                    change=change
                    agent=agent
                    has_substeps=has_substeps
                    is_open=is_open
                    is_current=is_current
                    highlight=highlight
                />
            </button>
        }
    });
    let plain = is_plain.then(|| {
        view! {
            <div class=ROW>
                <StepContent
                    step=step
                    change=change
                    agent=agent
                    has_substeps=has_substeps
                    is_open=is_open
                    is_current=is_current
                    highlight=highlight
                />
            </div>
        }
    });
    let fold = has_substeps.then(|| {
        view! {
            <Fold open=is_open id=panel_id>
                <SubstepList substeps=substeps />
            </Fold>
        }
    });
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div data-status=status_name>{button}{plain}{fold}</div>
        </li>
    }
    .into_any()
}

/// The steps of the plan, each entering and leaving its place, with the
/// highlight on the one the agent is on.
#[component]
fn StepList(
    steps: Signal<Vec<PlanStep>>,
    changes: Signal<Vec<PlanChange>>,
    agent: StoredValue<RunAgent>,
    current_id: Memo<Option<String>>,
) -> impl IntoView {
    let toggled = RwSignal::new(HashMap::<String, bool>::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let highlight = use_travel_group();
    let rows = use_presence_list(steps, |step: &PlanStep| step.id.clone(), PresenceMode::Sync);
    view! {
        <ol aria-label="Steps" class="-mx-2 flex flex-col">
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <StepItem
                    first=row.item
                    presence=row.presence
                    motion=motion
                    steps=steps
                    changes=changes
                    agent=agent
                    current_id=current_id
                    toggled=toggled
                    highlight=highlight
                />
            </For>
        </ol>
    }
    .into_any()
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

fn editor_row_of(draft: &[DraftStep], step_id: &str) -> Option<EditorRow> {
    let index = index_of(draft, step_id)?;
    let step = draft.get(index)?;
    let row = EditorRow {
        step: step.clone(),
        index,
        count: draft.len(),
    };
    Some(row)
}

/// A step of the editor: its name, and the buttons that move and remove it.
#[component]
fn EditorItem(
    first: EditorRow,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    draft: RwSignal<Vec<DraftStep>>,
    shows_errors: RwSignal<bool>,
    error_id: StoredValue<String>,
    is_last_step: Memo<bool>,
    on_rename: Callback<(String, String)>,
    on_move: Callback<(String, Direction)>,
    on_remove: Callback<String>,
    on_save: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = first.step.id.clone();
    let substep_count = first.step.substeps.as_ref().map_or(0, Vec::len);
    let has_substeps = substep_count > 0;
    let row_id = id.clone();
    let row = Memo::new(move |previous: Option<&EditorRow>| {
        let found = draft.with(|all| editor_row_of(all, &row_id));
        held_of(found, previous, &first)
    });
    let title = Signal::derive(move || row.with(|shown| shown.step.title.clone()));
    let number = move || row.with(|shown| shown.index + 1);
    let is_first = Signal::derive(move || row.with(|shown| shown.index == 0));
    let is_last = Signal::derive(move || row.with(|shown| shown.index + 1 == shown.count));
    let label = Memo::new(move |_| row.with(|shown| field_label_of(&shown.step, shown.index)));
    let field_label = move || row.with(|shown| step_label_of(shown.index));
    let is_invalid = Memo::new(move |_| {
        let shows = shows_errors.get();
        let is_empty = row.with(|shown| is_blank(&shown.step));
        shows && is_empty
    });
    let invalid = move || is_invalid.get().to_string();
    let described_by = Signal::derive(move || {
        let invalid_now = is_invalid.get();
        error_id.with_value(|error| described_by_of(invalid_now, error))
    });
    let renamed_id = id.clone();
    let rename = Callback::new(move |text: String| on_rename.run((renamed_id.clone(), text)));
    let save_on_enter = move |event: ev::KeyboardEvent| {
        if event.key() != "Enter" {
            return;
        }
        event.prevent_default();
        on_save.run(());
    };
    let up_id = id.clone();
    let move_up =
        Callback::new(move |_: ev::MouseEvent| on_move.run((up_id.clone(), Direction::Up)));
    let down_id = id.clone();
    let move_down =
        Callback::new(move |_: ev::MouseEvent| on_move.run((down_id.clone(), Direction::Down)));
    let removed_id = id.clone();
    let remove = Callback::new(move |_: ev::MouseEvent| on_remove.run(removed_id.clone()));
    let up_label = move || format!("Move {} up", label.get());
    let down_label = move || format!("Move {} down", label.get());
    let remove_label = move || format!("Remove {}", label.get());
    let up_mark = format!("{id}-up");
    let down_mark = format!("{id}-down");
    let note = has_substeps.then(|| {
        let kept = count_of(substep_count, "sub-step", None);
        view! { <p class="text-muted-foreground mt-1 ps-0.5 text-xs">"Keeps its " {kept}</p> }
    });
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex items-start gap-2 px-1 py-1">
                <span class="text-muted-foreground w-4 shrink-0 pt-2 text-end text-xs tabular-nums">{number}</span>
                <div class="min-w-0 flex-1">
                    <Input
                        value=title
                        on_value_change=rename
                        aria_describedby=described_by
                        attr:aria-label=field_label
                        attr:aria-invalid=invalid
                        attr:placeholder="Name the step"
                        attr:data-field=id
                        on:keydown=save_on_enter
                    />
                    {note}
                </div>
                <div class="flex shrink-0 items-center pt-0.5">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        disabled=is_first
                        on_click=move_up
                        attr:aria-label=up_label
                        attr:data-move=up_mark
                        class="text-muted-foreground"
                    >
                        <ArrowUpIcon />
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        disabled=is_last
                        on_click=move_down
                        attr:aria-label=down_label
                        attr:data-move=down_mark
                        class="text-muted-foreground"
                    >
                        <ArrowDownIcon />
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        disabled=is_last_step
                        on_click=remove
                        attr:aria-label=remove_label
                        class="text-muted-foreground"
                    >
                        <XIcon />
                    </Button>
                </div>
            </div>
        </li>
    }
    .into_any()
}

/// The plan made editable: rename, move, remove and add steps, then save
/// or cancel. Escape cancels and Enter in a field saves.
#[component]
fn PlanEditor(
    steps: Vec<PlanStep>,
    on_cancel: Callback<()>,
    on_save: Callback<Vec<PlanStep>>,
) -> impl IntoView {
    let first_draft: Vec<DraftStep> = steps.iter().map(draft_of).collect();
    let draft = RwSignal::new(first_draft);
    let shows_errors = RwSignal::new(false);
    let root_ref = NodeRef::<Div>::new();
    let error_id = StoredValue::new(use_id());
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let rows = use_presence_list(
        draft,
        |step: &DraftStep| step.id.clone(),
        PresenceMode::Sync,
    );
    let has_blank = Memo::new(move |_| draft.with(|all| all.iter().any(is_blank)));
    let shows_blank_error = Memo::new(move |_| {
        let shows = shows_errors.get();
        let blank = has_blank.get();
        shows && blank
    });
    let is_last_step = Memo::new(move |_| draft.with(|all| all.len() == 1));
    let blank_presence = use_presence(shows_blank_error, motion);
    // The rows slide to their new places when the order changes, as with
    // `layout='position'`, measured before the page shows the new order.
    let slide_rows = move || {
        let reduce = should_reduce_motion.get_untracked();
        let spring = spring_of(reduce);
        slide.slide_on_change(spring, reduce);
    };
    let focus_on = move |selector: String| {
        let root = root_ref.get_untracked();
        focus_later(root.map(Into::into), selector);
    };
    // Effects run after mount, and never on the server. The first field
    // takes focus, as with `autoFocus`.
    Effect::new(move |_| {
        let root = root_ref.get();
        let Some(root) = root else {
            return;
        };
        focus_later(Some(root.into()), "[data-field]".to_string());
    });
    let rename = Callback::new(move |(step_id, title): (String, String)| {
        draft.update(|all| {
            let found = all.iter_mut().find(|step| step.id == step_id);
            if let Some(step) = found {
                step.title = title;
            }
        });
    });
    let move_step = Callback::new(move |(step_id, direction): (String, Direction)| {
        let current = draft.get_untracked();
        let Some(index) = index_of(&current, &step_id) else {
            return;
        };
        let Some(target) = target_of(index, direction, current.len()) else {
            return;
        };
        let next = moved_to(current, index, target);
        let count = next.len();
        slide_rows();
        draft.set(next);
        let landing = landing_button_of(target, count, direction);
        let selector = format!("[data-move=\"{step_id}-{}\"]", landing.name());
        focus_on(selector);
    });
    let remove_step = Callback::new(move |step_id: String| {
        let current = draft.get_untracked();
        let Some(index) = index_of(&current, &step_id) else {
            return;
        };
        let next: Vec<DraftStep> = current
            .into_iter()
            .filter(|step| step.id != step_id)
            .collect();
        let neighbour = neighbour_of(&next, index);
        let selector = selector_after_remove_of(neighbour);
        slide_rows();
        draft.set(next);
        focus_on(selector);
    });
    let add_step = move |_: ev::MouseEvent| {
        let stamp = now_ms().floor();
        let id = format!("added-{stamp}");
        let selector = field_selector_of(&id);
        let added = DraftStep {
            id,
            title: String::new(),
            substeps: None,
        };
        slide_rows();
        draft.update(|all| all.push(added));
        focus_on(selector);
    };
    let save = Callback::new(move |()| {
        let current = draft.get_untracked();
        let blank = current.iter().find(|step| is_blank(step));
        if let Some(blank) = blank {
            shows_errors.set(true);
            let selector = field_selector_of(&blank.id);
            focus_on(selector);
            return;
        }
        let plan_steps = current.iter().map(plan_step_of).collect();
        on_save.run(plan_steps);
    });
    let handle_keys = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_cancel.run(());
    };
    let cancel = Callback::new(move |_: ev::MouseEvent| on_cancel.run(()));
    let save_click = Callback::new(move |_: ev::MouseEvent| save.run(()));
    let error_view = move || {
        let is_mounted = blank_presence.is_mounted();
        is_mounted.then(|| {
            view! {
                <p
                    id=error_id.get_value()
                    class="text-destructive-ink overflow-hidden text-xs"
                    style=move || blank_presence.style()
                    node_ref=blank_presence.node()
                >
                    "Name every step, or remove the empty one"
                </p>
            }
        })
    };
    view! {
        <div node_ref=root_ref on:keydown=handle_keys class="flex flex-col gap-3">
            <ol aria-label="Steps to edit" class="-mx-1 flex flex-col" node_ref=slide.node()>
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    {
                        let first = draft.with_untracked(|all| editor_row_of(all, &row.key));
                        first
                            .map(|first| {
                                view! {
                                    <EditorItem
                                        first=first
                                        presence=row.presence
                                        motion=motion
                                        draft=draft
                                        shows_errors=shows_errors
                                        error_id=error_id
                                        is_last_step=is_last_step
                                        on_rename=rename
                                        on_move=move_step
                                        on_remove=remove_step
                                        on_save=save
                                    />
                                }
                            })
                    }
                </For>
            </ol>
            <button type="button" on:click=add_step data-add-step="true" class=ADD_STEP>
                <PlusIcon class="size-4" />
                "Add a step"
            </button>
            {error_view}
            <div class="flex flex-wrap items-center justify-end gap-2">
                <Button r#type="button" variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=cancel>
                    "Cancel"
                </Button>
                <Button r#type="button" size=ButtonSize::Sm on_click=save_click>
                    <CheckIcon />
                    "Save plan"
                </Button>
            </div>
        </div>
    }
    .into_any()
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
    steps: Signal<Vec<PlanStep>>,
    started_at: Signal<Option<f64>>,
    ended_at: Signal<Option<f64>>,
    is_live: Memo<bool>,
) -> impl IntoView {
    let tally = Memo::new(move |_| steps.with(|all| tally_of(all)));
    let value = Signal::derive(move || settled_share_of(tally.get()));
    let done = Signal::derive(move || tally.get().done as f64);
    let total = Signal::derive(move || tally.get().total as f64);
    let noun = move || noun_of(tally.get().total, "step", None);
    let failed_note = move || {
        let failed = tally.get().failed;
        let has_failed = failed > 0;
        has_failed
            .then(|| view! { <span class="text-destructive-ink">", " {failed} " failed"</span> })
    };
    let has_started = Memo::new(move |_| started_at.get().is_some());
    let span = Signal::derive(move || Timespan {
        started_at: started_at.get(),
        ended_at: ended_at.get(),
    });
    let duration = move || {
        let shows = has_started.get();
        shows.then(|| {
            view! { <LiveDuration item=span is_running=is_live class="text-muted-foreground min-w-8 text-end text-xs" /> }
        })
    };
    view! {
        <Progress value=value>
            <div class="flex items-baseline justify-between gap-3">
                <ProgressLabel class="text-muted-foreground text-xs font-normal">
                    <MotionNumber value=done />
                    " of "
                    <MotionNumber value=total />
                    " "
                    {noun}
                    {failed_note}
                </ProgressLabel>
                {duration}
            </div>
        </Progress>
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

fn running_tail_of(step: &PlanStep) -> Option<AnyView> {
    let is_running = step.status == StepStatus::Running;
    if !is_running {
        return None;
    }
    let item = step.timespan();
    let tail = view! {
        ", "
        <LiveDuration item=item is_running=true class="text-muted-foreground" />
    };
    Some(tail.into_any())
}

/// The plan said in one line: the request, the end, or the step it is on.
fn folded_line_of(line: FoldedView) -> AnyView {
    let step_count = count_of(line.step_count, "step", None);
    if line.phase == PlanPhase::Waiting {
        return view! { "Plan of " {step_count} " waits for your approval" }.into_any();
    }
    if line.phase == PlanPhase::Done {
        let end = line.run.ended_at.unwrap_or(0.0);
        let start = line.run.started_at.unwrap_or(0.0);
        let elapsed = end - start;
        let duration = format_duration(elapsed);
        return view! { "Done: " {step_count} " in " {duration} }.into_any();
    }
    let Some(current) = line.current else {
        return view! { {line.phase.label()} }.into_any();
    };
    let tail = running_tail_of(&current.step);
    view! {
        <span class="font-medium">"Step " {current.position} " of " {current.total} ":"</span>
        " "
        {current.step.title}
        {tail}
    }
    .into_any()
}

/// One folded line, entering, at rest or leaving.
#[component]
fn FoldedLineRow(
    first: FoldedView,
    folded: Memo<FoldedView>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let shown = Memo::new(move |previous: Option<&FoldedView>| {
        let latest = folded.get();
        let is_same = latest.key == first.key;
        let found = is_same.then_some(latest);
        held_of(found, previous, &first)
    });
    let line = move || folded_line_of(shown.get());
    view! {
        <span class="block truncate" style=move || presence.style() node_ref=presence.node()>
            {line}
        </span>
    }
}

/// The plan folded into one line.
#[component]
fn FoldedPlan(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    agent: StoredValue<RunAgent>,
    phase: Memo<PlanPhase>,
    steps: Signal<Vec<PlanStep>>,
    started_at: Signal<Option<f64>>,
    ended_at: Signal<Option<f64>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let name = agent.with_value(|shown| shown.name.clone());
    let series = agent.with_value(|shown| shown.series);
    let folded = Memo::new(move |_| {
        let shown_phase = phase.get();
        let run = Timespan {
            started_at: started_at.get(),
            ended_at: ended_at.get(),
        };
        steps.with(|all| folded_view_of(shown_phase, all, run))
    });
    let lines = use_swap(folded, |line: &FoldedView| line.key.clone());
    view! {
        <div
            class="flex min-h-12 items-center gap-2.5 py-2 ps-3 pe-12"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <AgentTile name=name series=series />
            <p class="relative min-w-0 flex-1 truncate text-[13px] leading-5">
                <For each=move || lines.rows() key=|row| row.key.clone() let:row>
                    <FoldedLineRow first=row.item folded=folded presence=row.presence motion=motion />
                </For>
            </p>
        </div>
    }
    .into_any()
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

/// A `div` that enters and leaves as its presence row says, as a
/// `motion.div` in `AnimatePresence` does.
#[component]
fn PresentDiv(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    children: Children,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {children()}
        </div>
    }
}

/// The request for approval or its trace, entering and leaving.
#[component]
fn NoticeRow(
    notice: Notice,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    agent: StoredValue<RunAgent>,
    is_approve_pressed: Signal<bool>,
    on_edit: Callback<()>,
    on_approve: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let style = move || presence.style();
    let node = presence.node();
    let Notice::Trace(resolved_at) = notice else {
        let name = agent.with_value(|shown| shown.name.clone());
        let approve_class =
            Signal::derive(move || pressed_solid_of(is_approve_pressed.get()).to_string());
        let edit = Callback::new(move |_: ev::MouseEvent| on_edit.run(()));
        let approve = Callback::new(move |_: ev::MouseEvent| on_approve.run(()));
        return view! {
            <div
                class="flex min-h-8 flex-wrap items-center justify-between gap-x-3 gap-y-2"
                style=style
                node_ref=node
            >
                <p class="text-muted-foreground text-xs">{name} " starts once you approve"</p>
                <div class="flex items-center gap-2">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=edit
                        attr:data-plan-action="edit"
                    >
                        <PencilIcon />
                        "Edit plan"
                    </Button>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        on_click=approve
                        attr:data-plan-action="approve"
                        class=approve_class
                    >
                        <CheckIcon />
                        "Approve plan"
                    </Button>
                </div>
            </div>
        }
        .into_any();
    };
    view! {
        <p class="text-muted-foreground flex min-h-8 items-center gap-1.5 text-xs" style=style node_ref=node>
            <CheckIcon class="text-success-foreground size-3.5 shrink-0" />
            <span>"You approved this plan, " <RelativeTime at=resolved_at /></span>
        </p>
    }
    .into_any()
}

/// The whole plan: the goal, the progress, the steps or the editor, and the
/// request for approval or its trace.
#[component]
fn FullPlan(
    body_id: String,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    goal: &'static str,
    agent: StoredValue<RunAgent>,
    phase: Memo<PlanPhase>,
    steps: Signal<Vec<PlanStep>>,
    changes: Signal<Vec<PlanChange>>,
    current_id: Memo<Option<String>>,
    started_at: Signal<Option<f64>>,
    ended_at: Signal<Option<f64>>,
    is_live: Memo<bool>,
    is_editing: RwSignal<bool>,
    notices: Memo<Vec<Notice>>,
    is_approve_pressed: Signal<bool>,
    on_edit: Callback<()>,
    on_approve: Callback<()>,
    on_cancel: Callback<()>,
    on_save: Callback<Vec<PlanStep>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let name = agent.with_value(|shown| shown.name.clone());
    let tile_name = name.clone();
    let series = agent.with_value(|shown| shown.series);
    let phase_key = Signal::derive(move || phase.get().name().to_string());
    let variant = Signal::derive(move || phase.get().variant());
    let label = move || phase.get().label();
    let pane = Signal::derive(move || pane_of(is_editing.get()));
    let panes = use_swap(pane, |shown: &Pane| *shown);
    let notice_rows = use_presence_list(
        notices,
        |notice: &Notice| notice.key(),
        PresenceMode::PopLayout,
    );
    view! {
        <div id=body_id class="flex flex-col gap-4 p-4" style=move || presence.style() node_ref=presence.node()>
            <header class="flex items-start gap-3 pe-8">
                <AgentTile name=tile_name series=series size=AgentTileSize::Lg />
                <div class="min-w-0 flex-1">
                    <h3 class="truncate text-sm font-medium" title=goal>
                        {goal}
                    </h3>
                    <div class="mt-1 flex flex-wrap items-center gap-2">
                        <span class="text-muted-foreground text-xs">{name} "’s plan"</span>
                        <Swap swap_key=phase_key>
                            <Badge variant=variant>{label}</Badge>
                        </Swap>
                    </div>
                </div>
            </header>
            <PlanProgress steps=steps started_at=started_at ended_at=ended_at is_live=is_live />
            <div class="relative">
                <For each=move || panes.rows() key=|row| row.key let:row>
                    <PresentDiv presence=row.presence motion=motion>
                        {match row.item {
                            Pane::Editor => {
                                let shown_steps = steps.get_untracked();
                                view! { <PlanEditor steps=shown_steps on_cancel=on_cancel on_save=on_save /> }
                                    .into_any()
                            }
                            Pane::Steps => {
                                view! { <StepList steps=steps changes=changes agent=agent current_id=current_id /> }
                                    .into_any()
                            }
                        }}
                    </PresentDiv>
                </For>
            </div>
            <For each=move || notice_rows.rows() key=|row| row.key let:row>
                <NoticeRow
                    notice=row.item
                    presence=row.presence
                    motion=motion
                    agent=agent
                    is_approve_pressed=is_approve_pressed
                    on_edit=on_edit
                    on_approve=on_approve
                />
            </For>
        </div>
    }
    .into_any()
}

fn toggle_label_of(is_folded: bool) -> &'static str {
    if is_folded {
        return "Unfold the plan";
    }
    "Fold the plan into one line"
}

fn toggle_glyph_of(is_folded: bool) -> AnyView {
    if is_folded {
        return view! { <ChevronsUpDownIcon /> }.into_any();
    }
    view! { <ListCollapseIcon /> }.into_any()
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
    #[prop(into)] steps: Signal<Vec<PlanStep>>,
    #[prop(into)] status: Signal<RunStatus>,
    #[prop(into)] approval: Signal<Option<ApprovalRequest>>,
    /// Steps the agent added or skipped while it worked.
    #[prop(into)]
    changes: Signal<Vec<PlanChange>>,
    #[prop(into)] started_at: Signal<Option<f64>>,
    #[prop(into)] ended_at: Signal<Option<f64>>,
    on_approve: Callback<()>,
    on_save: Callback<Vec<PlanStep>>,
    /// Shows Approve plan held down, for a demonstration that presses it.
    #[prop(into)]
    is_approve_pressed: Signal<bool>,
) -> impl IntoView {
    let is_folded = RwSignal::new(false);
    let is_editing = RwSignal::new(false);
    let root_ref = NodeRef::<Section>::new();
    let body_id = use_id();
    let section_label = format!("{}'s plan: {goal}", agent.name);
    let agent = StoredValue::new(agent);
    let phase = Memo::new(move |_| {
        let shown_status = status.get();
        let is_now_editing = is_editing.get();
        approval.with(|request| {
            changes.with(|all| phase_of(shown_status, request.as_ref(), all, is_now_editing))
        })
    });
    let is_waiting = Memo::new(move |_| phase.get() == PlanPhase::Waiting);
    let shows_trace = Memo::new(move |_| {
        let is_approved = approval.with(|request| was_approved(request.as_ref()));
        let is_now_editing = is_editing.get();
        is_approved && !is_now_editing
    });
    let resolved_at = Memo::new(move |_| approval.with(|request| resolved_at_of(request.as_ref())));
    let notices =
        Memo::new(move |_| notices_of(is_waiting.get(), shows_trace.get(), resolved_at.get()));
    let is_live = Memo::new(move |_| is_live_status(status.get()));
    let current_id = Memo::new(move |_| {
        let live = is_live.get();
        steps.with(|all| current_id_of(all, live))
    });
    let toggle_label = move || toggle_label_of(is_folded.get());
    let expanded = move || {
        let is_open = !is_folded.get();
        is_open.to_string()
    };
    let folded_key = Signal::derive(move || is_folded.get().to_string());
    let shape_key = Signal::derive(move || format!("{}-{}", is_folded.get(), is_editing.get()));
    let toggle_glyph = move || toggle_glyph_of(is_folded.get());
    let focus_on = move |selector: &str| {
        let root = root_ref.get_untracked();
        focus_later(root.map(Into::into), selector.to_string());
    };
    let toggle_folded =
        Callback::new(move |_: ev::MouseEvent| is_folded.update(|folded| *folded = !*folded));
    let approve = Callback::new(move |()| {
        on_approve.run(());
        focus_on(TOGGLE_SELECTOR);
    });
    let start_editing = Callback::new(move |()| is_editing.set(true));
    let cancel_editing = Callback::new(move |()| {
        is_editing.set(false);
        focus_on("[data-plan-action=\"edit\"]");
    });
    let save_editing = Callback::new(move |next_steps: Vec<PlanStep>| {
        on_save.run(next_steps);
        is_editing.set(false);
        focus_on("[data-plan-action=\"approve\"]");
    });
    let look = Signal::derive(move || look_of(is_folded.get()));
    let looks = use_swap(look, |shown: &Look| *shown);
    let fade = Signal::derive(fade_presence);
    let controls_id = StoredValue::new(body_id.clone());
    let body_id = StoredValue::new(body_id);
    let toggle = move || {
        let is_shown = !is_editing.get();
        is_shown.then(|| {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-expanded=expanded
                    attr:aria-controls=controls_id.get_value()
                    attr:aria-label=toggle_label
                    on_click=toggle_folded
                    attr:data-plan-toggle="true"
                    class="text-muted-foreground absolute end-2.5 top-2.5 z-10"
                >
                    <Swap swap_key=folded_key>{toggle_glyph}</Swap>
                </Button>
            }
        })
    };
    view! {
        <section node_ref=root_ref aria-label=section_label class=PLAN_CARD>
            {toggle}
            <KeyedHeight change_key=shape_key>
                <div class="relative">
                    <For each=move || looks.rows() key=|row| row.key let:row>
                        {match row.item {
                            Look::Folded => {
                                view! {
                                    <FoldedPlan
                                        presence=row.presence
                                        motion=fade
                                        agent=agent
                                        phase=phase
                                        steps=steps
                                        started_at=started_at
                                        ended_at=ended_at
                                    />
                                }
                                    .into_any()
                            }
                            Look::Full => {
                                view! {
                                    <FullPlan
                                        body_id=body_id.get_value()
                                        presence=row.presence
                                        motion=fade
                                        goal=goal
                                        agent=agent
                                        phase=phase
                                        steps=steps
                                        changes=changes
                                        current_id=current_id
                                        started_at=started_at
                                        ended_at=ended_at
                                        is_live=is_live
                                        is_editing=is_editing
                                        notices=notices
                                        is_approve_pressed=is_approve_pressed
                                        on_edit=start_editing
                                        on_approve=approve
                                        on_cancel=cancel_editing
                                        on_save=save_editing
                                    />
                                }
                                    .into_any()
                            }
                        }}
                    </For>
                </div>
            </KeyedHeight>
        </section>
    }
    .into_any()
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
    store: RunStore,
    is_active: Signal<bool>,
) -> impl IntoView {
    let initial = store.snapshot();
    let options = RunScriptOptions {
        initial,
        is_active,
        loop_after: None,
    };
    let played = use_run_script(script, options);
    let snapshot = played.snapshot;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let current = snapshot.get();
        store.dispatch(RunEvent::Reset(current));
    });
}

/// An agent's plan, approved and then followed step by step, with a step
/// that fails and the revision the agent makes. The run is built from the
/// plan a person approves, edits included, so its script is not known
/// ahead: it plays into the run, and the demonstration only presses Approve
/// plan and waits.
#[component]
pub fn Agent01() -> impl IntoView {
    let proposal = use_run_script(Vec::new(), RunScriptOptions::new(initial_run()));
    let store = proposal.store;
    let snapshot = proposal.snapshot;
    let restart_run = proposal.restart;
    let script = RwSignal::new(None::<Vec<RunScriptStep>>);
    let (pressed, press) = use_press::<()>();
    let approve_store = store.clone();
    let approve = Callback::new(move |()| {
        let current = approve_store.snapshot();
        let plan = with_revision_slot(current.plan);
        let played = script_of(&plan);
        approve_store.dispatch(RunEvent::PlanSet(plan));
        approve_store.dispatch(plan_approved());
        script.set(Some(played));
    });
    let save_store = store.clone();
    let save = Callback::new(move |next_steps: Vec<PlanStep>| {
        save_store.dispatch(RunEvent::PlanSet(next_steps))
    });
    let reset_run = move || {
        script.set(None);
        restart_run.run(());
    };
    let demo_run_ms = demo_run_ms_of();
    let steps = vec![
        AutoplayStep::new(DECIDE_AFTER_MS, move || press.run(())),
        AutoplayStep::new(PRESS_LEAD, move || approve.run(())),
        AutoplayStep::new(demo_run_ms, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(reset_run);
    let autoplay = use_autoplay::<Div>(steps, options);
    let is_in_view = autoplay.is_in_view;
    let is_autoplaying = autoplay.is_autoplaying;
    let shown_steps = Memo::new(move |_| snapshot.with(|run| visible_steps_of(&run.plan)));
    let changes = Memo::new(move |_| snapshot.with(|run| changes_of(&run.plan)));
    let status = Signal::derive(move || snapshot.with(|run| run.status));
    let approval = Signal::derive(move || snapshot.with(|run| run.approvals.first().cloned()));
    let started_at = Signal::derive(move || snapshot.with(|run| run.started_at));
    let ended_at = Signal::derive(move || snapshot.with(|run| run.ended_at));
    let can_replay = Signal::derive(move || {
        let is_ended = snapshot.with(|run| run.ended_at.is_some());
        let is_person_left = !is_autoplaying.get();
        is_ended && is_person_left
    });
    let spoken = Signal::derive(move || {
        let announcement = snapshot.with(|run| {
            shown_steps.with(|steps| changes.with(|all| announcement_of(run, steps, all)))
        });
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let is_approve_pressed = Signal::derive(move || pressed.get().is_some());
    let runner = move || {
        let played = script.get();
        played.map(|played| view! { <PlanRunner script=played store=store.clone() is_active=is_in_view /> })
    };
    use_kept_height(autoplay.node_ref);
    view! {
        <div node_ref=autoplay.node_ref class="flex min-h-[38.5rem] w-full max-w-[34rem] flex-col gap-2">
            <ClockGate is_active=is_in_view>
                <AgentPlan
                    goal=GOAL
                    agent=planner()
                    steps=shown_steps
                    status=status
                    approval=approval
                    changes=changes
                    started_at=started_at
                    ended_at=ended_at
                    on_approve=approve
                    on_save=save
                    is_approve_pressed=is_approve_pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=autoplay.restart label="Replay the plan" />
            </div>
            <LiveRegion message=spoken />
            {runner}
        </div>
    }
}

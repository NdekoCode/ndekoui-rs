use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::icons::{
    CalendarIcon, CheckIcon, ClockIcon, LoaderIcon, MinusIcon, PauseIcon, PlayIcon, XIcon, ZapIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::RunAgent;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::SPRING;
use crate::components::lib::run_session::resting_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::{ClockGate, use_live_now};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::crew::writer;

const MARK_KEYS: [&str; 4] = ["ArrowLeft", "ArrowRight", "Home", "End"];

const MINUTE_MS: f64 = 60_000.0;

const HOUR_MS: f64 = 60.0 * MINUTE_MS;

const SCHEDULE: &str = "Every weekday at 9:00";

const CRON: &str = "0 9 * * 1-5";

const TASK: &str = "Writes the weekly digest of supplier price changes";

const NEXT_RUN_IN_MS: f64 = 3.0 * HOUR_MS + 12.0 * MINUTE_MS;

const RUN_MS: f64 = 1900.0;

const MAX_MARKS: usize = 7;

const LOOP_AFTER_MS: f64 = 3000.0;

const MARK_SLIDE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        x: Some(14.0),
        scale: Some(0.8),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        x: Some(0.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        x: Some(-14.0),
        scale: Some(0.8),
        ..Target::NONE
    },
    transition: SPRING,
    delay: 0.0,
    exit_transition: SPRING,
    exit_delay: 0.0,
};

const MARK_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SPRING,
    delay: 0.0,
    exit_transition: SPRING,
    exit_delay: 0.0,
};

/// How a past run of a scheduled agent ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunMarkStatus {
    Done,
    Failed,
    Skipped,
    Running,
}

impl RunMarkStatus {
    const fn name(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
            Self::Running => "running",
        }
    }

    const fn word(self) -> &'static str {
        match self {
            Self::Done => "Done",
            Self::Failed => "Failed",
            Self::Skipped => "Skipped",
            Self::Running => "Running",
        }
    }

    const fn look(self) -> &'static str {
        match self {
            Self::Done => "bg-success/15 text-success-foreground",
            Self::Failed => "bg-destructive/15 text-destructive-ink",
            Self::Skipped => "bg-foreground/[0.06] text-muted-foreground",
            Self::Running => "bg-info/15 text-info-foreground",
        }
    }
}

/// A run of a scheduled agent, as a mark of its history.
#[derive(Clone, Debug, PartialEq)]
pub struct RunMark {
    pub id: String,
    pub status: RunMarkStatus,
    /// When the run happened, in a few words: "Mon 9 Nov".
    pub when: &'static str,
    /// What to say of the run, in a few words: "Done in 38 s".
    pub note: &'static str,
}

fn mark_glyph_of(status: RunMarkStatus) -> AnyView {
    match status {
        RunMarkStatus::Done => view! { <CheckIcon class="size-3" /> }.into_any(),
        RunMarkStatus::Failed => view! { <XIcon class="size-3" /> }.into_any(),
        RunMarkStatus::Skipped => view! { <MinusIcon class="size-3" /> }.into_any(),
        RunMarkStatus::Running => view! { <LoaderIcon class="size-3 animate-spin" /> }.into_any(),
    }
}

fn mark_label_of(run: &RunMark) -> String {
    let word = run.status.word();
    format!("{}: {word}. {}", run.when, run.note)
}

fn until_of(milliseconds: f64) -> String {
    if milliseconds <= 0.0 {
        return "any moment".to_string();
    }
    let hour_share = milliseconds / HOUR_MS;
    let hours = hour_share.floor();
    let past_hour = milliseconds % HOUR_MS;
    let minute_share = past_hour / MINUTE_MS;
    let minutes = minute_share.floor();
    if hours > 0.0 {
        return format!("in {hours}h {minutes}m");
    }
    let past_minute = milliseconds % MINUTE_MS;
    let second_share = past_minute / 1000.0;
    let seconds = second_share.floor();
    format!("in {minutes}m {seconds}s")
}

fn done_count_of(runs: &[RunMark]) -> usize {
    let done = runs.iter().filter(|run| run.status == RunMarkStatus::Done);
    done.count()
}

fn summary_of(runs: &[RunMark]) -> String {
    let done_count = done_count_of(runs);
    format!("{done_count} of {} runs done", runs.len())
}

fn readout_of(active: Option<&RunMark>, runs: &[RunMark]) -> String {
    let Some(active) = active else {
        return summary_of(runs);
    };
    mark_label_of(active)
}

fn tab_stop_of(runs: &[RunMark], tab_stop_id: Option<&str>) -> Option<String> {
    let known = runs.iter().find(|run| Some(run.id.as_str()) == tab_stop_id);
    if let Some(known) = known {
        return Some(known.id.clone());
    }
    let last = runs.last();
    last.map(|run| run.id.clone())
}

fn tab_index_of(is_tab_stop: bool) -> i32 {
    if is_tab_stop {
        return 0;
    }
    -1
}

fn mark_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return MARK_FADE;
    }
    MARK_SLIDE
}

fn order_of(runs: &[RunMark]) -> Vec<String> {
    let ids = runs.iter().map(|run| run.id.clone());
    ids.collect()
}

fn active_of(runs: &[RunMark], active_id: Option<&str>) -> Option<RunMark> {
    let active = runs.iter().find(|run| Some(run.id.as_str()) == active_id);
    active.cloned()
}

/// The mark of the group a key moves the focus to: the first, the last, or
/// the one before or after `mark`.
fn target_mark_of(mark: &Element, key: &str) -> Option<Element> {
    let group = mark.parent_element()?;
    if key == "Home" {
        return group.first_element_child();
    }
    if key == "End" {
        return group.last_element_child();
    }
    if key == "ArrowLeft" {
        return mark.previous_element_sibling();
    }
    mark.next_element_sibling()
}

fn focus_button_in(mark: &Element) {
    let Ok(Some(found)) = mark.query_selector("button") else {
        return;
    };
    let Ok(found) = found.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = found.focus();
}

/// Arrow keys, Home and End move the focus along the marks.
fn move_focus(event: ev::KeyboardEvent) {
    let key = event.key();
    let is_mark_key = MARK_KEYS.contains(&key.as_str());
    if !is_mark_key {
        return;
    }
    let Some(target) = event.target() else {
        return;
    };
    let Ok(button) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let is_button = button.tag_name() == "BUTTON";
    if !is_button {
        return;
    }
    let Some(mark) = button.parent_element() else {
        return;
    };
    event.prevent_default();
    let next = target_mark_of(&mark, &key);
    let Some(next) = next else {
        return;
    };
    focus_button_in(&next);
}

/// The clock reads 0 until the page is live, so the countdown holds a dash
/// instead of a wrong time.
#[component]
fn NextRunIn(at: f64) -> impl IntoView {
    let now = use_live_now(1000, true);
    let text = move || {
        let current = now.get();
        let has_clock = current > 0.0;
        if !has_clock {
            return "-".to_string();
        }
        until_of(at - current)
    };
    view! { <span class="tabular-nums">{text}</span> }
}

/// The last runs as marks the keyboard walks, and a line that reads the
/// pointed or focused one.
#[component]
fn RunMarks(#[prop(into)] runs: Signal<Vec<RunMark>>) -> impl IntoView {
    let hovered_id = RwSignal::new(None::<String>);
    let focused_id = RwSignal::new(None::<String>);
    let tab_stop_id = RwSignal::new(None::<String>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence = Signal::derive(move || mark_presence_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let drawn = RwSignal::new(runs.get_untracked());
    // Effects run after mount, and never on the server. The marks are
    // measured before the page shows the new order, then slide there.
    Effect::new(move |_| {
        let next = runs.get();
        let next_order = order_of(&next);
        let drawn_order = drawn.with_untracked(|shown| order_of(shown));
        if next_order != drawn_order {
            let reduce = should_reduce_motion.get_untracked();
            slide.slide_on_change(SPRING, reduce);
        }
        drawn.set(next);
    });
    let rows = use_presence_list(
        drawn,
        |run: &RunMark| run.id.clone(),
        PresenceMode::PopLayout,
    );
    let active_id = Signal::derive(move || {
        let hovered = hovered_id.get();
        hovered.or_else(|| focused_id.get())
    });
    let tab_stop = Signal::derive(move || {
        let chosen = tab_stop_id.get();
        runs.with(|all| tab_stop_of(all, chosen.as_deref()))
    });
    let readout = move || {
        let chosen = active_id.get();
        runs.with(|all| {
            let active = active_of(all, chosen.as_deref());
            readout_of(active.as_ref(), all)
        })
    };
    let group_label = move || runs.with(|all| format!("Last {} runs", all.len()));
    view! {
        <div class="flex flex-col gap-2">
            <div
                role="group"
                aria-label=group_label
                on:keydown=move_focus
                class="relative flex items-center"
                node_ref=slide.node()
            >
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <MarkRow
                        run=row.item
                        runs=drawn
                        presence=row.presence
                        motion=presence
                        tab_stop=tab_stop
                        hovered_id=hovered_id
                        focused_id=focused_id
                        tab_stop_id=tab_stop_id
                    />
                </For>
            </div>
            <p class="text-muted-foreground min-h-5 text-xs leading-5">{readout}</p>
        </div>
    }
}

/// One mark, entering, at rest or leaving. It follows its run while the run
/// is drawn, and keeps its last look once it leaves.
#[component]
fn MarkRow(
    run: RunMark,
    runs: RwSignal<Vec<RunMark>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    tab_stop: Signal<Option<String>>,
    hovered_id: RwSignal<Option<String>>,
    focused_id: RwSignal<Option<String>>,
    tab_stop_id: RwSignal<Option<String>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = run.id.clone();
    let fallback = run.clone();
    let current = Signal::derive(move || {
        let found = runs.with(|all| active_of(all, Some(id.as_str())));
        found.unwrap_or_else(|| fallback.clone())
    });
    let status = Signal::derive(move || current.with(|run| run.status));
    let label = move || current.with(mark_label_of);
    let tab_index = move || {
        let stop = tab_stop.get();
        let is_tab_stop = current.with(|run| Some(&run.id) == stop.as_ref());
        tab_index_of(is_tab_stop)
    };
    let look_class = move || {
        let look = status.get().look();
        cn(&[
            "inline-flex size-5 items-center justify-center rounded-[5px] transition-colors duration-200",
            look,
        ])
    };
    let swap_key = Signal::derive(move || status.get().name().to_string());
    let glyph = move || mark_glyph_of(status.get());
    let hover_id = run.id.clone();
    let focus_id = run.id.clone();
    view! {
        <span class="inline-flex" style=move || presence.style() node_ref=presence.node()>
            <button
                type="button"
                aria-label=label
                tabindex=tab_index
                on:pointerenter=move |_| hovered_id.set(Some(hover_id.clone()))
                on:pointerleave=move |_| hovered_id.set(None)
                on:focus=move |_| {
                    focused_id.set(Some(focus_id.clone()));
                    tab_stop_id.set(Some(focus_id.clone()));
                }
                on:blur=move |_| focused_id.set(None)
                class="focus-visible:ring-ring/25 inline-flex size-7 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]"
            >
                <span class=look_class>
                    <Swap swap_key=swap_key>{glyph}</Swap>
                </span>
            </button>
        </span>
    }
}

fn pause_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Resume";
    }
    "Pause"
}

fn pause_glyph_of(is_paused: bool) -> AnyView {
    if is_paused {
        return view! { <PlayIcon /> }.into_any();
    }
    view! { <PauseIcon /> }.into_any()
}

fn badge_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Paused";
    }
    "Active"
}

fn badge_variant_of(is_paused: bool) -> BadgeVariant {
    if is_paused {
        return BadgeVariant::Secondary;
    }
    BadgeVariant::Success
}

fn next_line_tone_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "opacity-45";
    }
    "opacity-100"
}

fn has_running_of(runs: &[RunMark]) -> bool {
    runs.iter().any(|run| run.status == RunMarkStatus::Running)
}

/// What the schedule shows, as the script moves it.
#[derive(Clone, Debug, PartialEq)]
struct ScheduleState {
    is_paused: bool,
    runs: Vec<RunMark>,
    next_run_number: u32,
}

#[derive(Clone, Debug, PartialEq)]
enum ScheduleAction {
    Paused(bool),
    Run,
    Finish,
    Hold,
}

fn past_run(id: &str, status: RunMarkStatus, when: &'static str, note: &'static str) -> RunMark {
    RunMark {
        id: id.to_string(),
        status,
        when,
        note,
    }
}

fn past_runs() -> Vec<RunMark> {
    vec![
        past_run("run-1", RunMarkStatus::Done, "Fri 30 Oct", "Done in 38 s"),
        past_run("run-2", RunMarkStatus::Done, "Mon 2 Nov", "Done in 41 s"),
        past_run("run-3", RunMarkStatus::Done, "Tue 3 Nov", "Done in 36 s"),
        past_run(
            "run-4",
            RunMarkStatus::Skipped,
            "Wed 4 Nov",
            "The run before it was still going",
        ),
        past_run("run-5", RunMarkStatus::Done, "Thu 5 Nov", "Done in 44 s"),
        past_run(
            "run-6",
            RunMarkStatus::Failed,
            "Fri 6 Nov",
            "The supplier portal did not answer",
        ),
        past_run("run-7", RunMarkStatus::Done, "Mon 9 Nov", "Done in 39 s"),
    ]
}

fn initial() -> ScheduleState {
    ScheduleState {
        is_paused: false,
        runs: past_runs(),
        next_run_number: 8,
    }
}

fn started(state: &ScheduleState) -> ScheduleState {
    let is_busy = has_running_of(&state.runs);
    if is_busy {
        return state.clone();
    }
    let run = RunMark {
        id: format!("run-{}", state.next_run_number),
        status: RunMarkStatus::Running,
        when: "Today",
        note: "Started with Run now",
    };
    let mut runs = state.runs.clone();
    runs.push(run);
    let overflow = runs.len().saturating_sub(MAX_MARKS);
    runs.drain(..overflow);
    ScheduleState {
        runs,
        next_run_number: state.next_run_number + 1,
        ..state.clone()
    }
}

fn finished_run_of(run: &RunMark) -> RunMark {
    if run.status != RunMarkStatus::Running {
        return run.clone();
    }
    RunMark {
        status: RunMarkStatus::Done,
        note: "Done in 40 s",
        ..run.clone()
    }
}

fn finished(state: &ScheduleState) -> ScheduleState {
    let runs = state.runs.iter().map(finished_run_of);
    ScheduleState {
        runs: runs.collect(),
        ..state.clone()
    }
}

fn reducer(state: &ScheduleState, action: &ScheduleAction) -> ScheduleState {
    match action {
        ScheduleAction::Paused(is_paused) => ScheduleState {
            is_paused: *is_paused,
            ..state.clone()
        },
        ScheduleAction::Run => started(state),
        ScheduleAction::Finish => finished(state),
        ScheduleAction::Hold => state.clone(),
    }
}

fn script() -> Vec<SessionStep<ScheduleState, ScheduleAction>> {
    vec![
        SessionStep::new(1800.0, ScheduleAction::Paused(true))
            .by(StepBy::Demo)
            .press("pause"),
        SessionStep::new(2000.0, ScheduleAction::Paused(false))
            .by(StepBy::Demo)
            .press("pause"),
        SessionStep::new(1500.0, ScheduleAction::Run)
            .by(StepBy::Demo)
            .press("run"),
        SessionStep::new(RUN_MS, ScheduleAction::Finish),
        SessionStep::new(3800.0, ScheduleAction::Hold),
    ]
}

fn session_config() -> SessionConfig<ScheduleState, ScheduleAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, |state, action, _| {
        reducer(state, action)
    });
    SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS)
}

fn announcement_of(state: &ScheduleState) -> String {
    let running = has_running_of(&state.runs);
    if running {
        return "A run started".to_string();
    }
    if state.is_paused {
        return "The schedule is paused".to_string();
    }
    String::new()
}

/// An agent that runs on a schedule, with its last runs as marks: pause it,
/// resume it or run it now.
#[component]
pub fn Agent12() -> impl IntoView {
    let timeouts = use_timeouts();
    let next_run_at = now_ms() + NEXT_RUN_IN_MS;
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let is_paused = Signal::derive(move || state.with(|state| state.is_paused));
    let runs = Signal::derive(move || state.with(|state| state.runs.clone()));
    let can_replay = Signal::derive(move || {
        let has_run_now = state.with(|state| state.runs.iter().any(|run| run.when == "Today"));
        let is_script_over = is_finished.get();
        let is_person_left = !is_autoplaying.get();
        let is_settled = is_script_over && is_person_left;
        has_run_now && is_settled
    });
    let spoken = Signal::derive(move || {
        let announcement = state.with(announcement_of);
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let change_paused =
        Callback::new(move |is_paused: bool| act.run(ScheduleAction::Paused(is_paused)));
    let run_now = Callback::new(move |()| {
        act.run(ScheduleAction::Run);
        timeouts.schedule(move || act.run(ScheduleAction::Finish), RUN_MS as u64);
    });
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });
    let is_pause_pressed = Signal::derive(move || pressed.get() == Some("pause"));
    let is_run_pressed = Signal::derive(move || pressed.get() == Some("run"));
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[27rem] w-full max-w-[30rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <ScheduledAgent
                    agent=writer()
                    task=TASK
                    schedule=SCHEDULE
                    cron=CRON
                    next_run_at=next_run_at
                    is_paused=is_paused
                    runs=runs
                    on_paused_change=change_paused
                    on_run_now=run_now
                    is_pause_pressed=is_pause_pressed
                    is_run_pressed=is_run_pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=replay />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}

/// A scheduled agent: what it does, when it runs next, its last runs, and
/// the buttons that pause it or run it now.
#[component]
fn ScheduledAgent(
    agent: RunAgent,
    #[prop(into)] task: String,
    /// The schedule in words: "Every weekday at 9:00".
    #[prop(into)]
    schedule: String,
    /// The same schedule as a cron expression: "0 9 * * 1-5".
    #[prop(into)]
    cron: String,
    /// When the next run starts, in milliseconds.
    next_run_at: f64,
    #[prop(into)] is_paused: Signal<bool>,
    /// The last runs, oldest first.
    #[prop(into)]
    runs: Signal<Vec<RunMark>>,
    #[prop(into, optional)] on_paused_change: Option<Callback<bool>>,
    #[prop(into, optional)] on_run_now: Option<Callback<()>>,
    /// Shows Pause held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_pause_pressed: Signal<bool>,
    /// Shows Run now held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_run_pressed: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let pause_label = Signal::derive(move || pause_label_of(is_paused.get()).to_string());
    let badge_label = Signal::derive(move || badge_label_of(is_paused.get()).to_string());
    let badge_variant = Signal::derive(move || badge_variant_of(is_paused.get()));
    let is_running = Signal::derive(move || runs.with(|all| has_running_of(all)));
    let paused_key = Signal::derive(move || is_paused.get().to_string());
    let toggle_pause = move |_: ev::MouseEvent| {
        let next = !is_paused.get_untracked();
        if let Some(on_paused_change) = on_paused_change {
            on_paused_change.run(next);
        }
    };
    let run_now = move |_: ev::MouseEvent| {
        if let Some(on_run_now) = on_run_now {
            on_run_now.run(());
        }
    };
    let label = format!("{}, scheduled", agent.name);
    let heading = agent.name.clone();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            "bg-card hairline-ring ring-border @container flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            &caller_classes,
        ])
    };
    let next_line_class = move || {
        let tone = next_line_tone_of(is_paused.get());
        cn(&[
            "flex items-center gap-2.5 text-[13px] transition-opacity duration-200",
            tone,
        ])
    };
    let pause_class = Signal::derive(move || pressed_quiet_of(is_pause_pressed.get()).to_string());
    let run_class = Signal::derive(move || pressed_solid_of(is_run_pressed.get()).to_string());
    let next_run = move || {
        if is_paused.get() {
            return view! { <span>"Paused"</span> }.into_any();
        }
        view! { <NextRunIn at=next_run_at /> }.into_any()
    };
    view! {
        <section aria-label=label class=classes>
            <header class="flex items-start gap-3">
                <AgentTile name=agent.name series=agent.series size=AgentTileSize::Lg />
                <div class="flex min-w-0 flex-1 flex-col">
                    <h3 class="truncate text-sm font-medium">{heading}</h3>
                    <p class="text-muted-foreground text-xs leading-5">{task}</p>
                </div>
                <Swap swap_key=badge_label>
                    <Badge variant=badge_variant>{move || badge_label.get()}</Badge>
                </Swap>
            </header>
            <div class="bg-foreground/[0.04] dark:bg-foreground/[0.06] flex flex-col gap-2.5 rounded-lg p-3">
                <p class="flex flex-wrap items-center gap-x-2.5 gap-y-1.5 text-[13px]">
                    <CalendarIcon class="text-muted-foreground size-4 shrink-0" />
                    <span>{schedule}</span>
                    <code class="bg-foreground/[0.06] text-muted-foreground inline-flex h-5 items-center rounded-md px-1.5 font-mono text-[11px]">
                        {cron}
                    </code>
                </p>
                <p class=next_line_class>
                    <ClockIcon class="text-muted-foreground size-4 shrink-0" />
                    <span class="text-muted-foreground">"Next run"</span>
                    <Swap swap_key=paused_key>{next_run}</Swap>
                </p>
            </div>
            <RunMarks runs=runs />
            <div class="flex flex-wrap items-center gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=toggle_pause
                    class=pause_class
                >
                    <Swap swap_key=pause_label>{move || pause_glyph_of(is_paused.get())}</Swap>
                    <Swap swap_key=pause_label>{move || pause_label.get()}</Swap>
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    disabled=is_running
                    focusable_when_disabled=true
                    on_click=run_now
                    class=run_class
                >
                    <ZapIcon />
                    "Run now"
                </Button>
            </div>
        </section>
    }
}

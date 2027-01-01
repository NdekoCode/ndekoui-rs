use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CalendarIcon, CheckIcon, ClockIcon, LoaderIcon, MinusIcon, PauseIcon, PlayIcon, XIcon, ZapIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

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

const MARK: &str = "run-mark";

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

    fn look(self) -> Look {
        match self {
            Self::Done => Look::new()
                .bg(theme().success.opacity(0.15))
                .text_color(theme().success_foreground),
            Self::Failed => Look::new()
                .bg(theme().destructive.opacity(0.15))
                .text_color(theme().destructive_ink),
            Self::Skipped => Look::new()
                .bg(theme().foreground.opacity(0.06))
                .text_color(theme().muted_foreground),
            Self::Running => Look::new()
                .bg(theme().info.opacity(0.15))
                .text_color(theme().info_foreground),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunMark {
    pub id: String,
    pub status: RunMarkStatus,
    pub when: &'static str,
    pub note: &'static str,
}

fn mark_glyph_of(status: RunMarkStatus) -> AnyElement {
    match status {
        RunMarkStatus::Done => CheckIcon::new()
            .look(Look::new().size_3())
            .into_any_element(),
        RunMarkStatus::Failed => XIcon::new().look(Look::new().size_3()).into_any_element(),
        RunMarkStatus::Skipped => MinusIcon::new()
            .look(Look::new().size_3())
            .into_any_element(),
        RunMarkStatus::Running => LoaderIcon::new()
            .look(Look::new().size_3().animate(Animation::Spin))
            .into_any_element(),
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

struct NextRunIn {
    key: Key,
    at: f64,
}

component!(NextRunIn);

impl NextRunIn {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            at: 0.0,
        }
    }

    pub fn at(mut self, at: f64) -> Self {
        self.at = at;
        self
    }
}

impl RenderOnce for NextRunIn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { at, .. } = self;

        let now = use_live_now(window, cx, 1000, true);
        let current = now();
        let has_clock = current > 0.0;
        if !has_clock {
            return div()
                .look(Look::new().tabular())
                .child("-")
                .into_any_element();
        }
        let until = until_of(at - current);
        div()
            .look(Look::new().tabular())
            .child(until)
            .into_any_element()
    }
}

fn focus_step_of(key: &str) -> Option<i64> {
    let all = MAX_MARKS as i64;
    match key {
        "ArrowLeft" => Some(-1),
        "ArrowRight" => Some(1),
        "Home" => Some(-all),
        "End" => Some(all),
        _ => None,
    }
}

fn move_focus(event: KeyDownEvent) {
    let key = html::key_of(&event).to_string();
    let Some(step) = focus_step_of(&key) else {
        return;
    };
    prevent_default();
    page::step_among(MARK, step);
}

struct RunMarks {
    key: Key,
    runs: Vec<RunMark>,
}

component!(RunMarks);

impl RunMarks {
    #[track_caller]
    pub fn new(runs: Vec<RunMark>) -> Self {
        Self {
            key: Key::here(),
            runs,
        }
    }
}

impl RenderOnce for RunMarks {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { runs, .. } = self;

        let hovered_id = use_signal(window, cx, || None::<String>);
        let focused_id = use_signal(window, cx, || None::<String>);
        let tab_stop_id = use_signal(window, cx, || None::<String>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let presence = mark_presence_of(reduce);
        let order = order_of(&runs);
        let layout = order.join(" ");
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout, &SPRING, reduce);
        let rows = use_presence_list(
            window,
            cx,
            &runs,
            |run: &RunMark| run.id.clone(),
            PresenceMode::PopLayout,
        );
        let mark_rows = rows.rows();
        let hovered = hovered_id();
        let focused = focused_id();
        let active_id = hovered.or(focused);
        let active = active_of(&runs, active_id.as_deref());
        let chosen_stop = tab_stop_id();
        let tab_stop = tab_stop_of(&runs, chosen_stop.as_deref());
        let readout = readout_of(active.as_ref(), &runs);
        let group_label = format!("Last {} runs", runs.len());
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                html::tag()
                    .look(Look::new().relative().flex().items_center())
                    .role(Role::Group)
                    .aria_label(group_label)
                    .on_key_down(move_focus)
                    .children(mark_rows.into_iter().map(|row| {
                        let is_tab_stop = Some(&row.item.id) == tab_stop.as_ref();
                        MarkRow::new(row.item, row.presence, presence)
                            .key(row.key.clone())
                            .is_tab_stop(is_tab_stop)
                            .on_hover(move |id: Option<String>| hovered_id.set(id))
                            .on_focus_change(move |id: Option<String>| {
                                let is_focused = id.is_some();
                                if is_focused {
                                    tab_stop_id.set(id.clone());
                                }
                                focused_id.set(id);
                            })
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_h_5()
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(readout),
            )
    }
}

struct MarkRow {
    key: Key,
    run: RunMark,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_tab_stop: bool,
    on_hover: EventHandler<Option<String>>,
    on_focus_change: EventHandler<Option<String>>,
}

component!(MarkRow);

impl MarkRow {
    #[track_caller]
    pub fn new(run: RunMark, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            run,
            presence,
            motion,
            is_tab_stop: false,
            on_hover: Callback::new(|_| {}),
            on_focus_change: Callback::new(|_| {}),
        }
    }

    pub fn is_tab_stop(mut self, is_tab_stop: bool) -> Self {
        self.is_tab_stop = is_tab_stop;
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(Option<String>) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_focus_change(mut self, on_focus_change: impl Fn(Option<String>) + 'static) -> Self {
        self.on_focus_change = Callback::new(on_focus_change);
        self
    }
}

impl RenderOnce for MarkRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run,
            presence,
            motion,
            is_tab_stop,
            on_hover,
            on_focus_change,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let label = mark_label_of(&run);
        let tab_index = tab_index_of(is_tab_stop);
        let look_look = cn([
            Look::new()
                .flex()
                .size_5()
                .items_center()
                .justify_center()
                .rounded(px(5.0))
                .transition(Moves::COLORS, 200, Curve::Default),
            run.status.look(),
        ]);
        let hover_id = run.id.clone();
        let focus_id = run.id.clone();
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(
                html::button()
                    .look(
                        Look::new()
                            .flex()
                            .size_7()
                            .cursor_pointer()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_md)
                            .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .aria_label(label)
                    .data(MARK, true)
                    .tabindex(tab_index)
                    .on_pointer_enter({
                        let on_hover = on_hover.clone();
                        move |_| on_hover.call(Some(hover_id.clone()))
                    })
                    .on_pointer_leave(move |_| on_hover.call(None))
                    .on_focus({
                        let on_focus_change = on_focus_change.clone();
                        move |_| on_focus_change.call(Some(focus_id.clone()))
                    })
                    .on_blur(move |_| on_focus_change.call(None))
                    .child(
                        div().look(look_look).child(
                            Swap::new()
                                .swap_key(run.status.name())
                                .content(move || mark_glyph_of(run.status)),
                        ),
                    ),
            )
            .carried(presence)
    }
}

fn pause_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Resume";
    }
    "Pause"
}

fn pause_glyph_of(is_paused: bool) -> AnyElement {
    if is_paused {
        return PlayIcon::new().into_any_element();
    }
    PauseIcon::new().into_any_element()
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

fn next_line_tone_of(is_paused: bool) -> Look {
    if is_paused {
        return Look::new().opacity(0.45);
    }
    Look::new().opacity(1.0)
}

fn has_running_of(runs: &[RunMark]) -> bool {
    runs.iter().any(|run| run.status == RunMarkStatus::Running)
}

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

pub struct Agent12 {
    key: Key,
}

component!(Agent12);
ndekoui_gpui::default_new!(Agent12);

#[allow(dead_code)]
impl Agent12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timeouts = use_timeouts(window, cx);
        let next_run_at = use_hook(window, cx, || now_ms() + NEXT_RUN_IN_MS);
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let has_run_now = state.runs.iter().any(|run| run.when == "Today");
        let is_script_over = session.is_finished();
        let is_person_left = !is_autoplaying;
        let is_settled = is_script_over && is_person_left;
        let can_replay = has_run_now && is_settled;
        let announcement = announcement_of(&state);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let pressed = session.pressed();
        let is_pause_pressed = pressed == Some("pause");
        let is_run_pressed = pressed == Some("run");
        let run_now = move |_: ()| {
            session.act(ScheduleAction::Run);
            timeouts.schedule(move || session.act(ScheduleAction::Finish), RUN_MS as u64);
        };
        let replay = move |_: ()| {
            timeouts.clear_all();
            session.restart();
        };
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(27.0))
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    ScheduledAgent::new(writer(), state.runs)
                        .task(TASK)
                        .schedule(SCHEDULE)
                        .cron(CRON)
                        .next_run_at(next_run_at)
                        .is_paused(state.is_paused)
                        .on_paused_change(move |is_paused: bool| {
                            session.act(ScheduleAction::Paused(is_paused))
                        })
                        .on_run_now(run_now)
                        .is_pause_pressed(is_pause_pressed)
                        .is_run_pressed(is_run_pressed),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay(replay)),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

struct ScheduledAgent {
    key: Key,
    agent: RunAgent,
    task: String,
    schedule: String,
    cron: String,
    next_run_at: f64,
    is_paused: bool,
    runs: Vec<RunMark>,
    on_paused_change: Option<EventHandler<bool>>,
    on_run_now: Option<EventHandler<()>>,
    is_pause_pressed: bool,
    is_run_pressed: bool,
    look: Option<Look>,
}

component!(ScheduledAgent);

#[allow(dead_code)]
impl ScheduledAgent {
    #[track_caller]
    pub fn new(agent: RunAgent, runs: Vec<RunMark>) -> Self {
        Self {
            key: Key::here(),
            agent,
            task: String::new(),
            schedule: String::new(),
            cron: String::new(),
            next_run_at: 0.0,
            is_paused: false,
            runs,
            on_paused_change: None,
            on_run_now: None,
            is_pause_pressed: false,
            is_run_pressed: false,
            look: None,
        }
    }

    pub fn task(mut self, task: impl Into<String>) -> Self {
        self.task = task.into();
        self
    }

    pub fn schedule(mut self, schedule: impl Into<String>) -> Self {
        self.schedule = schedule.into();
        self
    }

    pub fn cron(mut self, cron: impl Into<String>) -> Self {
        self.cron = cron.into();
        self
    }

    pub fn next_run_at(mut self, next_run_at: f64) -> Self {
        self.next_run_at = next_run_at;
        self
    }

    pub fn is_paused(mut self, is_paused: bool) -> Self {
        self.is_paused = is_paused;
        self
    }

    pub fn on_paused_change(mut self, on_paused_change: impl Fn(bool) + 'static) -> Self {
        self.on_paused_change = Some(Callback::new(on_paused_change));
        self
    }

    pub fn on_run_now(mut self, on_run_now: impl Fn(()) + 'static) -> Self {
        self.on_run_now = Some(Callback::new(on_run_now));
        self
    }

    pub fn is_pause_pressed(mut self, is_pause_pressed: bool) -> Self {
        self.is_pause_pressed = is_pause_pressed;
        self
    }

    pub fn is_run_pressed(mut self, is_run_pressed: bool) -> Self {
        self.is_run_pressed = is_run_pressed;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ScheduledAgent {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            agent,
            task,
            schedule,
            cron,
            next_run_at,
            is_paused,
            runs,
            on_paused_change,
            on_run_now,
            is_pause_pressed,
            is_run_pressed,
            look,
            ..
        } = self;

        let pause_label = pause_label_of(is_paused);
        let badge_label = badge_label_of(is_paused);
        let badge_variant = badge_variant_of(is_paused);
        let is_running = has_running_of(&runs);
        let toggle_pause = {
            let is_paused = is_paused.clone();
            move |_: ClickEvent| {
                if let Some(on_paused_change) = on_paused_change.clone() {
                    on_paused_change.call(!is_paused);
                }
            }
        };
        let run_now = move |_: ClickEvent| {
            if let Some(on_run_now) = on_run_now.clone() {
                on_run_now.call(());
            }
        };
        let label = format!("{}, scheduled", agent.name);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new()
                .bg(theme().card)
                .ring(theme().hairline, theme().border)
                .container()
                .flex()
                .flex_col()
                .gap_4()
                .rounded(theme().radius_xl)
                .p_4()
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ]),
            caller_looks,
        ]);
        let next_line_look = cn([
            Look::new()
                .flex()
                .items_center()
                .gap_2p5()
                .text_size(px(13.0))
                .transition(Moves::OPACITY, 200, Curve::Default),
            next_line_tone_of(is_paused),
        ]);
        div()
            .look(looks)
            .role(Role::Region)
            .aria_label(label)
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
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
                                    .child(agent.name.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(task),
                            ),
                    )
                    .child(
                        Swap::new().swap_key(badge_label).content(move || {
                            Badge::new().variant(badge_variant).child(badge_label)
                        }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .rounded(theme().radius_lg)
                            .p_3()
                            .dark(|look| look.bg(theme().foreground.opacity(0.06))),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_2p5()
                                    .gap_y_1p5()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                CalendarIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_4()
                                        .flex_shrink_0(),
                                ),
                            )
                            .child(div().child(schedule))
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().font_family(MONO),
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.06))
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .h_5()
                                            .items_center()
                                            .rounded(theme().radius_md)
                                            .px_1p5()
                                            .font_family(MONO)
                                            .text_size(px(11.0)),
                                    ]))
                                    .child(cron),
                            ),
                    )
                    .child(
                        div()
                            .look(next_line_look)
                            .child(
                                ClockIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_4()
                                        .flex_shrink_0(),
                                ),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Next run"),
                            )
                            .child(Swap::new().swap_key(is_paused.to_string()).content({
                                let is_paused = is_paused.clone();
                                move || {
                                    if is_paused {
                                        div().child("Paused").into_any_element()
                                    } else {
                                        NextRunIn::new().at(next_run_at).into_any_element()
                                    }
                                }
                            })),
                    ),
            )
            .child(RunMarks::new(runs))
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Button::new()
                            .look(pressed_quiet_of(is_pause_pressed))
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(toggle_pause)
                            .child(
                                Swap::new()
                                    .swap_key(pause_label)
                                    .content(move || pause_glyph_of(is_paused)),
                            )
                            .child(
                                Swap::new()
                                    .swap_key(pause_label)
                                    .content(move || pause_label),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(pressed_solid_of(is_run_pressed))
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .disabled(is_running)
                            .focusable_when_disabled(true)
                            .on_click(run_now)
                            .child(ZapIcon::new())
                            .child("Run now"),
                    ),
            )
    }
}

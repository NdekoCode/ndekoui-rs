use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::file_drop::{FileData, FileDrop, FileInput, use_window_file_drop};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArrowUpIcon, BookOpenIcon, CircleCheckIcon, CircleXIcon, FileTextIcon, GlobeIcon, HandIcon,
    LoaderIcon, MicIcon, PaperclipIcon, RotateCcwIcon, SlidersIcon, TerminalIcon, XIcon,
};
use ndekoui_gpui::motion::{
    Course, CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target,
    Transition, use_layout_slide, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::{ClockGateContext, use_run_snapshot};
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::lib::agent_run::{
    PlanStep, PlanStepPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus, RunStore, StepStatus,
    Timespan, create_run_store, elapsed_of, format_duration,
};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::recipes::control_recipe;
use crate::components::lib::words::{append_word, count_of, words_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuGroupLabel, Side,
};
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipMenuTrigger, TooltipTrigger};

use super::parts::clock::ClockSince;
use super::parts::use_autosize::{Autosize, is_send_key, use_autosize};

#[derive(Clone, Debug, PartialEq)]
enum TrayLine {
    Listening { since: f64 },
    Working { title: String, span: Timespan },
    Waiting,
    Answered { span: Timespan },
    Stopped { span: Timespan },
    Failed { detail: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TrayLineKind {
    Listening,
    Working,
    Waiting,
    Answered,
    Stopped,
    Failed,
}

fn kind_of(line: &TrayLine) -> TrayLineKind {
    match line {
        TrayLine::Listening { .. } => TrayLineKind::Listening,
        TrayLine::Working { .. } => TrayLineKind::Working,
        TrayLine::Waiting => TrayLineKind::Waiting,
        TrayLine::Answered { .. } => TrayLineKind::Answered,
        TrayLine::Stopped { .. } => TrayLineKind::Stopped,
        TrayLine::Failed { .. } => TrayLineKind::Failed,
    }
}

fn kind_key_of(kind: TrayLineKind) -> &'static str {
    match kind {
        TrayLineKind::Listening => "listening",
        TrayLineKind::Working => "working",
        TrayLineKind::Waiting => "waiting",
        TrayLineKind::Answered => "answered",
        TrayLineKind::Stopped => "stopped",
        TrayLineKind::Failed => "failed",
    }
}

const LINE_FADE_IN: Transition = Transition::tween(0.2, EASE_IN_OUT);

const LINE_FADE_OUT: Transition = Transition::tween(0.14, EASE_IN_OUT);

const LINE_PRESENCE: PresenceMotion = PresenceMotion {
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
    transition: LINE_FADE_IN,
    delay: 0.0,
    exit_transition: LINE_FADE_OUT,
    exit_delay: 0.0,
};

fn clock_box_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .w_12()
        .flex_shrink_0()
        .text_right()
}

fn tray_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .rounded(theme().radius_2xl)
        .p_1()
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn status_row_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .origin(0.0, 0.5)
        .items_center()
        .gap_2p5()
        .pl_3()
        .pr_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .flex_col()
        .gap_1()
        .rounded(theme().radius_2xl + px(-4.0))
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| look.ring_color(theme().foreground.opacity(0.15)))
}

fn field_look() -> Look {
    Look::new()
        .max_h_auto()
        .min_h_10()
        .border_0()
        .bg(transparent_black())
        .px_2()
        .py_1p5()
        .shadow_none()
        .ring_width(px(0.0))
        .focus_visible(|look| look.ring_width(px(0.0)))
        .dark(|look| look.bg(transparent_black()))
}

fn chip_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .flex()
        .h_6()
        .max_w_full()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .pl_1p5()
        .pr_0p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn tool_count_look() -> Look {
    Look::new()
        .chip_3d(theme().primary)
        .absolute()
        .right_neg_1()
        .top_neg_1()
        .flex()
        .h_4()
        .min_w_4()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1()
        .text_size(px(10.0))
        .font_weight(FontWeight::MEDIUM)
}

fn running_step_of(run: &RunSnapshot) -> Option<&PlanStep> {
    run.plan
        .iter()
        .find(|step| step.status == StepStatus::Running)
}

fn failed_step_of(run: &RunSnapshot) -> Option<&PlanStep> {
    run.plan
        .iter()
        .find(|step| step.status == StepStatus::Failed)
}

fn is_working(run: &RunSnapshot) -> bool {
    let is_running = run.status == RunStatus::Running;
    let is_waiting = run.status == RunStatus::Waiting;
    is_running || is_waiting
}

fn finished_duration_of(span: Timespan) -> String {
    let start = span.started_at.unwrap_or(0.0);
    let end = span.ended_at.unwrap_or(start);
    let elapsed = elapsed_of(span, end);
    format_duration(elapsed)
}

fn working_title_of(run: &RunSnapshot) -> String {
    let Some(step) = running_step_of(run) else {
        return "Starting".to_string();
    };
    step.title.clone()
}

fn failure_detail_of(run: &RunSnapshot) -> String {
    let fallback = "The answer failed".to_string();
    let Some(step) = failed_step_of(run) else {
        return fallback;
    };
    let Some(detail) = &step.detail else {
        return fallback;
    };
    detail.clone()
}

fn tray_line_of(run: &RunSnapshot, listening_since: Option<f64>) -> Option<TrayLine> {
    if let Some(since) = listening_since {
        return Some(TrayLine::Listening { since });
    }
    let span = run.timespan();
    match run.status {
        RunStatus::Running => {
            let title = working_title_of(run);
            Some(TrayLine::Working { title, span })
        }
        RunStatus::Waiting => Some(TrayLine::Waiting),
        RunStatus::Done => Some(TrayLine::Answered { span }),
        RunStatus::Cancelled => Some(TrayLine::Stopped { span }),
        RunStatus::Failed => {
            let detail = failure_detail_of(run);
            Some(TrayLine::Failed { detail })
        }
        RunStatus::Idle => None,
    }
}

fn line_text_of(line: &TrayLine) -> String {
    match line {
        TrayLine::Listening { .. } => "Listening".to_string(),
        TrayLine::Working { title, .. } => title.clone(),
        TrayLine::Waiting => "Waiting on you".to_string(),
        TrayLine::Answered { span } => {
            let duration = finished_duration_of(*span);
            format!("Answered in {duration}")
        }
        TrayLine::Stopped { span } => {
            let duration = finished_duration_of(*span);
            format!("Stopped after {duration}")
        }
        TrayLine::Failed { detail } => detail.clone(),
    }
}

fn text_tone_of(kind: TrayLineKind) -> Look {
    if kind == TrayLineKind::Failed {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().foreground.opacity(0.8))
}

fn line_role_of(is_demonstrated: bool) -> Option<&'static str> {
    if is_demonstrated {
        return None;
    }
    Some("status")
}

fn is_on_screen_of(gate: Option<ClockGateContext>) -> bool {
    let Some(ClockGateContext(is_open)) = gate else {
        return true;
    };
    is_open()
}

struct StopGlyph {
    key: Key,
    look: Look,
}

component!(StopGlyph);

impl StopGlyph {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for StopGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let looks = cn([
            Look::new()
                .size_2p5()
                .rounded(px(2.0))
                .using(|look, vars| look.bg(vars.current())),
            look,
        ]);
        div().look(looks).data("aria-hidden", true)
    }
}

struct LineGlyph {
    key: Key,
    kind: TrayLineKind,
    listening_intensity: f64,
}

component!(LineGlyph);

impl LineGlyph {
    #[track_caller]
    pub fn new(kind: TrayLineKind) -> Self {
        Self {
            key: Key::here(),
            kind,
            listening_intensity: 0.0,
        }
    }

    pub fn listening_intensity(mut self, listening_intensity: f64) -> Self {
        self.listening_intensity = listening_intensity;
        self
    }
}

impl RenderOnce for LineGlyph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            kind,
            listening_intensity,
            ..
        } = self;

        let gate = try_use_context::<ClockGateContext>(window, cx);
        let is_on_screen = is_on_screen_of(gate);
        match kind {
            TrayLineKind::Listening => LevelBars::new()
                .look(Look::new().h_3p5().gap(px(2.0)))
                .is_active(is_on_screen)
                .intensity(listening_intensity)
                .count(4)
                .seed(2.0)
                .bar_look(Look::new().w(px(2.0)))
                .into_any_element(),
            TrayLineKind::Working => LoaderIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_3p5()
                        .animate(Animation::Spin),
                )
                .into_any_element(),
            TrayLineKind::Waiting => HandIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().warning_foreground)
                        .size_3p5(),
                )
                .into_any_element(),
            TrayLineKind::Answered => CircleCheckIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().success_foreground)
                        .size_3p5(),
                )
                .into_any_element(),
            TrayLineKind::Stopped => StopGlyph::new()
                .look(Look::new().text_color(theme().muted_foreground).size_2())
                .into_any_element(),
            TrayLineKind::Failed => CircleXIcon::new()
                .look(Look::new().text_color(theme().destructive_ink).size_3p5())
                .into_any_element(),
        }
    }
}

struct LineTime {
    key: Key,
    line: TrayLine,
}

component!(LineTime);

impl LineTime {
    #[track_caller]
    pub fn new(line: TrayLine) -> Self {
        Self {
            key: Key::here(),
            line,
        }
    }
}

impl RenderOnce for LineTime {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { line, .. } = self;

        match line {
            TrayLine::Listening { since } => ClockSince::new()
                .look(clock_box_look())
                .started_at(since)
                .is_running(true)
                .into_any_element(),
            TrayLine::Working { span, .. } => LiveDuration::new()
                .look(clock_box_look())
                .item(span)
                .is_running(true)
                .into_any_element(),
            _ => Empty.into_any_element(),
        }
    }
}

const LANDING: Transition = Transition::tween(0.32, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const LANDING_SWELL: f64 = 0.04;

/// One way of the nudge. It goes, then comes back.
const NUDGE: Transition = Transition::tween(0.14, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const NUDGE_PX: f64 = 4.0;

fn landing_look(elapsed: f64) -> Option<Look> {
    let course = Course::new(&LANDING);
    if course.is_over(elapsed) {
        return None;
    }
    let left = 1.0 - course.share(elapsed);
    let scale = 1.0 + LANDING_SWELL * left;
    Some(Look::new().scale(scale as f32))
}

fn nudge_look(elapsed: f64) -> Option<Look> {
    let course = Course::new(&NUDGE);
    let back = elapsed - course.milliseconds();
    if back < 0.0 {
        let reach = NUDGE_PX * course.share(elapsed);
        return Some(Look::new().translate_x(px(reach as f32)));
    }
    if course.is_over(back) {
        return None;
    }
    let left = 1.0 - course.share(back);
    let reach = NUDGE_PX * left;
    Some(Look::new().translate_x(px(reach as f32)))
}

/// The row lands when the answer is there, and gives a nudge when it failed.
#[track_caller]
fn use_kind_move(window: &mut Window, cx: &mut App, kind: TrayLineKind, reduce: bool) -> Look {
    let last = use_hook(window, cx, || CopyValue::new((kind, None::<f64>)));
    let (last_kind, _) = last.get();
    if last_kind != kind {
        let started_at = (!reduce).then(now_ms);
        last.set((kind, started_at));
    }
    let (_, started_at) = last.get();
    let Some(started_at) = started_at else {
        return Look::new();
    };
    let elapsed = now_ms() - started_at;
    let moved = match kind {
        TrayLineKind::Answered => landing_look(elapsed),
        TrayLineKind::Failed => nudge_look(elapsed),
        _ => None,
    };
    let Some(moved) = moved else {
        last.set((kind, None));
        return Look::new();
    };
    window.request_animation_frame();
    moved
}

struct StatusLine {
    key: Key,
    line: TrayLine,
    listening_intensity: f64,
    on_retry: EventHandler<()>,
    is_retry_pressed: bool,
}

component!(StatusLine);

impl StatusLine {
    #[track_caller]
    pub fn new(line: TrayLine) -> Self {
        Self {
            key: Key::here(),
            line,
            listening_intensity: 0.0,
            on_retry: Callback::new(|_| {}),
            is_retry_pressed: false,
        }
    }

    pub fn listening_intensity(mut self, listening_intensity: f64) -> Self {
        self.listening_intensity = listening_intensity;
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(()) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }

    pub fn is_retry_pressed(mut self, is_retry_pressed: bool) -> Self {
        self.is_retry_pressed = is_retry_pressed;
        self
    }
}

impl RenderOnce for StatusLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            line,
            listening_intensity,
            on_retry,
            is_retry_pressed,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let kind = kind_of(&line);
        let moved = use_kind_move(window, cx, kind, should_reduce_motion());
        let kind_key = kind_key_of(kind);
        let text = line_text_of(&line);
        let tone = text_tone_of(kind);
        let text_looks = cn([
            Look::new().min_w_0().flex_1().truncate().transition(
                Moves::COLORS,
                200,
                Curve::Default,
            ),
            tone,
        ]);
        let can_retry = kind == TrayLineKind::Failed;
        let pressed = pressed_quiet_of(is_retry_pressed);
        let retry_looks = cn([Look::new().h_6().px_2(), pressed]);
        html::tag()
            .look(cn([status_row_look(), moved]))
            .child(
                Swap::new()
                    .look(Look::new().size_3p5().flex_shrink_0().justify_center())
                    .swap_key(kind_key)
                    .content(move || LineGlyph::new(kind).listening_intensity(listening_intensity)),
            )
            .child(div().look(text_looks).child(WordRoll::new().text(text)))
            .child(LineTime::new(line))
            .when(can_retry, |parent| {
                parent.child(
                    Button::new()
                        .look(retry_looks)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| on_retry.call(()))
                        .child(RotateCcwIcon::new().look(Look::new().size_3p5()))
                        .child("Retry"),
                )
            })
    }
}

pub struct StatusTray {
    key: Key,
    run: RunSnapshot,
    listening_since: Option<f64>,
    listening_intensity: f64,
    on_retry: EventHandler<()>,
    is_retry_pressed: bool,
    is_demonstrated: bool,
    children: Vec<AnyElement>,
}

component!(StatusTray);

#[allow(dead_code)]
impl StatusTray {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            listening_since: None,
            listening_intensity: 0.0,
            on_retry: Callback::new(|_| {}),
            is_retry_pressed: false,
            is_demonstrated: false,
            children: Vec::new(),
        }
    }

    pub fn listening_since(mut self, listening_since: f64) -> Self {
        self.listening_since = Some(listening_since);
        self
    }

    pub fn listening_intensity(mut self, listening_intensity: f64) -> Self {
        self.listening_intensity = listening_intensity;
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(()) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }

    pub fn is_retry_pressed(mut self, is_retry_pressed: bool) -> Self {
        self.is_retry_pressed = is_retry_pressed;
        self
    }

    pub fn is_demonstrated(mut self, is_demonstrated: bool) -> Self {
        self.is_demonstrated = is_demonstrated;
        self
    }
}

impl ParentElement for StatusTray {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StatusTray {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run,
            listening_since,
            listening_intensity,
            on_retry,
            is_retry_pressed,
            is_demonstrated,
            children,
            ..
        } = self;

        let line = tray_line_of(&run, listening_since);
        let has_line = line.is_some();
        let kept_line = use_hook(window, cx, || CopyValue::new(TrayLine::Waiting));
        if let Some(current) = line {
            kept_line.set(current);
        }
        let shown_line = kept_line.peek().clone();
        let presence = use_presence(window, cx, has_line, LINE_PRESENCE);
        let role = line_role_of(is_demonstrated);
        div()
            .look(tray_look())
            .child(div().look(Look::new().relative().z(10)).children(children))
            .child(
                div()
                    .look(Look::new().relative().overflow_hidden())
                    .child(AnimatedSize::new().when(has_line, |parent| {
                        parent.child(div().look(Look::new().h_9()).data("aria-hidden", true))
                    }))
                    .when(presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().absolute().left_0().right_0().bottom_0(),
                                    presence.look(),
                                ]))
                                .when_some(role.and_then(html::role_named), |parent, role| {
                                    parent.role(role)
                                })
                                .child(
                                    StatusLine::new(shown_line)
                                        .listening_intensity(listening_intensity)
                                        .on_retry(move |event| on_retry.call(event))
                                        .is_retry_pressed(is_retry_pressed),
                                )
                                .carried(presence),
                        )
                    }),
            )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayKeyMode {
    Mic,
    Send,
    Stop,
    StopListening,
}

fn key_label_of(mode: TrayKeyMode) -> &'static str {
    match mode {
        TrayKeyMode::Mic => "Dictate a prompt",
        TrayKeyMode::Send => "Send the prompt",
        TrayKeyMode::Stop => "Stop the answer",
        TrayKeyMode::StopListening => "Stop listening",
    }
}

fn glyph_key_of(mode: TrayKeyMode) -> &'static str {
    match mode {
        TrayKeyMode::Mic => "mic",
        TrayKeyMode::Send => "send",
        TrayKeyMode::Stop => "stop",
        TrayKeyMode::StopListening => "stop",
    }
}

fn key_glyph_of(mode: TrayKeyMode) -> AnyElement {
    if mode == TrayKeyMode::Mic {
        return MicIcon::new().into_any_element();
    }
    if mode == TrayKeyMode::Send {
        return ArrowUpIcon::new().into_any_element();
    }
    StopGlyph::new().into_any_element()
}

fn tray_key_mode_of(is_listening: bool, is_answering: bool, has_text: bool) -> TrayKeyMode {
    if is_listening {
        return TrayKeyMode::StopListening;
    }
    if is_answering {
        return TrayKeyMode::Stop;
    }
    if has_text {
        return TrayKeyMode::Send;
    }
    TrayKeyMode::Mic
}

pub struct TrayKey {
    key: Key,
    mode: TrayKeyMode,
    on_press: EventHandler<TrayKeyMode>,
    is_pressed: bool,
}

component!(TrayKey);

#[allow(dead_code)]
impl TrayKey {
    #[track_caller]
    pub fn new(mode: TrayKeyMode) -> Self {
        Self {
            key: Key::here(),
            mode,
            on_press: Callback::new(|_| {}),
            is_pressed: false,
        }
    }

    pub fn on_press(mut self, on_press: impl Fn(TrayKeyMode) + 'static) -> Self {
        self.on_press = Callback::new(on_press);
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }
}

impl RenderOnce for TrayKey {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            mode,
            on_press,
            is_pressed,
            ..
        } = self;

        let label = key_label_of(mode);
        let glyph_key = glyph_key_of(mode);
        let looks = pressed_solid_of(is_pressed);
        Button::new()
            .look(looks)
            .size(ButtonSize::Icon)
            .aria_label(label)
            .on_click({
                let mode = mode.clone();
                move |_| on_press.call(mode)
            })
            .child(
                Swap::new()
                    .swap_key(glyph_key)
                    .content(move || key_glyph_of(mode)),
            )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ToolId {
    Docs,
    Web,
    Code,
}

#[derive(Clone, Copy)]
struct Tool {
    id: ToolId,
    key: &'static str,
    label: &'static str,
    step: &'static str,
    step_ms: u64,
    failure: &'static str,
}

const TOOLS: [Tool; 3] = [
    Tool {
        id: ToolId::Docs,
        key: "docs",
        label: "Search the docs",
        step: "Searching the docs",
        step_ms: 1500,
        failure: "The docs search timed out",
    },
    Tool {
        id: ToolId::Web,
        key: "web",
        label: "Search the web",
        step: "Searching the web",
        step_ms: 1300,
        failure: "The web search was refused",
    },
    Tool {
        id: ToolId::Code,
        key: "code",
        label: "Run code",
        step: "Running the code",
        step_ms: 1200,
        failure: "The code ran past its time limit",
    },
];

fn tool_icon_of(id: ToolId) -> AnyElement {
    match id {
        ToolId::Docs => BookOpenIcon::new().into_any_element(),
        ToolId::Web => GlobeIcon::new().into_any_element(),
        ToolId::Code => TerminalIcon::new().into_any_element(),
    }
}

const READ_MS: u64 = 1100;

const WRITE_MS: u64 = 1700;

const WRITE_FAILURE: &str = "The model stopped responding";

const ANSWERED_HOLD_MS: u64 = 1800;

const STOPPED_HOLD_MS: u64 = 1800;

const FIRST_WORD_MS: u64 = 450;

const WORD_GAP_MS: u64 = 260;

const QUIET_INTENSITY: f64 = 0.12;

const MAX_FIELD_HEIGHT: f64 = 168.0;

const DICTATION: &str = "Summarize the open pull requests and flag any that touch billing";

const DEMO_PROMPTS: [&str; 3] = [
    DICTATION,
    "Which Brightmoor invoices are still unpaid?",
    "Draft a reply to the pricing question from Ostrava",
];

const FAILING_ROUND: usize = 3;

fn idle_run() -> RunSnapshot {
    RunSnapshot {
        id: "answer".to_string(),
        title: "Answer".to_string(),
        ..RunSnapshot::default()
    }
}

fn answered_run() -> RunSnapshot {
    RunSnapshot {
        status: RunStatus::Done,
        started_at: Some(0.0),
        ended_at: Some(4300.0),
        ..idle_run()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PressKey {
    Key,
    Retry,
}

#[derive(Clone, Debug, PartialEq)]
struct TrayFile {
    id: String,
    name: String,
}

fn tray_file(id: &str, name: &str) -> TrayFile {
    TrayFile {
        id: id.to_string(),
        name: name.to_string(),
    }
}

fn seed_files() -> Vec<TrayFile> {
    vec![
        tray_file("seed-invoices", "q3-invoices.csv"),
        tray_file("seed-pricing", "brightmoor-pricing.pdf"),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Answers,
    Fails,
}

fn outcome_key_of(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Answers => "answers",
        Outcome::Fails => "fails",
    }
}

fn outcome_of_key(key: &str) -> Option<Outcome> {
    if key == "answers" {
        return Some(Outcome::Answers);
    }
    if key == "fails" {
        return Some(Outcome::Fails);
    }
    None
}

fn outcome_segments() -> Vec<Segment> {
    vec![
        Segment::new("answers", "Answers"),
        Segment::new("fails", "Fails"),
    ]
}

#[derive(Clone)]
struct TimedEvent {
    at: u64,
    event: RunEvent,
}

struct Timeline {
    events: Vec<TimedEvent>,
    ends_at: u64,
}

#[derive(Clone)]
struct SentPrompt {
    text: String,
    steps: Vec<PlanStep>,
}

fn sent_text_of(sent: Option<SentPrompt>) -> String {
    let Some(sent) = sent else {
        return String::new();
    };
    sent.text
}

fn read_title_of(file_count: usize) -> String {
    if file_count == 0 {
        return "Reading the question".to_string();
    }
    let files = count_of(file_count, "file", None);
    format!("Reading {files}")
}

fn tool_of(id: &str) -> Option<Tool> {
    TOOLS.into_iter().find(|tool| tool.key == id)
}

fn is_tool_step(step: &PlanStep) -> bool {
    tool_of(&step.id).is_some()
}

fn step_ms_of(step: &PlanStep) -> u64 {
    if step.id == "read" {
        return READ_MS;
    }
    if step.id == "write" {
        return WRITE_MS;
    }
    let Some(tool) = tool_of(&step.id) else {
        return WRITE_MS;
    };
    tool.step_ms
}

fn failure_of(step: &PlanStep) -> &'static str {
    let Some(tool) = tool_of(&step.id) else {
        return WRITE_FAILURE;
    };
    tool.failure
}

fn plan_step(id: &str, title: String) -> PlanStep {
    PlanStep {
        id: id.to_string(),
        title,
        ..PlanStep::default()
    }
}

fn plan_of(file_count: usize, tools: &[ToolId]) -> Vec<PlanStep> {
    let read_title = read_title_of(file_count);
    let mut steps = vec![plan_step("read", read_title)];
    for tool in TOOLS {
        let is_on = tools.contains(&tool.id);
        if is_on {
            steps.push(plan_step(tool.key, tool.step.to_string()));
        }
    }
    steps.push(plan_step("write", "Writing the answer".to_string()));
    steps
}

fn failing_step_id_of(steps: &[PlanStep]) -> String {
    let mut tool_steps = steps.iter().filter(|step| is_tool_step(step));
    let last_tool = tool_steps.next_back();
    let Some(last_tool) = last_tool else {
        return "write".to_string();
    };
    last_tool.id.clone()
}

fn step_event(id: &str, patch: PlanStepPatch) -> RunEvent {
    RunEvent::StepUpdated {
        id: id.to_string(),
        patch,
    }
}

fn status_patch(status: StepStatus) -> PlanStepPatch {
    PlanStepPatch {
        status: Some(status),
        ..PlanStepPatch::default()
    }
}

fn failed_patch(detail: &str) -> PlanStepPatch {
    PlanStepPatch {
        status: Some(StepStatus::Failed),
        detail: Some(detail.to_string()),
        ..PlanStepPatch::default()
    }
}

fn timeline_of(steps: &[PlanStep], should_fail: bool) -> Timeline {
    let mut events = Vec::new();
    let failing_id = failing_step_id_of(steps);
    let mut at = 0;
    for step in steps {
        let running = step_event(&step.id, status_patch(StepStatus::Running));
        events.push(TimedEvent { at, event: running });
        at += step_ms_of(step);
        let is_failing_step = step.id == failing_id;
        let is_failing = should_fail && is_failing_step;
        if is_failing {
            let failed = step_event(&step.id, failed_patch(failure_of(step)));
            events.push(TimedEvent { at, event: failed });
            let finished = RunEvent::RunFinished(RunOutcome::Failed);
            events.push(TimedEvent {
                at,
                event: finished,
            });
            return Timeline {
                events,
                ends_at: at,
            };
        }
        let done = step_event(&step.id, status_patch(StepStatus::Done));
        events.push(TimedEvent { at, event: done });
    }
    let finished = RunEvent::RunFinished(RunOutcome::Done);
    events.push(TimedEvent {
        at,
        event: finished,
    });
    Timeline {
        events,
        ends_at: at,
    }
}

fn announcement_of(line: Option<&TrayLine>) -> String {
    let Some(line) = line else {
        return String::new();
    };
    let text = line_text_of(line);
    if kind_of(line) == TrayLineKind::Stopped {
        return format!("{text}. Your prompt is back in the field");
    }
    text
}

fn tools_label_of(count: usize) -> String {
    let tools = count_of(count, "tool", None);
    format!("Tools, {tools} on")
}

fn files_space_of(has_files: bool) -> Look {
    if has_files {
        return Look::new().px_1().pt_1();
    }
    Look::new()
}

fn order_of(files: &[TrayFile]) -> String {
    let ids: Vec<&str> = files.iter().map(|file| file.id.as_str()).collect();
    ids.join("\n")
}

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const CHIP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

fn chip_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let spring = spring_of(should_reduce_motion);
    PresenceMotion {
        initial: CHIP_HIDDEN,
        animate: CHIP_SHOWN,
        exit: CHIP_HIDDEN,
        transition: spring,
        delay: 0.0,
        exit_transition: spring,
        exit_delay: 0.0,
    }
}

fn has_text_of(draft: &str) -> bool {
    let trimmed = draft.trim();
    !trimmed.is_empty()
}

fn level_intensity_of(is_speaking: bool) -> f64 {
    if is_speaking {
        return 1.0;
    }
    QUIET_INTENSITY
}

fn with_tool(tools: &[ToolId], id: ToolId, is_on: bool) -> Vec<ToolId> {
    let kept = tools.iter().filter(|tool| **tool != id);
    let mut others: Vec<ToolId> = kept.copied().collect();
    if is_on {
        others.push(id);
    }
    others
}

fn toggle_tool(tools: Signal<Vec<ToolId>>, id: ToolId, is_on: bool) {
    let current = tools.peek().clone();
    let next = with_tool(&current, id, is_on);
    tools.set(next);
}

struct FileChip {
    key: Key,
    file: TrayFile,
    presence: PresenceRow,
    on_remove: EventHandler<String>,
}

component!(FileChip);

impl FileChip {
    #[track_caller]
    pub fn new(file: TrayFile, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            file,
            presence,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FileChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            file,
            presence,
            on_remove,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = chip_motion_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let remove_label = format!("Remove {}", file.name);
        let id = file.id.clone();
        div()
            .look(cn([chip_look(), presence.look()]))
            .child(
                FileTextIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_3p5()
                        .flex_shrink_0(),
                ),
            )
            .child(
                div()
                    .look(Look::new().max_w(rems(9.0)).truncate())
                    .child(file.name.clone()),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground).size_5())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(remove_label)
                    .on_click(move |_| on_remove.call(id.clone()))
                    .child(XIcon::new().look(Look::new().size_3())),
            )
            .carried(presence)
    }
}

struct FileChips {
    key: Key,
    files: Vec<TrayFile>,
    on_remove: EventHandler<String>,
}

component!(FileChips);

impl FileChips {
    #[track_caller]
    pub fn new(files: Vec<TrayFile>) -> Self {
        Self {
            key: Key::here(),
            files,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FileChips {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            files, on_remove, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let slide = use_layout_slide(window, cx);
        let glide = spring_of(reduce);
        let order = order_of(&files);
        slide.follow(&order, &glide, reduce);
        let list = use_presence_list(
            window,
            cx,
            &files,
            |file: &TrayFile| file.id.clone(),
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        let has_files = !files.is_empty();
        let list_looks = cn([
            Look::new().flex().flex_wrap().gap_1p5(),
            files_space_of(has_files),
        ]);
        div()
            .look(list_looks)
            .role(Role::List)
            .aria_label("Attached files")
            .children(rows.into_iter().map(|row| {
                FileChip::new(row.item, row.presence)
                    .key(row.key.clone())
                    .on_remove({
                        let on_remove = on_remove.clone();
                        move |event| on_remove.call(event)
                    })
            }))
    }
}

struct ToolsMenu {
    key: Key,
    tools: Signal<Vec<ToolId>>,
    disabled: bool,
}

component!(ToolsMenu);

impl ToolsMenu {
    #[track_caller]
    pub fn new(tools: Signal<Vec<ToolId>>) -> Self {
        Self {
            key: Key::here(),
            tools,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for ToolsMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tools, disabled, ..
        } = self;

        let current = tools();
        let count = current.len();
        let has_tools = count > 0;
        let number = count as f64;
        let aria_label = tools_label_of(count);
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        let trigger_look = cn([trigger_look, Look::new().relative()]);
        DropdownMenu::new()
            .disabled(disabled)
            .child(
                Tooltip::new()
                    .child(
                        TooltipMenuTrigger::new()
                            .look(trigger_look)
                            .aria_label(aria_label)
                            .child(SlidersIcon::new())
                            .when(has_tools, |parent| {
                                parent.child(
                                    div()
                                        .look(tool_count_look())
                                        .data("aria-hidden", true)
                                        .child(MotionNumber::new().value(number)),
                                )
                            }),
                    )
                    .child(TooltipContent::new().child("Tools")),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().min_w(rems(13.0)))
                    .side(Side::Top)
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuGroupLabel::new().child("Tools for this answer"))
                            .children(TOOLS.into_iter().map(|tool| {
                                DropdownMenuCheckboxItem::new()
                                    .key(tool.key)
                                    .checked(current.contains(&tool.id))
                                    .on_checked_change({
                                        let tool = tool.clone();
                                        let tools = tools.clone();
                                        move |checked: bool| toggle_tool(tools, tool.id, checked)
                                    })
                                    .child(tool_icon_of(tool.id))
                                    .child(tool.label)
                            })),
                    ),
            )
    }
}

#[derive(Clone, Copy)]
struct Tray {
    draft: Signal<String>,
    files: Signal<Vec<TrayFile>>,
    tools: Signal<Vec<ToolId>>,
    outcome: Signal<Outcome>,
    listening_since: Signal<Option<f64>>,
    words_left: Signal<usize>,
    round: Signal<usize>,
    store: CopyValue<RunStore>,
    timeouts: Timeouts,
    draft_before_listening: CopyValue<String>,
    last_prompt: CopyValue<Option<SentPrompt>>,
    file_counter: CopyValue<u64>,
    is_demonstrated: CopyValue<bool>,
    autosize: Autosize,
    picker: FileDrop,
}

fn new_store() -> CopyValue<RunStore> {
    let store = create_run_store(answered_run());
    CopyValue::new(store)
}

#[track_caller]
fn use_tray(window: &mut Window, cx: &mut App) -> Tray {
    let draft = use_signal(window, cx, String::new);
    let current_draft = draft();
    let autosize = use_autosize(window, cx, &current_draft, MAX_FIELD_HEIGHT);
    Tray {
        draft,
        files: use_signal(window, cx, seed_files),
        tools: use_signal(window, cx, || vec![ToolId::Docs]),
        outcome: use_signal(window, cx, || Outcome::Answers),
        listening_since: use_signal(window, cx, || None),
        words_left: use_signal(window, cx, || 0),
        round: use_signal(window, cx, || 0),
        store: use_hook(window, cx, new_store),
        timeouts: use_timeouts(window, cx),
        draft_before_listening: use_hook(window, cx, || CopyValue::new(String::new())),
        last_prompt: use_hook(window, cx, || CopyValue::new(None)),
        file_counter: use_hook(window, cx, || CopyValue::new(0)),
        is_demonstrated: use_hook(window, cx, || CopyValue::new(false)),
        autosize,
        picker: use_window_file_drop(window, cx, true),
    }
}

impl Tray {
    fn run_store(self) -> RunStore {
        self.store.peek().clone()
    }

    fn dispatch(self, event: RunEvent) {
        let store = self.run_store();
        store.dispatch(event);
    }

    fn snapshot(self) -> RunSnapshot {
        let store = self.run_store();
        store.snapshot()
    }

    fn is_listening(self) -> bool {
        self.listening_since.peek().is_some()
    }

    fn is_answering(self) -> bool {
        let run = self.snapshot();
        is_working(&run)
    }

    fn caret_to_end(self) {
        page::caret_at_end_on(&self.autosize.selector());
    }

    fn fold(self) {
        self.dispatch(RunEvent::Reset(idle_run()));
    }

    fn start_answer(self, steps: Vec<PlanStep>, should_fail: bool) {
        self.timeouts.clear_all();
        self.dispatch(RunEvent::Reset(idle_run()));
        let timeline = timeline_of(&steps, should_fail);
        self.dispatch(RunEvent::PlanSet(steps));
        self.dispatch(RunEvent::RunStarted { title: None });
        for timed in timeline.events {
            let event = timed.event;
            self.timeouts
                .schedule(move || self.dispatch(event), timed.at);
        }
        if should_fail {
            return;
        }
        let is_demonstrated = *self.is_demonstrated.peek();
        if is_demonstrated {
            return;
        }
        let fold_at = timeline.ends_at + ANSWERED_HOLD_MS;
        self.timeouts.schedule(move || self.fold(), fold_at);
    }

    fn end_listening(self) {
        self.timeouts.clear_all();
        self.listening_since.set(None);
        self.words_left.set(0);
    }

    fn start_listening(self) {
        self.timeouts.clear_all();
        let draft = self.draft;
        let words_left = self.words_left;
        let before = draft.peek().clone();
        self.draft_before_listening.set(before);
        self.listening_since.set(Some(now_ms()));
        let words = words_of(DICTATION);
        words_left.set(words.len());
        for (index, word) in words.into_iter().enumerate() {
            let word_delay = index as u64 * WORD_GAP_MS;
            let delay = FIRST_WORD_MS + word_delay;
            let land = {
                let draft = draft.clone();
                let words_left = words_left.clone();
                move || {
                    let current = draft.peek().clone();
                    let next = append_word(&current, &word);
                    draft.set(next);
                    let left = *words_left.peek();
                    words_left.set(left.saturating_sub(1));
                }
            };
            self.timeouts.schedule(land, delay);
        }
    }

    fn stop_listening(self) {
        self.end_listening();
        self.caret_to_end();
    }

    fn cancel_listening(self) {
        self.end_listening();
        let before = self.draft_before_listening.peek().clone();
        self.draft.set(before);
        self.caret_to_end();
    }

    fn send(self) {
        let draft = self.draft.peek().clone();
        if !has_text_of(&draft) {
            return;
        }
        if self.is_answering() {
            return;
        }
        if self.is_listening() {
            self.end_listening();
        }
        let file_count = self.files.peek().len();
        let tools = self.tools.peek().clone();
        let steps = plan_of(file_count, &tools);
        let should_fail = *self.outcome.peek() == Outcome::Fails;
        let sent = SentPrompt {
            text: draft,
            steps: steps.clone(),
        };
        self.last_prompt.set(Some(sent));
        self.draft.set(String::new());
        self.start_answer(steps, should_fail);
    }

    fn stop(self) {
        if !self.is_answering() {
            return;
        }
        self.timeouts.clear_all();
        let run = self.snapshot();
        if let Some(step) = running_step_of(&run) {
            let skipped = step_event(&step.id, status_patch(StepStatus::Skipped));
            self.dispatch(skipped);
        }
        self.dispatch(RunEvent::RunFinished(RunOutcome::Cancelled));
        let sent = self.last_prompt.peek().clone();
        let text = sent_text_of(sent);
        self.draft.set(text);
        self.caret_to_end();
        self.timeouts.schedule(move || self.fold(), STOPPED_HOLD_MS);
    }

    fn retry(self) {
        let sent = self.last_prompt.peek().clone();
        let Some(sent) = sent else {
            return;
        };
        self.start_answer(sent.steps, false);
    }

    fn press_key(self, mode: TrayKeyMode) {
        if mode == TrayKeyMode::Mic {
            self.start_listening();
            return;
        }
        if mode == TrayKeyMode::StopListening {
            self.stop_listening();
            return;
        }
        if mode == TrayKeyMode::Stop {
            self.stop();
            return;
        }
        self.send();
    }

    fn handle_field_keys(self, event: &KeyDownEvent) {
        if !is_send_key(event) {
            return;
        }
        prevent_default();
        self.send();
    }

    fn handle_escape(self, event: &KeyDownEvent) {
        if html::key_of(&event) != WebKey::Escape {
            return;
        }
        if self.is_listening() {
            prevent_default();
            self.cancel_listening();
            return;
        }
        if self.is_answering() {
            prevent_default();
            self.stop();
            return;
        }
        let is_failed = self.snapshot().status == RunStatus::Failed;
        if is_failed {
            prevent_default();
            self.fold();
        }
    }

    fn open_picker(self) {
        self.picker.open_picker();
    }

    fn add_files(self, picked: Vec<FileData>) {
        let mut added = Vec::new();
        for file in picked.iter() {
            let number = *self.file_counter.peek() + 1;
            self.file_counter.set(number);
            let id = format!("file-{number}");
            added.push(TrayFile {
                id,
                name: file.name(),
            });
        }
        self.files.with_mut(|current| current.extend(added));
    }

    fn remove_file(self, id: &str) {
        self.files
            .with_mut(|current| current.retain(|file| file.id != id));
    }

    fn change_outcome(self, value: &str) {
        if let Some(next) = outcome_of_key(value) {
            self.outcome.set(next);
        }
    }

    fn reset_demo(self) {
        self.timeouts.clear_all();
        self.dispatch(RunEvent::Reset(answered_run()));
        self.draft.set(String::new());
        self.outcome.set(Outcome::Answers);
        let round = *self.round.peek();
        self.round.set(round + 1);
    }
}

fn demo_steps(tray: Tray, press: Callback<PressKey>) -> Vec<AutoplayStep> {
    let round = (tray.round)();
    let file_count = tray.files.read().len();
    let tools = (tray.tools)();
    let prompt_index = round % DEMO_PROMPTS.len();
    let demo_prompt = DEMO_PROMPTS[prompt_index];
    let demo_plan = plan_of(file_count, &tools);
    let answer_ms = timeline_of(&demo_plan, false).ends_at;
    let failure_ms = timeline_of(&demo_plan, true).ends_at;
    let answer_hold = (answer_ms + 400) as f64;
    let failure_hold = (failure_ms + 1100) as f64;
    let is_failing_round = round % FAILING_ROUND == FAILING_ROUND - 1;
    let lead = PRESS_LEAD_MS as f64;
    let draft = tray.draft;
    let outcome = tray.outcome;
    let typing_options = TypingOptions {
        start_after: 800.0,
        character_ms: 34.0,
    };
    let typing = typing_steps(
        demo_prompt,
        move |typed: String| draft.set(typed),
        typing_options,
    );
    let passing = vec![
        AutoplayStep::new(560.0, {
            let press = press.clone();
            move || press.call(PressKey::Key)
        }),
        AutoplayStep::new(lead, {
            let tray = tray.clone();
            move || tray.press_key(TrayKeyMode::Send)
        }),
        AutoplayStep::new(answer_hold, hold),
    ];
    let failing = vec![
        AutoplayStep::new(450.0, {
            let outcome = outcome.clone();
            move || outcome.set(Outcome::Fails)
        }),
        AutoplayStep::new(600.0, {
            let press = press.clone();
            move || press.call(PressKey::Key)
        }),
        AutoplayStep::new(lead, {
            let tray = tray.clone();
            move || tray.press_key(TrayKeyMode::Send)
        }),
        AutoplayStep::new(failure_hold, move || outcome.set(Outcome::Answers)),
        AutoplayStep::new(700.0, move || press.call(PressKey::Retry)),
        AutoplayStep::new(lead, {
            let tray = tray.clone();
            move || tray.retry()
        }),
        AutoplayStep::new(answer_hold, hold),
    ];
    let mut ending = passing;
    if is_failing_round {
        ending = failing;
    }
    let mut steps = vec![AutoplayStep::new(1600.0, move || tray.fold())];
    steps.extend(typing);
    steps.extend(ending);
    steps
}

pub struct Prompt01 {
    key: Key,
}

component!(Prompt01);
ndekoui_gpui::default_new!(Prompt01);

#[allow(dead_code)]
impl Prompt01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tray = use_tray(window, cx);
        let (pressed, press) = use_press::<PressKey>(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            demo_steps(tray, press),
            AutoplayOptions::new().loop_after(2200.0).on_reset({
                let tray = tray.clone();
                move || tray.reset_demo()
            }),
        );
        let kept = use_kept_height(window, cx);
        let is_autoplaying = autoplay.is_autoplaying();
        let is_demonstrated = tray.is_demonstrated;
        is_demonstrated.set(is_autoplaying);
        let run = use_run_snapshot(window, cx, tray.run_store());
        let draft = (tray.draft)();
        let listening_since = (tray.listening_since)();
        let is_listening = listening_since.is_some();
        let is_answering = is_working(&run);
        let has_text = has_text_of(&draft);
        let key_mode = tray_key_mode_of(is_listening, is_answering, has_text);
        let is_speaking = (tray.words_left)() > 0;
        let listening_intensity = level_intensity_of(is_speaking);
        let line = tray_line_of(&run, listening_since);
        let announcement = announcement_of(line.as_ref());
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        let pressed_key = pressed();
        let is_key_pressed = pressed_key == Some(PressKey::Key);
        let is_retry_pressed = pressed_key == Some(PressKey::Retry);
        let files = (tray.files)();
        let outcome_value = outcome_key_of((tray.outcome)());
        let attach_look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        let autosize = tray.autosize;
        let draft_signal = tray.draft;
        html::tag()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(26.0))
                    .flex_col()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .on_key_down({
                let tray = tray.clone();
                move |event: KeyDownEvent| tray.handle_escape(&event)
            })
            .child(
                ClockGate::new()
                    .is_active(autoplay.is_in_view())
                    .child(
                        StatusTray::new(run)
                            .when_some(listening_since, |parent, listening_since| {
                                parent.listening_since(listening_since)
                            })
                            .listening_intensity(listening_intensity)
                            .on_retry({
                                let tray = tray.clone();
                                move |_| tray.retry()
                            })
                            .is_retry_pressed(is_retry_pressed)
                            .is_demonstrated(is_autoplaying)
                            .child(
                                div()
                                    .look(card_look())
                                    .child(FileChips::new(files).on_remove({
                                        let tray = tray.clone();
                                        move |id: String| tray.remove_file(&id)
                                    }))
                                    .child(
                                        html::textarea()
                                            .look(cn([control_recipe(), field_look()]))
                                            .value(draft)
                                            .on_input(move |event: FormEvent| {
                                                draft_signal.set(event.value())
                                            })
                                            .rows(1)
                                            .readonly(is_listening)
                                            .aria_label("Prompt")
                                            .placeholder("Ask about this project")
                                            .data(autosize.data_name(), true)
                                            .grows_to(autosize.grows_to())
                                            .on_key_down({
                                                let tray = tray.clone();
                                                move |event: KeyDownEvent| {
                                                    tray.handle_field_keys(&event)
                                                }
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .px_0p5()
                                                    .pb_0p5(),
                                            )
                                            .child(
                                                FileInput::new(tray.picker)
                                                    .multiple(true)
                                                    .on_change(move |picked| {
                                                        tray.add_files(picked)
                                                    }),
                                            )
                                            .child(
                                                Tooltip::new()
                                                    .child(
                                                        TooltipTrigger::new()
                                                            .look(attach_look)
                                                            .button_disabled(is_answering)
                                                            .on_click({
                                                                let tray = tray.clone();
                                                                move |_| tray.open_picker()
                                                            })
                                                            .aria_label("Attach files")
                                                            .child(PaperclipIcon::new()),
                                                    )
                                                    .child(
                                                        TooltipContent::new().child("Attach files"),
                                                    ),
                                            )
                                            .child(
                                                ToolsMenu::new(tray.tools).disabled(is_answering),
                                            )
                                            .child(div().look(Look::new().flex_1()))
                                            .child(
                                                TrayKey::new(key_mode)
                                                    .on_press({
                                                        let tray = tray.clone();
                                                        move |mode: TrayKeyMode| {
                                                            tray.press_key(mode)
                                                        }
                                                    })
                                                    .is_pressed(is_key_pressed),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .px_1(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Next answer"),
                            )
                            .child(
                                Segments::new()
                                    .look(Look::new().w(rems(9.0)))
                                    .value(outcome_value)
                                    .segments(outcome_segments())
                                    .on_value_change(move |value: String| {
                                        tray.change_outcome(&value)
                                    })
                                    .label("Next answer"),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

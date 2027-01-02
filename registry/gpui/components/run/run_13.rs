use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, RefreshCwIcon, TerminalIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, INSTANT, row_presence_of};
use crate::components::lib::run_session::resting_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::pricing_page::PricingPage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreviewView {
    Desktop,
    Mobile,
}

impl PreviewView {
    const fn name(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Mobile => "mobile",
        }
    }

    fn frame_size(self) -> Look {
        match self {
            Self::Desktop => Look::new().w_full().rounded(theme().radius_lg),
            Self::Mobile => Look::new().w(rems(17.5)).rounded(rems(1.25)),
        }
    }
}

fn view_named(name: &str) -> PreviewView {
    if name == "mobile" {
        return PreviewView::Mobile;
    }
    PreviewView::Desktop
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConsoleTone {
    Info,
    Hot,
}

impl ConsoleTone {
    fn look(self) -> Look {
        match self {
            Self::Info => Look::new().text_color(theme().muted_foreground),
            Self::Hot => Look::new().text_color(theme().primary_ink),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct ConsoleLine {
    id: usize,
    tone: ConsoleTone,
    text: String,
}

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const PROGRESS_START: Target = Target {
    css: &[("opacity", "1"), ("transform", "scaleX(0.04)")],
    ..Target::NONE
};

const PROGRESS_RUNNING: Target = Target {
    css: &[("opacity", "1"), ("transform", "scaleX(0.88)")],
    ..Target::NONE
};

const PROGRESS_DONE: Target = Target {
    css: &[("opacity", "0"), ("transform", "scaleX(1)")],
    ..Target::NONE
};

const PROGRESS_MOTION: PresenceMotion = PresenceMotion {
    initial: PROGRESS_START,
    animate: PROGRESS_RUNNING,
    exit: PROGRESS_DONE,
    transition: Transition::tween(0.9, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::tween(0.25, EASE_OUT),
    exit_delay: 0.0,
};

const STILL_PROGRESS_MOTION: PresenceMotion = PresenceMotion {
    transition: INSTANT,
    ..PROGRESS_MOTION
};

fn reload_line_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .z(10)
        .h_0p5()
        .origin(0.0, 0.5)
}

fn frame_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .bg(theme().background)
        .container()
        .h_full()
        .max_w_full()
        .overflow_hidden()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.06)).blur_radius(px(2.0))])
        .transition(Moves::SIZE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn console_toggle_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_1()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .ml_auto()
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

const ADDRESS: &str = "localhost:3000/pricing";

const RELOAD_MS: f64 = 900.0;

const MAX_LINES: usize = 4;

const EDIT_FILES: [&str; 2] = ["src/pricing/plan-card.tsx", "src/pricing/cta.tsx"];

const LOOP_AFTER_MS: f64 = 3000.0;

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("desktop", "Desktop"),
        Segment::new("mobile", "Mobile"),
    ]
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn spin_of(is_reloading: bool) -> Look {
    if is_reloading {
        return Look::new().animate(Animation::Spin);
    }
    Look::new()
}

fn frame_label_of(view: PreviewView) -> &'static str {
    if view == PreviewView::Mobile {
        return "Preview of the page at phone width";
    }
    "Preview of the page at desktop width"
}

fn progress_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL_PROGRESS_MOTION;
    }
    PROGRESS_MOTION
}

struct ReloadLine {
    key: Key,
    is_reloading: bool,
}

component!(ReloadLine);

impl ReloadLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_reloading: false,
        }
    }

    pub fn is_reloading(mut self, is_reloading: bool) -> Self {
        self.is_reloading = is_reloading;
        self
    }
}

impl RenderOnce for ReloadLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_reloading, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = progress_motion_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_reloading, motion);
        if presence.is_mounted() {
            div()
                .look(cn([reload_line_look(), presence.look()]))
                .data("aria-hidden", true)
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

struct ConsoleLines {
    key: Key,
    lines: Vec<ConsoleLine>,
}

component!(ConsoleLines);

impl ConsoleLines {
    #[track_caller]
    pub fn new(lines: Vec<ConsoleLine>) -> Self {
        Self {
            key: Key::here(),
            lines,
        }
    }
}

impl RenderOnce for ConsoleLines {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { lines, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let list = use_presence_list(
            window,
            cx,
            &lines,
            |line: &ConsoleLine| line.id,
            PresenceMode::Sync,
        );
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_col()
                    .rounded(theme().radius_lg)
                    .px_3()
                    .py_1p5()
                    .font_family(MONO)
                    .text_xs()
                    .line_height(rems(1.25))
                    .dark(|look| look.bg(theme().foreground.opacity(0.06))),
            )
            .role(Role::List)
            .aria_label("Preview console")
            .children(
                list.rows()
                    .into_iter()
                    .map(|row| ConsoleRow::new(row.item, row.presence, motion).key(row.key)),
            )
    }
}

struct ConsoleRow {
    key: Key,
    line: ConsoleLine,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(ConsoleRow);

impl ConsoleRow {
    #[track_caller]
    pub fn new(line: ConsoleLine, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            line,
            presence,
            motion,
        }
    }
}

impl RenderOnce for ConsoleRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            line,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let text_look = cn([Look::new().block().truncate(), line.tone.look()]);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(div().look(text_look).child(format!("[dev] {}", line.text)))
            .carried(presence)
    }
}

struct SandboxPreview {
    key: Key,
    view: PreviewView,
    on_view_change: EventHandler<PreviewView>,
    is_reloading: bool,
    on_reload: EventHandler<()>,
    is_console_open: bool,
    on_console_open_change: EventHandler<bool>,
    lines: Vec<ConsoleLine>,
    is_reload_pressed: bool,
    is_console_pressed: bool,
    children: Vec<AnyElement>,
}

component!(SandboxPreview);

impl SandboxPreview {
    #[track_caller]
    pub fn new(view: PreviewView, lines: Vec<ConsoleLine>) -> Self {
        Self {
            key: Key::here(),
            view,
            on_view_change: Callback::new(|_| {}),
            is_reloading: false,
            on_reload: Callback::new(|_| {}),
            is_console_open: false,
            on_console_open_change: Callback::new(|_| {}),
            lines,
            is_reload_pressed: false,
            is_console_pressed: false,
            children: Vec::new(),
        }
    }

    pub fn on_view_change(mut self, on_view_change: impl Fn(PreviewView) + 'static) -> Self {
        self.on_view_change = Callback::new(on_view_change);
        self
    }

    pub fn is_reloading(mut self, is_reloading: bool) -> Self {
        self.is_reloading = is_reloading;
        self
    }

    pub fn on_reload(mut self, on_reload: impl Fn(()) + 'static) -> Self {
        self.on_reload = Callback::new(on_reload);
        self
    }

    pub fn is_console_open(mut self, is_console_open: bool) -> Self {
        self.is_console_open = is_console_open;
        self
    }

    pub fn on_console_open_change(
        mut self,
        on_console_open_change: impl Fn(bool) + 'static,
    ) -> Self {
        self.on_console_open_change = Callback::new(on_console_open_change);
        self
    }

    pub fn is_reload_pressed(mut self, is_reload_pressed: bool) -> Self {
        self.is_reload_pressed = is_reload_pressed;
        self
    }

    pub fn is_console_pressed(mut self, is_console_pressed: bool) -> Self {
        self.is_console_pressed = is_console_pressed;
        self
    }
}

impl ParentElement for SandboxPreview {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SandboxPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            view,
            on_view_change,
            is_reloading,
            on_reload,
            is_console_open,
            on_console_open_change,
            lines,
            is_reload_pressed,
            is_console_pressed,
            children,
            ..
        } = self;

        let console_id = use_id(window, cx);
        let line_count = lines.len();
        let reload_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_reload_pressed),
        ]);
        let own_frame_look = cn([frame_look(), view.frame_size()]);
        let toggle_look = cn([console_toggle_look(), pressed_quiet_of(is_console_pressed)]);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_console_open)]);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .container()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label("Sandbox preview")
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Button::new()
                            .look(reload_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Reload the preview")
                            .on_click(move |_: ClickEvent| on_reload.call(()))
                            .child(RefreshCwIcon::new().look(spin_of(is_reloading))),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.05))
                                    .flex()
                                    .h_7()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(10.0))
                                    .items_center()
                                    .gap_2()
                                    .rounded(theme().radius_md)
                                    .px_2p5()
                                    .dark(|look| look.bg(theme().foreground.opacity(0.07))),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().success)
                                            .size_1p5()
                                            .flex_shrink_0()
                                            .rounded_full(),
                                    )
                                    .data("aria-hidden", true),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .truncate()
                                            .font_family(MONO)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(ADDRESS),
                            ),
                    )
                    .child(
                        Segments::new()
                            .value(view.name())
                            .segments(segments())
                            .on_value_change(move |name: String| {
                                on_view_change.call(view_named(&name))
                            })
                            .label("Preview width"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .relative()
                            .flex()
                            .h(rems(19.0))
                            .justify_center()
                            .overflow_hidden()
                            .rounded(theme().radius_lg)
                            .p_3()
                            .dark(|look| look.bg(theme().foreground.opacity(0.06))),
                    )
                    .child(ReloadLine::new().is_reloading(is_reloading))
                    .child(
                        div()
                            .look(own_frame_look)
                            .role(Role::Image)
                            .aria_label(frame_label_of(view))
                            .children(children),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        html::button()
                            .look(toggle_look)
                            .aria_expanded(is_console_open)
                            .on_click({
                                let is_console_open = is_console_open.clone();
                                move |_| on_console_open_change.call(!is_console_open)
                            })
                            .child(TerminalIcon::new().look(Look::new().size_3p5()))
                            .child("Console")
                            .child(
                                Badge::new()
                                    .look(Look::new().tabular())
                                    .variant(BadgeVariant::Secondary)
                                    .child(line_count.to_string()),
                            )
                            .child(ChevronDownIcon::new().look(own_chevron_look)),
                    )
                    .child(
                        Fold::new()
                            .open(is_console_open)
                            .id(console_id.clone())
                            .child(ConsoleLines::new(lines)),
                    ),
            )
    }
}

#[derive(Clone, Debug, PartialEq)]
struct SandboxState {
    view: PreviewView,
    is_console_open: bool,
    is_reloading: bool,
    edit_count: usize,
    lines: Vec<ConsoleLine>,
    next_line_id: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SandboxAction {
    Edit,
    Reload,
    Reloaded,
    View(PreviewView),
    Console(bool),
    Hold,
}

fn info_line(id: usize, text: &str) -> ConsoleLine {
    ConsoleLine {
        id,
        tone: ConsoleTone::Info,
        text: text.to_string(),
    }
}

fn initial() -> SandboxState {
    SandboxState {
        view: PreviewView::Desktop,
        is_console_open: false,
        is_reloading: false,
        edit_count: 0,
        lines: vec![
            info_line(1, "ready on http://localhost:3000"),
            info_line(2, "compiled /pricing in 412 ms"),
        ],
        next_line_id: 3,
    }
}

fn with_line(state: &SandboxState, tone: ConsoleTone, text: String) -> SandboxState {
    let line = ConsoleLine {
        id: state.next_line_id,
        tone,
        text,
    };
    let mut lines = state.lines.clone();
    lines.push(line);
    let overflow = lines.len().saturating_sub(MAX_LINES);
    lines.drain(..overflow);
    SandboxState {
        lines,
        next_line_id: state.next_line_id + 1,
        ..state.clone()
    }
}

fn edited(state: &SandboxState) -> SandboxState {
    let file = EDIT_FILES.get(state.edit_count);
    let Some(file) = file else {
        return state.clone();
    };
    let text = format!("hot update: {file}");
    let next = with_line(state, ConsoleTone::Hot, text);
    SandboxState {
        edit_count: state.edit_count + 1,
        ..next
    }
}

fn reloaded(state: &SandboxState) -> SandboxState {
    if !state.is_reloading {
        return state.clone();
    }
    let text = "page reloaded in 380 ms".to_string();
    let next = with_line(state, ConsoleTone::Info, text);
    SandboxState {
        is_reloading: false,
        ..next
    }
}

fn reducer(state: &SandboxState, action: &SandboxAction) -> SandboxState {
    match action {
        SandboxAction::Edit => edited(state),
        SandboxAction::Reload => SandboxState {
            is_reloading: true,
            ..state.clone()
        },
        SandboxAction::Reloaded => reloaded(state),
        SandboxAction::View(view) => SandboxState {
            view: *view,
            ..state.clone()
        },
        SandboxAction::Console(is_open) => SandboxState {
            is_console_open: *is_open,
            ..state.clone()
        },
        SandboxAction::Hold => state.clone(),
    }
}

fn script() -> Vec<SessionStep<SandboxState, SandboxAction>> {
    vec![
        SessionStep::new(1800.0, SandboxAction::Edit),
        SessionStep::new(1700.0, SandboxAction::Reload)
            .by(StepBy::Demo)
            .press("reload"),
        SessionStep::new(RELOAD_MS, SandboxAction::Reloaded),
        SessionStep::new(1400.0, SandboxAction::View(PreviewView::Mobile)).by(StepBy::Demo),
        SessionStep::new(1500.0, SandboxAction::Console(true))
            .by(StepBy::Demo)
            .press("console"),
        SessionStep::new(1500.0, SandboxAction::Edit),
        SessionStep::new(4500.0, SandboxAction::Hold),
    ]
}

fn session_config() -> SessionConfig<SandboxState, SandboxAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, |state, action, _| {
        reducer(state, action)
    });
    SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS)
}

fn announcement_of(state: &SandboxState) -> String {
    let last = state.lines.last();
    let Some(last) = last else {
        return String::new();
    };
    last.text.clone()
}

pub struct Run13 {
    key: Key,
}

component!(Run13);
ndekoui_gpui::default_new!(Run13);

#[allow(dead_code)]
impl Run13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timeouts = use_timeouts(window, cx);
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_finished = session.is_finished();
        let can_replay = is_finished && !is_autoplaying;
        let announcement = announcement_of(&state);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let pressed = session.pressed();
        let is_reload_pressed = pressed == Some("reload");
        let is_console_pressed = pressed == Some("console");
        let reload = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                session.act(SandboxAction::Reload);
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(SandboxAction::Reloaded)
                    },
                    RELOAD_MS as u64,
                );
            }
        };
        let replay = {
            let session = session.clone();
            move |_: ()| {
                timeouts.clear_all();
                session.restart();
            }
        };
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(30.0))
                    .w_full()
                    .max_w(rems(40.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    SandboxPreview::new(state.view, state.lines)
                        .on_view_change({
                            let session = session.clone();
                            move |view: PreviewView| session.act(SandboxAction::View(view))
                        })
                        .is_reloading(state.is_reloading)
                        .on_reload(reload)
                        .is_console_open(state.is_console_open)
                        .on_console_open_change({
                            let session = session.clone();
                            move |is_open: bool| session.act(SandboxAction::Console(is_open))
                        })
                        .is_reload_pressed(is_reload_pressed)
                        .is_console_pressed(is_console_pressed)
                        .child(
                            html::tag()
                                .look(Look::new().h_full())
                                .inert(true)
                                .child(PricingPage::new().edit_count(state.edit_count)),
                        ),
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

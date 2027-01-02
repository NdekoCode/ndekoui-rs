use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::agent_run::{
    CallStatus, RunAgent, RunSnapshot, Timespan, ToolCall, elapsed_of, format_duration,
    series_color_of,
};
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::words::count_of;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::MeshTileSize;

use super::agent_parts::AgentTile;
use super::data::{WINDOW_MS, tool_meta_of};
use super::model::{calls_of_agent, is_run_live, run_now_of};
use super::panel::Panel;

const THIRD_MS: f64 = WINDOW_MS / 3.0;

const TICKS: [f64; 3] = [0.0, THIRD_MS, THIRD_MS * 2.0];

const MIN_SHARE: f64 = 0.012;

const CLOCK_MS: u64 = 250;

const WAIT_HATCH: f64 = 70.0;

fn label_width_look() -> Look {
    Look::new()
        .w(rems(9.0))
        .at_container(px(672.0), |look| look.w(rems(11.0)))
}

fn call_bar_look() -> Look {
    Look::new()
        .absolute()
        .top_1p5()
        .h_4()
        .rounded(px(3.0))
        .transition(Moves::SIZE, 250, Curve::Linear)
}

fn span_bar_look() -> Look {
    Look::new()
        .absolute()
        .top_2p5()
        .h_2()
        .rounded(px(3.0))
        .transition(Moves::SIZE, 250, Curve::Linear)
}

fn playhead_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w_px()
        .transition(Moves::SIZE, 250, Curve::Linear)
}

fn call_row_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .items_center()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn bands_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_6()
        .right_0()
        .bottom_0()
        .flex()
        .left(rems(9.0))
        .at_container(px(672.0), |look| look.left(rems(11.0)))
}

fn playhead_frame_look() -> Look {
    Look::new()
        .container()
        .pointer_events_none()
        .absolute()
        .top_6()
        .right_0()
        .bottom_0()
        .left(rems(9.0))
        .at_container(px(672.0), |look| look.left(rems(11.0)))
}

fn is_live_call(call: &ToolCall) -> bool {
    let is_running = call.status == CallStatus::Running;
    let is_waiting = call.status == CallStatus::Waiting;
    is_running || is_waiting
}

fn start_of(run: &RunSnapshot) -> f64 {
    run.started_at.unwrap_or(0.0)
}

fn start_share_of(run: &RunSnapshot, at: f64) -> f64 {
    let since = at - start_of(run);
    let since_start = since.max(0.0);
    let share = since_start / WINDOW_MS;
    share.min(1.0)
}

fn ratio_of(start_share: f64, length_ms: f64) -> f64 {
    let max_share = 1.0 - start_share;
    if max_share <= 0.0 {
        return 0.0;
    }
    let share = length_ms / WINDOW_MS;
    let wanted = share.max(MIN_SHARE);
    let ratio = wanted / max_share;
    ratio.min(1.0)
}

fn geometry_of(start_share: f64, ratio: f64) -> Look {
    let max_share = 1.0 - start_share;
    let width = max_share * ratio;
    Look::new()
        .left(relative(start_share as f32))
        .w(relative(width as f32))
}

fn paint_of(color: Hsla, is_waiting: bool) -> Look {
    if is_waiting {
        return cn([
            Look::new().bg(transparent_black()),
            Look::new().hatch(hatch_of(color, WAIT_HATCH)),
        ]);
    }
    Look::new().bg(color)
}

fn call_end_of(call: &ToolCall, call_start: f64, run_now: f64) -> f64 {
    if is_live_call(call) {
        return run_now;
    }
    call.ended_at.unwrap_or(call_start)
}

fn call_bar_style_of(run: &RunSnapshot, call: &ToolCall, run_now: f64, color: Hsla) -> Look {
    let call_start = call.started_at.unwrap_or_else(|| start_of(run));
    let start_share = start_share_of(run, call_start);
    let end_at = call_end_of(call, call_start, run_now);
    let bar_start = call.started_at.unwrap_or(0.0);
    let ratio = ratio_of(start_share, end_at - bar_start);
    let geometry = geometry_of(start_share, ratio);
    let is_waiting = call.status == CallStatus::Waiting;
    let paint = paint_of(color, is_waiting);
    cn([geometry, paint])
}

fn bar_look_of(status: CallStatus) -> Look {
    let is_failed = status == CallStatus::Failed;
    if is_failed {
        return cn([call_bar_look(), Look::new().opacity(0.4)]);
    }
    call_bar_look()
}

fn span_bar_style_of(run: &RunSnapshot, calls: &[&ToolCall], run_now: f64, color: Hsla) -> Look {
    let starts = calls
        .iter()
        .map(|call| call.started_at.unwrap_or_else(|| start_of(run)));
    let first = starts.fold(f64::INFINITY, f64::min);
    let ends = calls.iter().map(|call| call_end_of(call, first, run_now));
    let last = ends.fold(f64::NEG_INFINITY, f64::max);
    let start_share = start_share_of(run, first);
    let ratio = ratio_of(start_share, last - first);
    let geometry = geometry_of(start_share, ratio);
    cn([geometry, Look::new().bg(color.opacity(0.22))])
}

fn playhead_style_of(run: &RunSnapshot, now: f64) -> Look {
    let Some(started_at) = run.started_at else {
        return Look::new();
    };
    let run_now = run_now_of(run, now);
    let end = run.ended_at.unwrap_or(run_now);
    let since = end - started_at;
    let elapsed = since.max(0.0);
    let share = elapsed / WINDOW_MS;
    let capped = share.min(1.0);
    Look::new().left(relative(capped as f32))
}

fn tick_label_of(index: usize, tick: f64) -> String {
    if index == 0 {
        return "0s".to_string();
    }
    let seconds = tick / 1000.0;
    format!("{seconds}s")
}

fn tick_style_of(tick: f64) -> Look {
    let left = tick * 100.0 / WINDOW_MS;
    Look::new().left(relative(left as f32 / 100.0))
}

fn band_tone_of(index: usize) -> Look {
    if index.is_multiple_of(2) {
        return Look::new().bg(theme().foreground.opacity(0.03));
    }
    Look::new()
}

fn dim_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.4);
    }
    Look::new()
}

fn is_dimmed_by(focus: Option<&str>, id: &str) -> bool {
    let Some(focus) = focus else {
        return false;
    };
    focus != id
}

fn done_text_of(timespan: Timespan) -> String {
    let ended_at = timespan.ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(timespan, ended_at);
    format_duration(elapsed)
}

struct CallClock {
    key: Key,
    status: CallStatus,
    timespan: Timespan,
}

component!(CallClock);

impl CallClock {
    #[track_caller]
    pub fn new(status: CallStatus, timespan: Timespan) -> Self {
        Self {
            key: Key::here(),
            status,
            timespan,
        }
    }
}

impl RenderOnce for CallClock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            status, timespan, ..
        } = self;

        if status == CallStatus::Running {
            return LiveDuration::new()
                .look(Look::new().w_10().text_right())
                .item(timespan)
                .is_running(true)
                .into_any_element();
        }
        if status == CallStatus::Done {
            let text = done_text_of(timespan);
            return div()
                .look(Look::new().w_10().text_right().tabular())
                .child(text)
                .into_any_element();
        }
        div().look(Look::new().w_10()).into_any_element()
    }
}

struct CallBar {
    key: Key,
    run: RunSnapshot,
    call: ToolCall,
    color: Hsla,
}

component!(CallBar);

impl CallBar {
    #[track_caller]
    pub fn new(run: RunSnapshot, call: ToolCall) -> Self {
        Self {
            key: Key::here(),
            run,
            call,
            color: transparent_black(),
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for CallBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run, call, color, ..
        } = self;

        let is_live = is_live_call(&call);
        let now = use_now(window, cx, CLOCK_MS, is_live);
        let run_now = run_now_of(&run, now());
        let style = call_bar_style_of(&run, &call, run_now, color);
        let look = bar_look_of(call.status);
        div().look(cn([style, look]))
    }
}

struct SpanBar {
    key: Key,
    run: RunSnapshot,
    calls: Vec<ToolCall>,
    color: Hsla,
}

component!(SpanBar);

impl SpanBar {
    #[track_caller]
    pub fn new(run: RunSnapshot, calls: Vec<ToolCall>) -> Self {
        Self {
            key: Key::here(),
            run,
            calls,
            color: transparent_black(),
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for SpanBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run, calls, color, ..
        } = self;

        let has_live_call = calls.iter().any(is_live_call);
        let now = use_now(window, cx, CLOCK_MS, has_live_call);
        let run_now = run_now_of(&run, now());
        let called: Vec<&ToolCall> = calls.iter().collect();
        let style = span_bar_style_of(&run, &called, run_now, color);
        div().look(cn([style, span_bar_look()]))
    }
}

fn owned_calls_of(run: &RunSnapshot, id: &str) -> Vec<ToolCall> {
    let calls = calls_of_agent(run, id);
    let owned = calls.into_iter().cloned();
    owned.collect()
}

struct AgentRows {
    key: Key,
    run: RunSnapshot,
    agent: RunAgent,
    is_dimmed: bool,
}

component!(AgentRows);

impl AgentRows {
    #[track_caller]
    pub fn new(run: RunSnapshot, agent: RunAgent) -> Self {
        Self {
            key: Key::here(),
            run,
            agent,
            is_dimmed: false,
        }
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }
}

impl RenderOnce for AgentRows {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            agent,
            is_dimmed,
            ..
        } = self;

        let calls = owned_calls_of(&run, &agent.id);
        if calls.is_empty() {
            return Empty.into_any_element();
        }
        let color = series_color_of(agent.series);
        let look = cn([
            Look::new()
                .flex()
                .flex_col()
                .transition(Moves::OPACITY, 200, Curve::Default),
            dim_of(is_dimmed),
        ]);
        let head_look = cn([
            Look::new()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap_2()
                .pr_2(),
            label_width_look(),
        ]);
        let label_look = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap_2()
                .pl_6()
                .pr_2()
                .text_xs()
                .line_height(rems(1.0)),
            label_width_look(),
        ]);

        div()
            .look(look)
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center())
                    .child(
                        div()
                            .look(head_look)
                            .child(
                                AgentTile::new(agent.series)
                                    .name(agent.name.clone())
                                    .size(MeshTileSize::Sm),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(agent.name.clone()),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().h_7().min_w_0().flex_1())
                            .child(SpanBar::new(run.clone(), calls.clone()).color(color)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(calls.iter().map(|call| {
                        div()
                            .id(call.id.clone())
                            .look(call_row_look())
                            .child(
                                div()
                                    .look(label_look.clone())
                                    .child(
                                        html::sentence()
                                            .look(Look::new().min_w_0().flex_1().truncate())
                                            .child(call.label.clone())
                                            .child(div().look(Look::new().sr_only()).child(
                                                format!(", {}", tool_meta_of(&call.tool).name),
                                            )),
                                    )
                                    .child(CallClock::new(call.status, call.timespan())),
                            )
                            .child(
                                div()
                                    .look(Look::new().relative().h_7().min_w_0().flex_1())
                                    .child(CallBar::new(run.clone(), call.clone()).color(color)),
                            )
                    })),
            )
            .into_any_element()
    }
}

struct Playhead {
    key: Key,
    run: RunSnapshot,
}

component!(Playhead);

impl Playhead {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
        }
    }
}

impl RenderOnce for Playhead {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { run, .. } = self;

        let now = use_now(window, cx, CLOCK_MS, is_run_live(&run));
        if run.started_at.is_none() {
            return Empty.into_any_element();
        }
        let style = playhead_style_of(&run, now());
        div()
            .look(cn([style, playhead_look()]))
            .data("aria-hidden", true)
            .into_any_element()
    }
}

pub struct Waterfall {
    key: Key,
    run: RunSnapshot,
    focus_agent_id: Option<String>,
    look: Look,
}

component!(Waterfall);

#[allow(dead_code)]
impl Waterfall {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            focus_agent_id: None,
            look: Look::new(),
        }
    }

    pub fn focus_agent_id(mut self, focus_agent_id: Option<String>) -> Self {
        self.focus_agent_id = focus_agent_id;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Waterfall {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            focus_agent_id,
            look,
            ..
        } = self;

        let calls = count_of(run.calls.len(), "call", None);
        let is_empty = run.calls.is_empty();
        let end_seconds = WINDOW_MS / 1000.0;
        let label_look = cn([Look::new().flex_shrink_0(), label_width_look()]);
        let focus = focus_agent_id.as_deref();

        Panel::new()
            .look(look)
            .panel("waterfall")
            .title("Trace")
            .meta(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(calls)
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .mx_neg_1()
                            .overflow_x_scroll()
                            .px_1()
                            .pb_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().min_w(rems(32.0)))
                            .child(
                                div()
                                    .look(Look::new().flex().h_6().items_end())
                                    .child(div().look(label_look))
                                    .child(
                                        div()
                                            .look(Look::new().relative().h_full().min_w_0().flex_1())
                                            .children(
                                                TICKS
                                                    .iter()
                                                    .enumerate()
                                                    .map(|(index, tick)| {
                                                        div()
                                                            .id(tick.to_string())
                                                            .look(
                                                                cn([
                                                                    tick_style_of(*tick),
                                                                    Look::new()
                                                                        .text_color(theme().muted_foreground)
                                                                        .absolute()
                                                                        .bottom_0p5()
                                                                        .text_xs()
                                                                        .line_height(rems(1.0))
                                                                        .tabular(),
                                                                ]),
                                                            )
                                                            .child(tick_label_of(index, *tick))
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .absolute()
                                                            .right_0()
                                                            .bottom_0p5()
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .tabular(),
                                                    )
                                                    .child(format!("{end_seconds}s")),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(bands_look())
                                    .data("aria-hidden", true)
                                    .children(
                                        TICKS
                                            .iter()
                                            .enumerate()
                                            .map(|(index, tick)| {
                                                div()
                                                    .id(tick.to_string())
                                                    .look(
                                                        cn([Look::new().h_full().flex_1(), band_tone_of(index)]),
                                                    )
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(playhead_frame_look())
                                    .child(Playhead::new(run.clone())),
                            )
                            .child(
                                div()
                                    .look(Look::new().relative().flex().flex_col())
                                    .role(Role::List)
                                    .aria_label("Calls by agent")
                                    .children(
                                        run
                                            .agents
                                            .iter()
                                            .map(|agent| {
                                                AgentRows::new(run.clone(), agent.clone())
                                                    .key(agent.id.clone())
                                                    .is_dimmed(is_dimmed_by(focus, &agent.id))
                                            }),
                                    ),
                            )
                            .when(
                                is_empty,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .relative()
                                                        .py_6()
                                                        .text_center()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(
                                                    "No call yet. Each call shows here as a bar on the time axis.",
                                                ),
                                        )
                                },
                            ),
                    ),
            )
    }
}

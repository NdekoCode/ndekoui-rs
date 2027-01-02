use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::agent_run::{
    Timespan, elapsed_of, format_cost, format_duration, series_color_of,
};
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{RunStatus, agent_of};
use super::session::{Decision, Run};

const STATUS_ORDER: [RunStatus; 5] = [
    RunStatus::Queued,
    RunStatus::Running,
    RunStatus::Waiting,
    RunStatus::Done,
    RunStatus::Failed,
];

const SECOND_MS: u64 = 1000;

fn status_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "Queued",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_ORDER
        .iter()
        .map(|status| status_word_of(*status).to_string());
    words.collect()
}

fn dot_tone_of(status: RunStatus) -> Look {
    match status {
        RunStatus::Queued => Look::new().bg(theme().muted_foreground.opacity(0.45)),
        RunStatus::Running => Look::new().bg(theme().info),
        RunStatus::Waiting => Look::new().bg(theme().warning),
        RunStatus::Done => Look::new().bg(theme().success),
        RunStatus::Failed => Look::new().bg(theme().destructive),
    }
}

fn word_tone_of(status: RunStatus) -> Look {
    match status {
        RunStatus::Queued => Look::new().text_color(theme().muted_foreground),
        RunStatus::Running => Look::new().text_color(theme().foreground),
        RunStatus::Waiting => Look::new().text_color(theme().warning_foreground),
        RunStatus::Done => Look::new().text_color(theme().muted_foreground),
        RunStatus::Failed => Look::new().text_color(theme().destructive_ink),
    }
}

fn pulse_of(status: RunStatus) -> Look {
    if status == RunStatus::Running {
        return Look::new().animate(Animation::Pulse);
    }
    Look::new()
}

fn timespan_of(run: &Run) -> Timespan {
    Timespan {
        started_at: Some(run.started_at),
        ended_at: run.ended_at,
    }
}

fn trace_of(run: &Run) -> Option<String> {
    if run.status == RunStatus::Waiting {
        return None;
    }
    run.note.clone()
}

fn run_id_of(run: &Run) -> String {
    run.id.clone()
}

struct RunningClock {
    key: Key,
    run: Run,
}

component!(RunningClock);

impl RunningClock {
    #[track_caller]
    pub fn new(run: Run) -> Self {
        Self {
            key: Key::here(),
            run,
        }
    }
}

impl RenderOnce for RunningClock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { run, .. } = self;

        let now = use_now(window, cx, SECOND_MS, true);
        let timespan = timespan_of(&run);
        let elapsed = elapsed_of(timespan, now());
        let shown = format_duration(elapsed);
        div().look(Look::new().w(rems(3.5)).tabular()).child(shown)
    }
}

struct RunClock {
    key: Key,
    run: Run,
}

component!(RunClock);

impl RunClock {
    #[track_caller]
    pub fn new(run: Run) -> Self {
        Self {
            key: Key::here(),
            run,
        }
    }
}

impl RenderOnce for RunClock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { run, .. } = self;

        if run.status == RunStatus::Queued {
            return Empty.into_any_element();
        }
        if run.status == RunStatus::Running {
            return RunningClock::new(run).into_any_element();
        }
        let timespan = timespan_of(&run);
        let end = timespan.ended_at.or(timespan.started_at);
        let elapsed = elapsed_of(timespan, end.unwrap_or_default());
        let shown = format_duration(elapsed);
        div()
            .look(Look::new().tabular())
            .child(shown)
            .into_any_element()
    }
}

struct RunRow {
    key: Key,
    run: Run,
    is_allow_pressed: bool,
    on_decide: EventHandler<(String, Decision)>,
}

component!(RunRow);

impl RunRow {
    #[track_caller]
    pub fn new(run: Run) -> Self {
        Self {
            key: Key::here(),
            run,
            is_allow_pressed: false,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn is_allow_pressed(mut self, is_allow_pressed: bool) -> Self {
        self.is_allow_pressed = is_allow_pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn((String, Decision)) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for RunRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            is_allow_pressed,
            on_decide,
            ..
        } = self;

        let agent = agent_of(run.agent_id);
        let status = run.status;
        let is_waiting = status == RunStatus::Waiting;
        let has_cost = run.cost_usd > 0.0;
        let trace = trace_of(&run);
        let request = run.request.clone().unwrap_or_default();
        let word_look = cn([
            Look::new().flex().items_center().gap_1p5().transition(
                Moves::COLORS,
                200,
                Curve::Default,
            ),
            word_tone_of(status),
        ]);
        let dot_look = cn([
            Look::new()
                .size_1p5()
                .flex_shrink_0()
                .rounded_full()
                .transition(Moves::COLORS, 200, Curve::Default),
            dot_tone_of(status),
            pulse_of(status),
        ]);
        let trace_line = trace.map(|text| {
            div()
                .id(text.clone())
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0))
                        .transition(Moves::OPACITY, 300, Curve::Default)
                        .starting(|look| look.opacity(0.0)),
                )
                .child(text)
                .into_any_element()
        });
        let allow_id = run.id.clone();
        let deny_id = run.id.clone();
        html::tag()
            .look(Look::new().flex().items_start().gap_3().px_3().py_2p5())
            .data(format!("run={}", run.id), true)
            .tabindex(-1)
            .child(
                MeshTile::new()
                    .seed(agent.name)
                    .color(series_color_of(agent.series))
                    .size(MeshTileSize::Lg),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(run.title.clone()),
                            )
                            .when(has_cost, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex_shrink_0()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(format_cost(run.cost_usd)),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_2()
                                    .gap_y_0p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(div().child(agent.name))
                            .child(
                                div()
                                    .look(word_look)
                                    .child(div().look(dot_look).data("aria-hidden", true))
                                    .child(
                                        WordRoll::new()
                                            .text(status_word_of(status))
                                            .labels(status_words()),
                                    ),
                            )
                            .child(RunClock::new(run.clone())),
                    )
                    .when(is_waiting, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_2()
                                        .pt_1p5(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().foreground.opacity(0.85))
                                                .min_w_0()
                                                .flex_1()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(request.clone()),
                                )
                                .child(
                                    Button::new()
                                        .look(pressed_solid_of(is_allow_pressed))
                                        .r#type("button")
                                        .size(ButtonSize::Sm)
                                        .aria_label(format!("Allow: {request}"))
                                        .on_click({
                                            let on_decide = on_decide.clone();
                                            move |_| {
                                                on_decide
                                                    .call((allow_id.clone(), Decision::Approved))
                                            }
                                        })
                                        .child("Allow"),
                                )
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Outline)
                                        .aria_label(format!("Deny: {request}"))
                                        .on_click(move |_| {
                                            on_decide.call((deny_id.clone(), Decision::Denied))
                                        })
                                        .child("Deny"),
                                ),
                        )
                    })
                    .children(trace_line),
            )
    }
}

struct RunItem {
    key: Key,
    run: Run,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_allow_pressed: bool,
    on_decide: EventHandler<(String, Decision)>,
}

component!(RunItem);

impl RunItem {
    #[track_caller]
    pub fn new(run: Run, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            run,
            presence,
            motion,
            is_allow_pressed: false,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn is_allow_pressed(mut self, is_allow_pressed: bool) -> Self {
        self.is_allow_pressed = is_allow_pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn((String, Decision)) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for RunItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run,
            presence,
            motion,
            is_allow_pressed,
            on_decide,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                RunRow::new(run)
                    .is_allow_pressed(is_allow_pressed)
                    .on_decide(move |event| on_decide.call(event)),
            )
            .carried(presence)
    }
}

pub struct RecentRuns {
    key: Key,
    runs: Vec<Run>,
    pressed: Option<&'static str>,
    on_decide: EventHandler<(String, Decision)>,
}

component!(RecentRuns);

#[allow(dead_code)]
impl RecentRuns {
    #[track_caller]
    pub fn new(runs: Vec<Run>) -> Self {
        Self {
            key: Key::here(),
            runs,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn((String, Decision)) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for RecentRuns {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            runs,
            pressed,
            on_decide,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let is_allow_pressed = pressed == Some("allow");
        let list = use_presence_list(window, cx, &runs, run_id_of, PresenceMode::Sync);
        let rows = list.rows();
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().px_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Recent runs"),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative"),
                    ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .flex_col()
                            .rounded(theme().radius_xl)
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))])
                            .dark(|look| look.bg(theme().foreground.opacity(0.04))),
                    )
                    .role(Role::List)
                    .data("solid=runs", true)
                    .children(rows.into_iter().map(|row| {
                        RunItem::new(row.item, row.presence, motion)
                            .key(row.key.clone())
                            .is_allow_pressed(is_allow_pressed)
                            .on_decide({
                                let on_decide = on_decide.clone();
                                move |event| on_decide.call(event)
                            })
                    })),
            )
    }
}

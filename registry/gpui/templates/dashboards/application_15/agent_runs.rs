use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{AGENT, RUNS, RunId, RunStatus};
use super::session::{Decision, RunLive, Runs};

const STATUS_WORDS: [&str; 5] = ["Queued", "Running", "Waiting on you", "Done", "Failed"];

fn status_look() -> Look {
    Look::new()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn dot_look() -> Look {
    Look::new()
        .size_1p5()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn status_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "Queued",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
    }
}

fn dot_tone_of(status: RunStatus) -> Look {
    match status {
        RunStatus::Queued => Look::new().bg(theme().muted_foreground.opacity(0.45)),
        RunStatus::Running => Look::new().bg(theme().info),
        RunStatus::Waiting => Look::new().bg(theme().warning),
        RunStatus::Done => Look::new().bg(theme().success),
    }
}

fn word_tone_of(status: RunStatus) -> Look {
    match status {
        RunStatus::Queued => Look::new().text_color(theme().muted_foreground),
        RunStatus::Running => Look::new().text_color(theme().foreground),
        RunStatus::Waiting => Look::new().text_color(theme().warning_foreground),
        RunStatus::Done => Look::new().text_color(theme().muted_foreground),
    }
}

fn pulse_of(status: RunStatus) -> Look {
    if status == RunStatus::Running {
        return Look::new().animate(Animation::Pulse);
    }
    Look::new()
}

fn words_of(words: &[&str]) -> Vec<String> {
    let owned = words.iter().map(|word| word.to_string());
    owned.collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AgentStatus {
    WaitingOnYou,
    Working,
    Idle,
}

const AGENT_WORDS: [&str; 3] = ["Waiting on you", "Working", "Idle"];

fn agent_word_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::WaitingOnYou => "Waiting on you",
        AgentStatus::Working => "Working",
        AgentStatus::Idle => "Idle",
    }
}

fn has_run_in(runs: &Runs, status: RunStatus) -> bool {
    let mut seeds = RUNS.iter();
    seeds.any(|seed| {
        let live = runs.of(seed.id);
        live.status == status
    })
}

fn agent_status_of(runs: &Runs) -> AgentStatus {
    let is_waiting = has_run_in(runs, RunStatus::Waiting);
    if is_waiting {
        return AgentStatus::WaitingOnYou;
    }
    let is_running = has_run_in(runs, RunStatus::Running);
    if is_running {
        return AgentStatus::Working;
    }
    AgentStatus::Idle
}

fn agent_dot_of(status: AgentStatus) -> Look {
    match status {
        AgentStatus::WaitingOnYou => Look::new().bg(theme().warning),
        AgentStatus::Working => Look::new().bg(theme().info),
        AgentStatus::Idle => Look::new().bg(theme().success),
    }
}

fn agent_pulse_of(status: AgentStatus) -> Look {
    if status == AgentStatus::Working {
        return Look::new().animate(Animation::Pulse);
    }
    Look::new()
}

fn shown_note_of(live: RunLive) -> Option<&'static str> {
    let is_waiting = live.status == RunStatus::Waiting;
    let has_note = !live.note.is_empty();
    let shows_note = has_note && !is_waiting;
    if !shows_note {
        return None;
    }
    Some(live.note)
}

struct RunRow {
    key: Key,
    id: RunId,
    title: &'static str,
    request: Option<&'static str>,
    live: RunLive,
    is_allow_pressed: bool,
    on_decide: EventHandler<(RunId, Decision)>,
}

component!(RunRow);

impl RunRow {
    #[track_caller]
    pub fn new(id: RunId, live: RunLive) -> Self {
        Self {
            key: Key::here(),
            id,
            title: "",
            request: None,
            live,
            is_allow_pressed: false,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn request(mut self, request: Option<&'static str>) -> Self {
        self.request = request;
        self
    }

    pub fn is_allow_pressed(mut self, is_allow_pressed: bool) -> Self {
        self.is_allow_pressed = is_allow_pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn((RunId, Decision)) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for RunRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            request,
            live,
            is_allow_pressed,
            on_decide,
            ..
        } = self;

        let is_waiting = live.status == RunStatus::Waiting;
        let shown_note = shown_note_of(live);
        let request_text = request.unwrap_or_default();
        let own_status_look = cn([status_look(), word_tone_of(live.status)]);
        let own_dot_look = cn([dot_look(), dot_tone_of(live.status), pulse_of(live.status)]);
        let allow_look = pressed_solid_of(is_allow_pressed);
        html::tag()
            .look(Look::new().flex().flex_col().gap_0p5().px_2().py_2())
            .data(format!("run={}", id.value()), true)
            .tabindex(-1)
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
                            .child(title),
                    )
                    .child(
                        div()
                            .look(own_status_look)
                            .child(div().look(own_dot_look).data("aria-hidden", true))
                            .child(
                                WordRoll::new()
                                    .text(status_word_of(live.status))
                                    .labels(words_of(&STATUS_WORDS)),
                            ),
                    ),
            )
            .children(shown_note.into_iter().map(|note| {
                div()
                    .id(note)
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .transition(Moves::OPACITY, 300, Curve::Default)
                            .starting(|look| look.opacity(0.0)),
                    )
                    .child(note)
            }))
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
                                .child(request_text),
                        )
                        .child(
                            Button::new()
                                .look(allow_look)
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .aria_label(format!("Allow: {request_text}"))
                                .on_click({
                                    let id = id.clone();
                                    let on_decide = on_decide.clone();
                                    move |_| on_decide.call((id, Decision::Approved))
                                })
                                .child("Allow"),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .aria_label(format!("Deny: {request_text}"))
                                .on_click(move |_| on_decide.call((id, Decision::Denied)))
                                .child("Deny"),
                        ),
                )
            })
    }
}

pub struct AgentRuns {
    key: Key,
    runs: Runs,
    pressed: Option<&'static str>,
    on_decide: EventHandler<(RunId, Decision)>,
}

component!(AgentRuns);

#[allow(dead_code)]
impl AgentRuns {
    #[track_caller]
    pub fn new(runs: Runs) -> Self {
        Self {
            key: Key::here(),
            runs,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn((RunId, Decision)) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for AgentRuns {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            runs,
            pressed,
            on_decide,
            ..
        } = self;

        let status = agent_status_of(&runs);
        let agent_dot_look = cn([dot_look(), agent_dot_of(status), agent_pulse_of(status)]);
        let is_allow_pressed = pressed == Some("allow");
        html::tag()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .data("section=agent", true)
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        MeshTile::new()
                            .seed(AGENT.name)
                            .color(series_color_of(AGENT.series))
                            .size(MeshTileSize::Lg),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(AGENT.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(div().look(agent_dot_look).data("aria-hidden", true))
                                    .child(
                                        WordRoll::new()
                                            .text(agent_word_of(status))
                                            .labels(words_of(&AGENT_WORDS)),
                                    ),
                            ),
                    ),
            )
            .child(
                AnimatedSize::new().child(
                    div()
                        .look(Look::new().mx_neg_2().flex().flex_col())
                        .role(Role::List)
                        .aria_label("Recent runs")
                        .children(RUNS.iter().map(|seed| {
                            div().id(seed.title).child(
                                RunRow::new(seed.id, runs.of(seed.id))
                                    .title(seed.title)
                                    .request(seed.request)
                                    .is_allow_pressed(is_allow_pressed)
                                    .on_decide({
                                        let on_decide = on_decide.clone();
                                        move |event| on_decide.call(event)
                                    }),
                            )
                        })),
                ),
            )
    }
}

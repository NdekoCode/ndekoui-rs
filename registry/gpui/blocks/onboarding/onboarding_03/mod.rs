pub mod data;
pub mod first_run;
pub mod invites;
pub mod phase_forms;
pub mod phase_row;
pub mod run;
pub mod session;
pub mod use_run_clock;

use gpui::{Empty, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::Button;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{
    ModelId, PHASES, PhaseId, ToolId, WORKSPACE_NAME, index_of_phase, model_of, tool_of,
};
use self::first_run::FirstRun;
use self::phase_forms::{AgentStep, TeamStep, ToolsStep};
use self::phase_row::{PhaseRow, PhaseStatus};
use self::run::{Run, is_run_done};
use self::session::{
    CONNECT_MS, LOOP_AFTER_MS, TOTAL, TextField, WorkspaceAction, WorkspaceState,
    connected_tools_of, initial, reducer, resting, script,
};
use self::use_run_clock::use_run_clock;

const LAST_INDEX: usize = PHASES.len() - 1;

fn phase_status_of(index: usize, current_index: usize) -> PhaseStatus {
    if index < current_index {
        return PhaseStatus::Done;
    }
    if index == current_index {
        return PhaseStatus::Current;
    }
    PhaseStatus::Upcoming
}

fn has_run_ended(run: &Option<Run>) -> bool {
    let Some(run) = run else {
        return false;
    };
    is_run_done(run)
}

fn marker_of(status: PhaseStatus, is_over: bool) -> PhaseStatus {
    if is_over {
        return PhaseStatus::Done;
    }
    status
}

fn done_count_of(current_index: usize, is_last_step_over: bool) -> usize {
    if is_last_step_over {
        return current_index + 1;
    }
    current_index
}

fn continue_label_of(phase: PhaseId) -> &'static str {
    if phase == "agent" {
        return "Create agent";
    }
    "Continue"
}

fn list_of(names: &[&str]) -> String {
    let Some((last, head)) = names.split_last() else {
        return String::new();
    };
    if head.is_empty() {
        return last.to_string();
    }
    let joined = head.join(", ");
    format!("{joined} and {last}")
}

fn people_line_of(count: usize) -> String {
    if count == 1 {
        return String::from("1 person invited");
    }
    format!("{count} people invited")
}

fn tool_name_of(id: ToolId) -> &'static str {
    let tool = tool_of(id);
    tool.name
}

fn summary_of(phase: PhaseId, state: &WorkspaceState) -> String {
    match phase {
        "tools" => {
            let connected = connected_tools_of(state);
            let names: Vec<&str> = connected.into_iter().map(tool_name_of).collect();
            let list = list_of(&names);
            format!("{list} connected")
        }
        "team" => people_line_of(state.invites.len()),
        "agent" => {
            let model = model_of(state.model).name;
            let name = state.agent_name.trim();
            format!("{name} on {model}")
        }
        _ => String::from("First job done"),
    }
}

fn is_last_step_over_of(state: &WorkspaceState) -> bool {
    let is_watching = state.phase == "watch";
    let is_run_over = has_run_ended(&state.run);
    is_watching && is_run_over
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

struct PhaseBody {
    key: Key,
    phase: PhaseId,
    state: WorkspaceState,
    pressed: Option<&'static str>,
    on_connect: EventHandler<ToolId>,
    on_disconnect: EventHandler<ToolId>,
    on_type: EventHandler<(TextField, String)>,
    on_commit: EventHandler<()>,
    on_remove: EventHandler<String>,
    on_pick_model: EventHandler<ModelId>,
    on_continue: EventHandler<()>,
    on_run_again: EventHandler<()>,
}

component!(PhaseBody);

impl PhaseBody {
    #[track_caller]
    pub fn new(state: WorkspaceState) -> Self {
        Self {
            key: Key::here(),
            phase: "",
            state,
            pressed: None,
            on_connect: Callback::new(|_| {}),
            on_disconnect: Callback::new(|_| {}),
            on_type: Callback::new(|_| {}),
            on_commit: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            on_pick_model: Callback::new(|_| {}),
            on_continue: Callback::new(|_| {}),
            on_run_again: Callback::new(|_| {}),
        }
    }

    pub fn phase(mut self, phase: PhaseId) -> Self {
        self.phase = phase;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_connect(mut self, on_connect: impl Fn(ToolId) + 'static) -> Self {
        self.on_connect = Callback::new(on_connect);
        self
    }

    pub fn on_disconnect(mut self, on_disconnect: impl Fn(ToolId) + 'static) -> Self {
        self.on_disconnect = Callback::new(on_disconnect);
        self
    }

    pub fn on_type(mut self, on_type: impl Fn((TextField, String)) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_commit(mut self, on_commit: impl Fn(()) + 'static) -> Self {
        self.on_commit = Callback::new(on_commit);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn on_pick_model(mut self, on_pick_model: impl Fn(ModelId) + 'static) -> Self {
        self.on_pick_model = Callback::new(on_pick_model);
        self
    }

    pub fn on_continue(mut self, on_continue: impl Fn(()) + 'static) -> Self {
        self.on_continue = Callback::new(on_continue);
        self
    }

    pub fn on_run_again(mut self, on_run_again: impl Fn(()) + 'static) -> Self {
        self.on_run_again = Callback::new(on_run_again);
        self
    }
}

impl RenderOnce for PhaseBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            phase,
            state,
            pressed,
            on_connect,
            on_disconnect,
            on_type,
            on_commit,
            on_remove,
            on_pick_model,
            on_continue,
            on_run_again,
            ..
        } = self;

        let kept = use_hook(window, cx, || CopyValue::new(state.clone()));
        let is_current = state.phase == phase;
        if is_current {
            kept.set(state);
        }
        let held = kept.cloned();
        if phase == "watch" {
            let Some(run) = held.run else {
                return Empty.into_any_element();
            };
            return FirstRun::new(run)
                .agent_name(held.agent_name.clone())
                .model(held.model)
                .on_run_again(move |event| on_run_again.call(event))
                .into_any_element();
        }
        let is_continue_pressed = pressed == Some("continue");
        let continue_look = pressed_solid_of(is_continue_pressed);
        let continue_label = continue_label_of(phase);
        let submit = move |_: FormEvent| {
            prevent_default();
            on_continue.call(());
        };
        let step = match phase {
            "tools" => ToolsStep::new(held)
                .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                .on_connect(move |event| on_connect.call(event))
                .on_disconnect(move |event| on_disconnect.call(event))
                .into_any_element(),
            "team" => TeamStep::new(held)
                .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                .on_type(move |event| on_type.call(event))
                .on_commit(move |event| on_commit.call(event))
                .on_remove(move |event| on_remove.call(event))
                .into_any_element(),
            _ => AgentStep::new(held)
                .on_type(move |event| on_type.call(event))
                .on_pick_model(move |event| on_pick_model.call(event))
                .into_any_element(),
        };
        control::form(
            submit,
            div()
                .look(Look::new().flex().flex_col().gap_4())
                .child(step)
                .child(
                    div().look(Look::new().flex().justify_end()).child(
                        Button::new()
                            .look(continue_look)
                            .r#type("submit")
                            .child(continue_label),
                    ),
                ),
        )
        .into_any_element()
    }
}

pub struct Onboarding03 {
    key: Key,
}

component!(Onboarding03);
ndekoui_gpui::default_new!(Onboarding03);

#[allow(dead_code)]
impl Onboarding03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Onboarding03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let run = use_memo(window, cx, {
            let session = session.clone();
            move || session.state().run
        });
        let is_in_view = use_memo(window, cx, {
            let session = session.clone();
            move || session.is_in_view()
        });
        use_run_clock(window, cx, run, is_in_view, {
            let session = session.clone();
            move || {
                session.act(WorkspaceAction::RunTicked);
            }
        });
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let current_index = index_of_phase(state.phase);
        let is_last_step_over = is_last_step_over_of(&state);
        let done_count = done_count_of(current_index, is_last_step_over);
        let done_count_value = done_count as f64;
        let has_moved = state.moves > 0;
        let spoken = spoken_unless(is_autoplaying, &state.spoken);
        let message = spoken.to_string();
        let can_replay = session.is_finished() && !is_autoplaying;

        let act_and_follow = {
            let session = session.clone();
            move |action: WorkspaceAction| {
                let before = session.state();
                let after = reducer(&before, &action);
                session.act(action);
                if after.phase != before.phase {
                    focus_later("[data-phase-heading]");
                    return;
                }
                let was_refused = after.attempts != before.attempts;
                let Some(refusal) = after.hint else {
                    return;
                };
                if was_refused {
                    let field = refusal.field.as_str();
                    let selector = format!("[data-field=\"{field}\"]");
                    focus_later(&selector);
                }
            }
        };
        let connect = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |tool: ToolId| {
                session.act(WorkspaceAction::ConnectPressed(tool));
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(WorkspaceAction::Connected(tool))
                    },
                    CONNECT_MS,
                );
            }
        };
        let disconnect = {
            let session = session.clone();
            move |tool: ToolId| {
                session.act(WorkspaceAction::Disconnected(tool));
                let selector = format!("[data-connect=\"{tool}\"]");
                focus_later(&selector);
            }
        };
        let type_text = {
            let session = session.clone();
            move |(field, value): (TextField, String)| {
                session.act(WorkspaceAction::Typed(field, value));
            }
        };
        let commit_invites = {
            let act_and_follow = act_and_follow.clone();
            move |_: ()| act_and_follow(WorkspaceAction::InviteCommitted)
        };
        let remove_invite = {
            let session = session.clone();
            move |address: String| {
                session.act(WorkspaceAction::InviteRemoved(address));
                focus_later("[data-field=\"invites\"]");
            }
        };
        let pick_model = {
            let session = session.clone();
            move |model: ModelId| {
                session.act(WorkspaceAction::ModelPicked(model));
            }
        };
        let continue_step = {
            let act_and_follow = act_and_follow.clone();
            move |_: ()| act_and_follow(WorkspaceAction::Continued)
        };
        let edit = move |phase: PhaseId| act_and_follow(WorkspaceAction::Edited(phase));
        let run_again = {
            let session = session.clone();
            move |_: ()| {
                session.act(WorkspaceAction::RanAgain);
                focus_later("[data-phase-heading]");
            }
        };
        let replay = {
            let session = session.clone();
            move |_: ()| {
                timeouts.clear_all();
                session.restart();
            }
        };
        let mut rows = Vec::new();
        for (index, phase) in PHASES.iter().enumerate() {
            let status = phase_status_of(index, current_index);
            let is_last = index == LAST_INDEX;
            let shows_ended_check = is_last && is_last_step_over;
            let marker = marker_of(status, shows_ended_check);
            let summary = summary_of(phase.id, &state);
            let number = index + 1;
            let body = PhaseBody::new(state.clone())
                .phase(phase.id)
                .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                .on_connect(connect)
                .on_disconnect(disconnect)
                .on_type(type_text)
                .on_commit(commit_invites)
                .on_remove(remove_invite)
                .on_pick_model(pick_model)
                .on_continue(continue_step)
                .on_run_again(run_again)
                .into_any_element();
            rows.push(
                PhaseRow::new(phase, status, marker)
                    .key(phase.id)
                    .number(number)
                    .summary(summary)
                    .has_moved(has_moved)
                    .on_edit(edit)
                    .body(body)
                    .into_any_element(),
            );
        }

        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
                        .text_color(theme().foreground)
                        .container()
                        .flex()
                        .min_h(vh(100.0))
                        .w_full()
                        .flex_col()
                        .items_center()
                        .p_4()
                        .at_container(px(672.0), |look| look.p_8()),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .w_full()
                                .max_w(rems(36.0))
                                .flex_col()
                                .gap_5()
                                .at_container(px(672.0), |look| look.pt_4()),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_3())
                                .child(
                                    CompanyMark::new()
                                        .seed(WORKSPACE_NAME)
                                        .size(CompanyMarkSize::Lg),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_w_0()
                                                .flex_1()
                                                .flex_col()
                                                .gap_0p5(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .text_lg()
                                                        .line_height(rems(1.75))
                                                        .font_weight(FontWeight::SEMIBOLD),
                                                )
                                                .child(format!("Set up {WORKSPACE_NAME}")),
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
                                                        .gap_y_1()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .items_baseline()
                                                                .gap_1()
                                                                .tabular(),
                                                        )
                                                        .child(
                                                            MotionNumber::new()
                                                                .value(done_count_value),
                                                        )
                                                        .child(format!("of {TOTAL} steps done")),
                                                )
                                                .child(
                                                    Badge::new()
                                                        .variant(BadgeVariant::Secondary)
                                                        .child("Illustrative"),
                                                ),
                                        ),
                                )
                                .child(
                                    ReplayButton::new()
                                        .is_shown(can_replay)
                                        .on_replay(replay)
                                        .label("Replay"),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().card)
                                        .ring(theme().hairline, theme().border)
                                        .container()
                                        .rounded(theme().radius_xl)
                                        .px_4()
                                        .py_2p5()
                                        .shadow_css(&[BoxShadow::new(
                                            px(0.0),
                                            px(1.0),
                                            black().opacity(0.04),
                                        )
                                        .blur_radius(px(2.0))])
                                        .at_container(px(448.0), |look| look.px_5())
                                        .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                                )
                                .role(Role::Region)
                                .aria_label("Workspace setup")
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col())
                                        .role(Role::List)
                                        .aria_label("Setup steps")
                                        .children(rows.into_iter()),
                                ),
                        ),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}

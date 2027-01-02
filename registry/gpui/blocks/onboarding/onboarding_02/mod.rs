pub mod calm_check;
pub mod data;
pub mod review_step;
pub mod session;
pub mod validate;
pub mod wizard_steps;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of, spoken_unless};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperSeparator, StepperTrigger,
};

use self::data::{STEPS, StepId, WizardStep, index_of_step, step_of};
use self::review_step::{ReviewStep, Success};
use self::session::{
    CREATE_MS, FinishStatus, LOOP_AFTER_MS, TOTAL, WizardAction, WizardState, initial, reducer,
    resting, script,
};
use self::validate::first_error_of;
use self::wizard_steps::{SourceStep, TeamStep, WorkspaceStep};

fn form_look() -> Look {
    Look::new().flex().flex_col().gap_5()
}

fn morph_state_of(finish: FinishStatus) -> MorphState {
    match finish {
        FinishStatus::Idle => MorphState::Idle,
        FinishStatus::Creating => MorphState::Busy,
        FinishStatus::Created => MorphState::Done,
    }
}

fn finish_labels() -> MorphLabels {
    MorphLabels::new("Create workspace", "Creating", "Created")
}

fn active_number_of(state: &WizardState) -> usize {
    let is_created = state.finish == FinishStatus::Created;
    if is_created {
        return TOTAL + 1;
    }
    let step_index = index_of_step(state.step);
    step_index + 1
}

fn current_step_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("step");
    }
    None
}

fn next_label_of(is_returning: bool) -> &'static str {
    if is_returning {
        return "Back to review";
    }
    "Next"
}

fn arrival_of(has_moved: bool) -> Look {
    if has_moved {
        return Look::new()
            .transition(Moves::OPACITY, 200, Curve::Default)
            .starting(|look| look.opacity(0.0));
    }
    Look::new()
}

fn step_line_of(step_index: usize, is_optional: bool) -> String {
    let number = step_index + 1;
    let line = format!("Step {number} of {TOTAL}");
    if is_optional {
        return format!("{line}, optional");
    }
    line
}

fn is_step_disabled(state: &WizardState, index: usize) -> bool {
    let is_ahead = index > state.furthest;
    let is_locked = state.finish != FinishStatus::Idle;
    is_ahead || is_locked
}

fn is_current_step(state: &WizardState, index: usize) -> bool {
    let is_shown = index == index_of_step(state.step);
    let is_created = state.finish == FinishStatus::Created;
    is_shown && !is_created
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

fn stepper_step(index: usize, candidate: &'static WizardStep, state: &WizardState) -> AnyElement {
    let number = index + 1;
    let has_separator = number != TOTAL;
    let is_disabled = is_step_disabled(state, index);
    let is_loading = state.finish == FinishStatus::Creating;
    let is_current = is_current_step(state, index);
    let current = current_step_of(is_current);
    StepperItem::new()
        .key(candidate.id)
        .look(Look::new().not_last(|look| look.flex_1()))
        .step(number)
        .disabled(is_disabled)
        .loading(is_loading)
        .child(
            StepperTrigger::new()
                .look(Look::new().gap_2())
                .when_some(current, |parent, text| parent.aria_current(text))
                .child(StepperIndicator::new())
                .child(
                    div()
                        .look(
                            Look::new()
                                .sr_only()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .whitespace_nowrap()
                                .at_container(px(448.0), |look| {
                                    look.relative()
                                        .w_auto()
                                        .h_auto()
                                        .overflow_visible()
                                        .visible()
                                }),
                        )
                        .child(candidate.label),
                ),
        )
        .when(has_separator, |parent| {
            parent.child(StepperSeparator::new().look(Look::new().mx_2()))
        })
        .into_any_element()
}

struct WizardForm {
    key: Key,
    step: StepId,
    state: WizardState,
    pressed: Option<&'static str>,
    on_action: EventHandler<WizardAction>,
    on_finish: EventHandler<()>,
    on_remove_invite: EventHandler<String>,
}

component!(WizardForm);

impl WizardForm {
    #[track_caller]
    pub fn new(state: WizardState) -> Self {
        Self {
            key: Key::here(),
            step: "",
            state,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_finish: Callback::new(|_| {}),
            on_remove_invite: Callback::new(|_| {}),
        }
    }

    pub fn step(mut self, step: StepId) -> Self {
        self.step = step;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(WizardAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_finish(mut self, on_finish: impl Fn(()) + 'static) -> Self {
        self.on_finish = Callback::new(on_finish);
        self
    }

    pub fn on_remove_invite(mut self, on_remove_invite: impl Fn(String) + 'static) -> Self {
        self.on_remove_invite = Callback::new(on_remove_invite);
        self
    }
}

impl RenderOnce for WizardForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step,
            state,
            pressed,
            on_action,
            on_finish,
            on_remove_invite,
            ..
        } = self;

        let wizard_step = step_of(step);
        let step_index = index_of_step(step);
        let is_review = step == "review";
        let can_go_back = step_index > 0;
        let can_skip = wizard_step.is_optional;
        let step_line = step_line_of(step_index, wizard_step.is_optional);
        let has_moved = state.moves > 0;
        let own_form_look = cn([form_look(), arrival_of(has_moved)]);
        let is_locked = state.finish != FinishStatus::Idle;
        let next_label = next_label_of(state.is_returning);
        let finish_state = morph_state_of(state.finish);
        let is_skip_pressed = pressed == Some("skip");
        let skip_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_skip_pressed),
        ]);
        let is_next_pressed = pressed == Some("next");
        let next_look = pressed_solid_of(is_next_pressed);
        let is_finish_pressed = pressed == Some("finish");
        let finish_look = pressed_solid_of(is_finish_pressed);
        let edit = {
            let on_action = on_action.clone();
            move |target: StepId| on_action.call(WizardAction::Jumped(target))
        };
        let submit = {
            let is_review = is_review.clone();
            let on_action = on_action.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_review {
                    on_finish.call(());
                    return;
                }
                on_action.call(WizardAction::NextPressed);
            }
        };
        let body = match step {
            "workspace" => WorkspaceStep::new(state.fields.clone())
                .errors(state.errors.clone())
                .attempts(state.attempts)
                .on_action({
                    let on_action = on_action.clone();
                    move |event| on_action.call(event)
                })
                .into_any_element(),
            "source" => SourceStep::new(state.fields.clone())
                .errors(state.errors.clone())
                .attempts(state.attempts)
                .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                .on_action({
                    let on_action = on_action.clone();
                    move |event| on_action.call(event)
                })
                .into_any_element(),
            "team" => TeamStep::new(state.fields.clone())
                .errors(state.errors.clone())
                .attempts(state.attempts)
                .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                .on_action({
                    let on_action = on_action.clone();
                    move |event| on_action.call(event)
                })
                .on_remove_invite(move |event| on_remove_invite.call(event))
                .into_any_element(),
            _ => ReviewStep::new(state.fields.clone(), state.skipped.clone())
                .is_locked(is_locked)
                .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                .on_edit(edit)
                .into_any_element(),
        };
        control::form(
            submit,
            div()
                .look(own_form_look)
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(step_line),
                        )
                        .child(
                            html::tag()
                                .look(
                                    Look::new()
                                        .rounded(theme().radius_sm)
                                        .text_base()
                                        .line_height(rems(1.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .balance()
                                        .focus_visible(|look| {
                                            look.ring(px(3.0), theme().ring.opacity(0.25))
                                        }),
                                )
                                .data("step-heading", true)
                                .tabindex(-1)
                                .child(wizard_step.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child(wizard_step.lead),
                        ),
                )
                .child(body)
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_2())
                        .when(can_go_back, |parent| {
                            parent.child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .disabled(is_locked)
                                    .on_click({
                                        let on_action = on_action.clone();
                                        move |_| on_action.call(WizardAction::BackPressed)
                                    })
                                    .child("Back"),
                            )
                        })
                        .child(div().look(Look::new().flex_1()))
                        .when(can_skip, |parent| {
                            parent.child(
                                Button::new()
                                    .look(skip_look)
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .on_click(move |_| on_action.call(WizardAction::SkipPressed))
                                    .child("Skip"),
                            )
                        })
                        .map(|parent| {
                            if is_review {
                                return parent.child(
                                    MorphButton::new()
                                        .look(finish_look)
                                        .r#type("submit")
                                        .data("finish", true)
                                        .state(finish_state)
                                        .labels(finish_labels()),
                                );
                            }
                            parent.child(
                                Button::new()
                                    .look(next_look)
                                    .r#type("submit")
                                    .child(next_label),
                            )
                        }),
                ),
        )
    }
}

pub struct Onboarding02 {
    key: Key,
}

component!(Onboarding02);
ndekoui_gpui::default_new!(Onboarding02);

#[allow(dead_code)]
impl Onboarding02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Onboarding02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let is_created = state.finish == FinishStatus::Created;
        let active_number = active_number_of(&state);
        let spoken = spoken_unless(is_autoplaying, &state.spoken);
        let message = spoken.to_string();
        let can_replay = session.is_finished() && !is_autoplaying;

        let act_and_follow = {
            let session = session.clone();
            move |action: WizardAction| {
                let before = session.state();
                let after = reducer(&before, &action);
                session.act(action);
                if after.step != before.step {
                    focus_later("[data-step-heading]");
                    return;
                }
                let was_refused = after.attempts != before.attempts;
                let Some((field, _)) = first_error_of(&after.errors) else {
                    return;
                };
                if was_refused {
                    let name = field.as_str();
                    let selector = format!("[data-field=\"{name}\"]");
                    focus_later(&selector);
                }
            }
        };
        let create = {
            let session = session.clone();
            move || {
                focus_success_if_on_finish_script();
                session.act(WizardAction::Created);
            }
        };
        let finish = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                let current = session.state();
                let is_editable = current.finish == FinishStatus::Idle;
                if !is_editable {
                    return;
                }
                session.act(WizardAction::FinishPressed);
                timeouts.schedule(create, CREATE_MS);
            }
        };
        let jump_to_number = {
            let act_and_follow = act_and_follow.clone();
            move |number: usize| {
                let Some(index) = number.checked_sub(1) else {
                    return;
                };
                let Some(target) = STEPS.get(index) else {
                    return;
                };
                act_and_follow(WizardAction::Jumped(target.id));
            }
        };
        let remove_invite = {
            let session = session.clone();
            move |address: String| {
                session.act(WizardAction::InviteRemoved(address));
                focus_later("[data-field=\"invites\"]");
            }
        };
        let restart_setup = {
            let act_and_follow = act_and_follow.clone();
            move |_: ()| act_and_follow(WizardAction::Restarted)
        };
        let replay = {
            let session = session.clone();
            move |_: ()| {
                timeouts.clear_all();
                session.restart();
            }
        };
        let mut steps = Vec::new();
        for (index, candidate) in STEPS.iter().enumerate() {
            steps.push(stepper_step(index, candidate, &state));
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
                                .look(Look::new().flex().min_h_8().items_center().gap_3())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .min_w_0()
                                                .flex_1()
                                                .text_lg()
                                                .line_height(rems(1.75))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .balance(),
                                        )
                                        .child("Set up a workspace"),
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
                                .look(Look::new())
                                .role(Role::Navigation)
                                .aria_label("Setup steps")
                                .child(
                                    Stepper::new()
                                        .value(active_number)
                                        .on_value_change(jump_to_number)
                                        .children(steps.into_iter()),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().card)
                                        .ring(theme().hairline, theme().border)
                                        .rounded(theme().radius_xl)
                                        .p_5()
                                        .shadow_css(&[BoxShadow::new(
                                            px(0.0),
                                            px(1.0),
                                            black().opacity(0.04),
                                        )
                                        .blur_radius(px(2.0))])
                                        .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                                )
                                .role(Role::Region)
                                .aria_label("Workspace setup")
                                .child(AnimatedSize::new().map(|parent| {
                                    if is_created {
                                        return parent.child(
                                            Success::new(
                                                state.fields.clone(),
                                                state.skipped.clone(),
                                            )
                                            .on_restart(restart_setup),
                                        );
                                    }
                                    parent.children([state.step].into_iter().map(|step| {
                                        WizardForm::new(state.clone())
                                            .key(step)
                                            .step(step)
                                            .when_some(pressed, |parent, pressed| {
                                                parent.pressed(pressed)
                                            })
                                            .on_action(act_and_follow)
                                            .on_finish(finish)
                                            .on_remove_invite(remove_invite)
                                    }))
                                })),
                        ),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}

pub(super) fn focus_success_if_on_finish_script() {
    if page::has_focus_inside("[data-finish]") {
        page::focus_on("[data-success]");
    }
}

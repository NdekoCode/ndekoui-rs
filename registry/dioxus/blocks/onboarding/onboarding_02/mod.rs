pub mod calm_check;
pub mod data;
pub mod review_step;
pub mod session;
pub mod validate;
pub mod wizard_steps;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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

const FORM: &str = "flex flex-col gap-5";

/// Where the scripts below take the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where the focus script takes its selector.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Puts the focus on the element the selector finds in the block, on the
/// next frame, once the page shows it. A script moves the focus, since
/// Dioxus desktop and mobile run Rust outside the webview.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"]`);
  root?.querySelector(__SELECTOR__)?.focus();
});
"#;

/// The button leaves with the review once the workspace exists: a focus
/// that sat on it goes to the message.
const FOCUS_SUCCESS_IF_ON_FINISH: &str = r#"
const root = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"]`);
const finish = root?.querySelector("[data-finish]");
if (finish != null && finish === document.activeElement) {
  requestAnimationFrame(() => root.querySelector("[data-success]")?.focus());
}
"#;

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

/// Once the workspace exists every step counts as done: the stepper is told
/// the step after the last.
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

/// A step opened from the review leads back to it.
fn next_label_of(is_returning: bool) -> &'static str {
    if is_returning {
        return "Back to review";
    }
    "Next"
}

/// The first step is there when the page loads. The ones that follow fade
/// in.
fn arrival_of(has_moved: bool) -> &'static str {
    if has_moved {
        return "transition-opacity duration-200 starting:opacity-0";
    }
    ""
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

/// Runs `script` with the block's autoplay mark in it.
fn run_in_block(script: &str, mark: Option<String>) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let source = script.replace(MARK_SLOT, &mark);
    let _ = document::eval(&source);
}

fn focus_later(mark: Option<String>, selector: &str) {
    let selector = format!("{selector:?}");
    let script = FOCUS_LATER.replace(SELECTOR_SLOT, &selector);
    run_in_block(&script, mark);
}

/// One step of the stepper, open up to the furthest step reached.
fn stepper_step(index: usize, candidate: &'static WizardStep, state: &WizardState) -> Element {
    let number = index + 1;
    let has_separator = number != TOTAL;
    let is_disabled = is_step_disabled(state, index);
    let is_loading = state.finish == FinishStatus::Creating;
    let is_current = is_current_step(state, index);
    let current = current_step_of(is_current);
    rsx! {
        StepperItem {
            key: "{candidate.id}",
            step: number,
            disabled: is_disabled,
            loading: is_loading,
            class: "not-last:flex-1",
            StepperTrigger { "aria-current": current, class: "gap-2",
                StepperIndicator {}
                span { class: "sr-only text-[13px] font-medium whitespace-nowrap @md:not-sr-only",
                    "{candidate.label}"
                }
            }
            if has_separator {
                StepperSeparator { class: "mx-2" }
            }
        }
    }
}

/// The form of one step: its heading, its fields and the buttons that leave
/// it. A new step brings a new form.
#[component]
fn WizardForm(
    step: StepId,
    state: WizardState,
    pressed: Option<&'static str>,
    on_action: EventHandler<WizardAction>,
    on_finish: EventHandler<()>,
    on_remove_invite: EventHandler<String>,
) -> Element {
    let wizard_step = step_of(step);
    let step_index = index_of_step(step);
    let is_review = step == "review";
    let can_go_back = step_index > 0;
    let can_skip = wizard_step.is_optional;
    let step_line = step_line_of(step_index, wizard_step.is_optional);
    let has_moved = state.moves > 0;
    let form_class = cn(&[FORM, arrival_of(has_moved)]);
    let is_locked = state.finish != FinishStatus::Idle;
    let next_label = next_label_of(state.is_returning);
    let finish_state = morph_state_of(state.finish);
    let is_skip_pressed = pressed == Some("skip");
    let skip_class = cn(&["text-muted-foreground", pressed_quiet_of(is_skip_pressed)]);
    let is_next_pressed = pressed == Some("next");
    let next_class = pressed_solid_of(is_next_pressed);
    let is_finish_pressed = pressed == Some("finish");
    let finish_class = pressed_solid_of(is_finish_pressed);
    let edit = move |target: StepId| on_action.call(WizardAction::Jumped(target));
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if is_review {
            on_finish.call(());
            return;
        }
        on_action.call(WizardAction::NextPressed);
    };
    let body = match step {
        "workspace" => rsx! {
            WorkspaceStep {
                fields: state.fields.clone(),
                errors: state.errors.clone(),
                attempts: state.attempts,
                on_action,
            }
        },
        "source" => rsx! {
            SourceStep {
                fields: state.fields.clone(),
                errors: state.errors.clone(),
                attempts: state.attempts,
                pressed,
                on_action,
            }
        },
        "team" => rsx! {
            TeamStep {
                fields: state.fields.clone(),
                errors: state.errors.clone(),
                attempts: state.attempts,
                pressed,
                on_action,
                on_remove_invite,
            }
        },
        _ => rsx! {
            ReviewStep {
                fields: state.fields.clone(),
                skipped: state.skipped.clone(),
                is_locked,
                pressed,
                on_edit: edit,
            }
        },
    };
    rsx! {
        form { novalidate: true, onsubmit: submit, class: form_class,
            div { class: "flex flex-col gap-1",
                p { class: "text-muted-foreground text-xs tabular-nums", "{step_line}" }
                h2 {
                    "data-step-heading": "true",
                    tabindex: "-1",
                    class: "focus-visible:ring-ring/25 rounded-sm text-base font-semibold text-balance outline-none focus-visible:ring-[3px]",
                    "{wizard_step.title}"
                }
                p { class: "text-muted-foreground text-[13px] text-pretty", "{wizard_step.lead}" }
            }
            {body}
            div { class: "flex flex-wrap items-center gap-2",
                if can_go_back {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        disabled: is_locked,
                        onclick: move |_| on_action.call(WizardAction::BackPressed),
                        "Back"
                    }
                }
                span { class: "flex-1" }
                if can_skip {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| on_action.call(WizardAction::SkipPressed),
                        class: skip_class,
                        "Skip"
                    }
                }
                if is_review {
                    MorphButton {
                        r#type: "submit",
                        "data-finish": "true",
                        state: finish_state,
                        labels: finish_labels(),
                        class: finish_class,
                    }
                } else {
                    Button { r#type: "submit", class: next_class, "{next_label}" }
                }
            }
        }
    }
}

/// A wizard that sets up a workspace in four steps: its name and address,
/// a data source, the people to invite, then a review before anything is
/// created. Optional steps can be skipped, the stepper goes back to any step
/// reached, and Edit on the review leads back to it.
#[component]
pub fn Onboarding02() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let is_created = state.finish == FinishStatus::Created;
    let active_number = active_number_of(&state);
    let spoken = spoken_unless(is_autoplaying, &state.spoken);
    let message = spoken.to_string();
    let can_replay = session.is_finished() && !is_autoplaying;

    // Works out where an action leads before it is sent: a step that changes
    // takes the focus to its heading, an entry that is refused takes it to
    // the first field at fault.
    let act_and_follow = move |action: WizardAction| {
        let before = session.state();
        let after = reducer(&before, &action);
        session.act(action);
        if after.step != before.step {
            focus_later(session.mark(), "[data-step-heading]");
            return;
        }
        let was_refused = after.attempts != before.attempts;
        let Some((field, _)) = first_error_of(&after.errors) else {
            return;
        };
        if was_refused {
            let name = field.as_str();
            let selector = format!("[data-field=\"{name}\"]");
            focus_later(session.mark(), &selector);
        }
    };
    let create = move || {
        run_in_block(FOCUS_SUCCESS_IF_ON_FINISH, session.mark());
        session.act(WizardAction::Created);
    };
    let finish = move |_: ()| {
        let current = session.state();
        let is_editable = current.finish == FinishStatus::Idle;
        if !is_editable {
            return;
        }
        session.act(WizardAction::FinishPressed);
        timeouts.schedule(create, CREATE_MS);
    };
    let jump_to_number = move |number: usize| {
        let Some(index) = number.checked_sub(1) else {
            return;
        };
        let Some(target) = STEPS.get(index) else {
            return;
        };
        act_and_follow(WizardAction::Jumped(target.id));
    };
    // The chip takes its button with it, so the focus goes back to the
    // address box.
    let remove_invite = move |address: String| {
        session.act(WizardAction::InviteRemoved(address));
        focus_later(session.mark(), "[data-field=\"invites\"]");
    };
    let restart_setup = move |_: ()| act_and_follow(WizardAction::Restarted);
    // A workspace on its way belongs to the round it was asked for in.
    let replay = move |_: ()| {
        timeouts.clear_all();
        session.restart();
    };
    let mut steps = Vec::new();
    for (index, candidate) in STEPS.iter().enumerate() {
        steps.push(stepper_step(index, candidate, &state));
    }

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container flex min-h-dvh w-full flex-col items-center p-4 @2xl:p-8",
                div { class: "flex w-full max-w-xl flex-col gap-5 @2xl:pt-4",
                    header { class: "flex min-h-8 items-center gap-3",
                        h1 { class: "min-w-0 flex-1 text-lg font-semibold text-balance",
                            "Set up a workspace"
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: replay,
                            label: "Replay",
                        }
                    }

                    nav { "aria-label": "Setup steps",
                        Stepper {
                            value: active_number,
                            on_value_change: jump_to_number,
                            {steps.into_iter()}
                        }
                    }

                    section {
                        "aria-label": "Workspace setup",
                        class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                        AnimatedSize {
                            if is_created {
                                Success {
                                    fields: state.fields.clone(),
                                    skipped: state.skipped.clone(),
                                    on_restart: restart_setup,
                                }
                            } else {
                                for step in [state.step] {
                                    WizardForm {
                                        key: "{step}",
                                        step,
                                        state: state.clone(),
                                        pressed,
                                        on_action: act_and_follow,
                                        on_finish: finish,
                                        on_remove_invite: remove_invite,
                                    }
                                }
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}

pub mod calm_check;
pub mod data;
pub mod review_step;
pub mod session;
pub mod validate;
pub mod wizard_steps;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;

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

use self::data::{Fields, STEPS, StepId, WizardStep, index_of_step, step_of};
use self::review_step::{ReviewStep, Success};
use self::session::{
    CREATE_MS, FinishStatus, LOOP_AFTER_MS, TOTAL, WizardAction, WizardState, initial, reducer,
    resting, script,
};
use self::validate::first_error_of;
use self::wizard_steps::{SourceStep, TeamStep, WorkspaceStep};

const FORM: &str = "flex flex-col gap-5";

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

fn element_in(root: NodeRef<Div>, selector: &str) -> Option<web_sys::Element> {
    let root = root.get_untracked()?;
    root.query_selector(selector).ok().flatten()
}

fn focus_element(element: Option<web_sys::Element>) {
    let target = element.and_then(|element| element.dyn_into::<HtmlElement>().ok());
    if let Some(target) = target {
        let _ = target.focus();
    }
}

/// Whether the element `selector` finds in the block holds the focus.
fn has_focus_in(root: NodeRef<Div>, selector: &str) -> bool {
    let Some(found) = element_in(root, selector) else {
        return false;
    };
    let active = document().active_element();
    active == Some(found)
}

/// Puts the focus on the element `selector` finds in the block, on the next
/// frame, once the page shows it.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || {
        let found = element_in(root, &selector);
        focus_element(found);
    });
}

/// One step of the stepper, open up to the furthest step reached.
fn stepper_step(
    index: usize,
    candidate: &'static WizardStep,
    state: Signal<WizardState>,
) -> impl IntoView + use<> {
    let number = index + 1;
    let has_separator = number != TOTAL;
    let disabled = Signal::derive(move || state.with(|state| is_step_disabled(state, index)));
    let loading =
        Signal::derive(move || state.with(|state| state.finish == FinishStatus::Creating));
    let current = move || {
        let is_current = state.with(|state| is_current_step(state, index));
        current_step_of(is_current)
    };
    let separator = move || has_separator.then(|| view! { <StepperSeparator class="mx-2" /> });
    view! {
        <StepperItem step=number disabled=disabled loading=loading class="not-last:flex-1">
            <StepperTrigger attr:aria-current=current class="gap-2">
                <StepperIndicator />
                <span class="sr-only text-[13px] font-medium whitespace-nowrap @md:not-sr-only">
                    {candidate.label}
                </span>
            </StepperTrigger>
            {separator}
        </StepperItem>
    }
}

/// The form of one step: its heading, its fields and the buttons that leave
/// it. A new step brings a new form.
#[component]
fn WizardForm(
    step: StepId,
    state: Signal<WizardState>,
    pressed: Signal<Option<&'static str>>,
    fields: Memo<Fields>,
    skipped: Memo<Vec<StepId>>,
    on_action: Callback<WizardAction>,
    on_finish: Callback<()>,
    on_remove_invite: Callback<String>,
) -> impl IntoView {
    let wizard_step = step_of(step);
    let step_index = index_of_step(step);
    let is_review = step == "review";
    let can_go_back = step_index > 0;
    let can_skip = wizard_step.is_optional;
    let step_line = step_line_of(step_index, wizard_step.is_optional);
    let has_moved = state.with_untracked(|state| state.moves > 0);
    let class = cn(&[FORM, arrival_of(has_moved)]);
    let is_locked = Signal::derive(move || state.with(|state| state.finish != FinishStatus::Idle));
    let next_label = move || {
        let is_returning = state.with(|state| state.is_returning);
        next_label_of(is_returning)
    };
    let finish_state = Signal::derive(move || state.with(|state| morph_state_of(state.finish)));
    let skip_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("skip");
        cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)])
    });
    let next_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("next");
        let look = pressed_solid_of(is_pressed);
        look.to_string()
    });
    let finish_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("finish");
        let look = pressed_solid_of(is_pressed);
        look.to_string()
    });
    let edit = Callback::new(move |target: StepId| on_action.run(WizardAction::Jumped(target)));
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_review {
            on_finish.run(());
            return;
        }
        on_action.run(WizardAction::NextPressed);
    };
    let body = match step {
        "workspace" => view! { <WorkspaceStep state=state on_action=on_action /> }.into_any(),
        "source" => {
            view! { <SourceStep state=state pressed=pressed on_action=on_action /> }.into_any()
        }
        "team" => view! {
            <TeamStep
                state=state
                pressed=pressed
                on_action=on_action
                on_remove_invite=on_remove_invite
            />
        }
        .into_any(),
        _ => view! {
            <ReviewStep
                fields=fields
                skipped=skipped
                is_locked=is_locked
                pressed=pressed
                on_edit=edit
            />
        }
        .into_any(),
    };
    let back = can_go_back.then(|| {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                disabled=is_locked
                on_click=move |_| on_action.run(WizardAction::BackPressed)
            >
                "Back"
            </Button>
        }
    });
    let skip = can_skip.then(|| {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                on_click=move |_| on_action.run(WizardAction::SkipPressed)
                class=skip_class
            >
                "Skip"
            </Button>
        }
    });
    let shows_next = !is_review;
    let next = shows_next.then(|| {
        view! {
            <Button r#type="submit" class=next_class>
                {next_label}
            </Button>
        }
    });
    let finish = is_review.then(|| {
        view! {
            <MorphButton
                r#type="submit"
                attr:data-finish="true"
                state=finish_state
                labels=finish_labels()
                class=finish_class
            />
        }
    });
    view! {
        <form novalidate=true on:submit=submit class=class>
            <div class="flex flex-col gap-1">
                <p class="text-muted-foreground text-xs tabular-nums">{step_line}</p>
                <h2
                    data-step-heading="true"
                    tabindex="-1"
                    class="focus-visible:ring-ring/25 rounded-sm text-base font-semibold text-balance outline-none focus-visible:ring-[3px]"
                >
                    {wizard_step.title}
                </h2>
                <p class="text-muted-foreground text-[13px] text-pretty">{wizard_step.lead}</p>
            </div>
            {body}
            <div class="flex flex-wrap items-center gap-2">
                {back}
                <span class="flex-1"></span>
                {skip}
                {next}
                {finish}
            </div>
        </form>
    }
    .into_any()
}

/// A wizard that sets up a workspace in four steps: its name and address,
/// a data source, the people to invite, then a review before anything is
/// created. Optional steps can be skipped, the stepper goes back to any step
/// reached, and Edit on the review leads back to it.
#[component]
pub fn Onboarding02() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let root = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let timeouts = use_timeouts();
    let is_created = Memo::new(move |_| state.with(|state| state.finish == FinishStatus::Created));
    let step_id = Memo::new(move |_| state.with(|state| state.step));
    let fields = Memo::new(move |_| state.with(|state| state.fields.clone()));
    let skipped = Memo::new(move |_| state.with(|state| state.skipped.clone()));
    let active_number = Signal::derive(move || state.with(active_number_of));
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        let message = spoken_unless(is_autoplaying.get(), &spoken);
        message.to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());

    // Works out where an action leads before it is sent: a step that changes
    // takes the focus to its heading, an entry that is refused takes it to
    // the first field at fault.
    let act_and_follow = Callback::new(move |action: WizardAction| {
        let before = state.get_untracked();
        let after = reducer(&before, &action);
        act.run(action);
        if after.step != before.step {
            focus_later(root, String::from("[data-step-heading]"));
            return;
        }
        let was_refused = after.attempts != before.attempts;
        let Some((field, _)) = first_error_of(&after.errors) else {
            return;
        };
        if was_refused {
            let name = field.as_str();
            focus_later(root, format!("[data-field=\"{name}\"]"));
        }
    });
    // The button leaves with the review once the workspace exists: a focus
    // that sat on it goes to the message.
    let create = move || {
        let had_focus = has_focus_in(root, "[data-finish]");
        act.run(WizardAction::Created);
        if had_focus {
            focus_later(root, String::from("[data-success]"));
        }
    };
    let finish = Callback::new(move |_: ()| {
        let is_editable = state.with_untracked(|state| state.finish == FinishStatus::Idle);
        if !is_editable {
            return;
        }
        act.run(WizardAction::FinishPressed);
        timeouts.schedule(create, CREATE_MS);
    });
    let jump_to_number = Callback::new(move |number: usize| {
        let Some(index) = number.checked_sub(1) else {
            return;
        };
        let Some(target) = STEPS.get(index) else {
            return;
        };
        act_and_follow.run(WizardAction::Jumped(target.id));
    });
    // The chip takes its button with it, so the focus goes back to the
    // address box.
    let remove_invite = Callback::new(move |address: String| {
        act.run(WizardAction::InviteRemoved(address));
        focus_later(root, String::from("[data-field=\"invites\"]"));
    });
    let restart_setup = Callback::new(move |_: ()| act_and_follow.run(WizardAction::Restarted));
    // A workspace on its way belongs to the round it was asked for in.
    let replay = Callback::new(move |_: ()| {
        timeouts.clear_all();
        restart.run(());
    });
    let steps = move || {
        let mut items = Vec::new();
        for (index, candidate) in STEPS.iter().enumerate() {
            items.push(stepper_step(index, candidate, state));
        }
        items
    };
    let form = move || {
        let step = step_id.get();
        view! {
            <WizardForm
                step=step
                state=state
                pressed=pressed
                fields=fields
                skipped=skipped
                on_action=act_and_follow
                on_finish=finish
                on_remove_invite=remove_invite
            />
        }
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=root
                class="bg-background text-foreground @container flex min-h-dvh w-full flex-col items-center p-4 @2xl:p-8"
            >
                <div class="flex w-full max-w-xl flex-col gap-5 @2xl:pt-4">
                    <header class="flex min-h-8 items-center gap-3">
                        <h1 class="min-w-0 flex-1 text-lg font-semibold text-balance">
                            "Set up a workspace"
                        </h1>
                        <ReplayButton is_shown=can_replay on_replay=replay label="Replay" />
                    </header>

                    <nav aria-label="Setup steps">
                        <Stepper value=active_number on_value_change=jump_to_number>
                            {steps}
                        </Stepper>
                    </nav>

                    <section
                        aria-label="Workspace setup"
                        class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
                    >
                        <AnimatedSize>
                            <Show when=move || is_created.get()>
                                <Success fields=fields skipped=skipped on_restart=restart_setup />
                            </Show>
                            <Show when=move || !is_created.get()>{form}</Show>
                        </AnimatedSize>
                    </section>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
    .into_any()
}

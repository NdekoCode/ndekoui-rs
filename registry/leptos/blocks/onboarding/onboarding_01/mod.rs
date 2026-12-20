pub mod calm_check;
pub mod checklist_card;
pub mod data;
pub mod progress_ring;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::InboxIcon;
use ndekoui_leptos::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, SPRING, rise_presence_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::checklist_card::ChecklistCard;
use self::data::{STEPS, StepId, WORKSPACE_NAME};
use self::progress_ring::{ProgressRing, ProgressRingSize};
use self::session::{
    COMPLETE_FOR_MS, ChecklistAction, ChecklistState, LOOP_AFTER_MS, Source, TOTAL, View, initial,
    reducer, resting, script,
};

const PILL_CLASS: &str = "surface-raised focus-visible:ring-ring pointer-events-auto flex h-9 origin-bottom-right cursor-pointer items-center gap-2 rounded-full ps-2 pe-3.5 text-xs font-medium transition-[background-color,scale] duration-150 outline-none focus-visible:ring-2";

const FOLD_AWAY: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    ..Target::NONE
};

const FOLD_AWAY_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const CLOSE: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.96),
    ..Target::NONE
};

const CLOSE_TRANSITION: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const FADE_AWAY: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

/// `{ duration: 0.5 }`: a tween given only its length takes motion's
/// default ease.
const FADE_AWAY_TRANSITION: Transition = Transition::tween(0.5, EASE_IN_OUT);

const CARD_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.96),
    ..Target::NONE
};

const PILL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.8),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const STILL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const STILL_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// What motion plays for an opacity given no transition.
const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const PILL: PresenceMotion = PresenceMotion {
    initial: PILL_HIDDEN,
    animate: SHOWN,
    exit: CLOSE,
    transition: SPRING,
    delay: 0.0,
    exit_transition: CLOSE_TRANSITION,
    exit_delay: 0.0,
};

/// Reduced motion keeps the fades and drops the folding.
const STILL: PresenceMotion = PresenceMotion {
    initial: STILL_HIDDEN,
    animate: STILL_SHOWN,
    exit: STILL_HIDDEN,
    transition: DEFAULT_FADE,
    delay: 0.0,
    exit_transition: DEFAULT_FADE,
    exit_delay: 0.0,
};

/// How the card leaves: folded into its pill, closed by a person, or faded
/// once everything is done.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Leaving {
    Fold,
    Close,
    Fade,
}

/// What the corner of the page shows: the card or its pill.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Face {
    Card,
    Pill,
}

fn exit_of(leaving: Leaving) -> (Target, Transition) {
    match leaving {
        Leaving::Fold => (FOLD_AWAY, FOLD_AWAY_TRANSITION),
        Leaving::Fade => (FADE_AWAY, FADE_AWAY_TRANSITION),
        Leaving::Close => (CLOSE, CLOSE_TRANSITION),
    }
}

/// The card grows in, and leaves as `leaving` says at the moment it goes.
fn card_motion_of(leaving: Leaving) -> PresenceMotion {
    let (exit, exit_transition) = exit_of(leaving);
    PresenceMotion {
        initial: CARD_HIDDEN,
        animate: SHOWN,
        exit,
        transition: SPRING,
        delay: 0.0,
        exit_transition,
        exit_delay: 0.0,
    }
}

fn motion_of(should_reduce_motion: bool, motion: PresenceMotion) -> PresenceMotion {
    if should_reduce_motion {
        return STILL;
    }
    motion
}

fn leaving_of(state: &ChecklistState) -> Leaving {
    if state.view == View::Pill {
        return Leaving::Fold;
    }
    let is_all_done = state.done.len() == TOTAL;
    if is_all_done {
        return Leaving::Fade;
    }
    Leaving::Close
}

fn shows_card_of(view: View) -> bool {
    view == View::Card || view == View::Complete
}

fn faces_of(view: View) -> Vec<Face> {
    match view {
        View::Card | View::Complete => vec![Face::Card],
        View::Pill => vec![Face::Pill],
        View::Gone => Vec::new(),
    }
}

/// The state while the card is shown, and the last one it showed while it
/// leaves, as the leaving element of `AnimatePresence` keeps its props.
fn kept_state_of(current: ChecklistState, last: Option<&ChecklistState>) -> ChecklistState {
    if shows_card_of(current.view) {
        return current;
    }
    let Some(last) = last else {
        return current;
    };
    last.clone()
}

/// The step after this one, which opens when this one is done.
fn step_after(id: StepId) -> Option<StepId> {
    let index = STEPS.iter().position(|step| step.id == id)?;
    let next = STEPS.get(index + 1)?;
    Some(next.id)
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

/// The button of the current step when there is one, the first step
/// otherwise.
fn focus_guide(root: NodeRef<Div>) {
    request_animation_frame(move || {
        let action = element_in(root, "[data-step-cta]");
        let first_row = element_in(root, "[data-step-row]");
        let target = action.or(first_row);
        focus_element(target);
    });
}

/// The card, popping out of the flow as it leaves.
#[component]
fn CardFace(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    state: Signal<ChecklistState>,
    pressed: Signal<Option<&'static str>>,
    on_toggle: Callback<StepId>,
    on_toggle_how_to: Callback<StepId>,
    on_complete: Callback<StepId>,
    on_snooze: Callback<()>,
    on_dismiss: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let shown = Memo::new(move |last: Option<&ChecklistState>| kept_state_of(state.get(), last));
    view! {
        <section
            aria-label="Setup guide"
            class="surface-raised pointer-events-auto w-full origin-bottom-right rounded-xl @md:w-[22rem]"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <ChecklistCard
                state=shown
                pressed=pressed
                on_toggle=on_toggle
                on_toggle_how_to=on_toggle_how_to
                on_complete=on_complete
                on_snooze=on_snooze
                on_dismiss=on_dismiss
            />
        </section>
    }
}

/// The pill the card folds into when snoozed.
#[component]
fn PillFace(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    done_count: Signal<usize>,
    is_pressed: Signal<bool>,
    on_resume: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let label = move || {
        format!(
            "Open the setup guide: {} of {TOTAL} steps done",
            done_count.get()
        )
    };
    let class = move || cn(&[PILL_CLASS, pressed_quiet_of(is_pressed.get())]);
    view! {
        <button
            type="button"
            data-pill="true"
            aria-label=label
            on:click=move |_| on_resume.run(())
            class=class
            style=move || presence.style()
            node_ref=presence.node()
        >
            <ProgressRing done=done_count total=TOTAL size=ProgressRingSize::Sm />
            "Setup"
            <span class="text-muted-foreground tabular-nums">
                {move || done_count.get()}
                " of "
                {TOTAL}
            </span>
        </button>
    }
}

/// A workspace on its first day, with a setup guide in the corner: five
/// steps done in order, each opening the next, a how-to under some, a pill
/// it folds into when snoozed and a short message once every step is done.
#[component]
pub fn Onboarding01() -> impl IntoView {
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
    let should_reduce_motion = use_prefers_reduced_motion();
    let guide_motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let done_count = Signal::derive(move || state.with(|state| state.done.len()));
    let is_put_away = Signal::derive(move || state.with(|state| state.view == View::Gone));
    let guide = use_presence(is_put_away, guide_motion);
    let faces = Signal::derive(move || state.with(|state| faces_of(state.view)));
    let face_rows = use_presence_list(faces, |face: &Face| *face, PresenceMode::PopLayout);
    let card_motion = Signal::derive(move || {
        let leaving = state.with(leaving_of);
        let motion = card_motion_of(leaving);
        motion_of(should_reduce_motion.get(), motion)
    });
    let pill_motion = Signal::derive(move || motion_of(should_reduce_motion.get(), PILL));
    let is_pill_pressed = Signal::derive(move || pressed.get() == Some("pill"));
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        let message = spoken_unless(is_autoplaying.get(), &spoken);
        message.to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());

    // The message leaves on its own: a focus that sat on it goes to the
    // button that brings the guide back.
    let fade_completion = move || {
        let had_focus = has_focus_in(root, "[data-complete]");
        act.run(ChecklistAction::CompletionFaded(Source::Person));
        if had_focus {
            focus_later(root, String::from("[data-setup-guide]"));
        }
    };
    // The button that was pressed folds away with its step, so the focus
    // goes to the button of the next one.
    let complete = Callback::new(move |id: StepId| {
        let next_id = step_after(id);
        act.run(ChecklistAction::StepCompleted(id, Source::Person));
        let Some(next_id) = next_id else {
            focus_later(root, String::from("[data-complete]"));
            timeouts.schedule(fade_completion, COMPLETE_FOR_MS);
            return;
        };
        let selector = format!("[data-step-cta=\"{next_id}\"]");
        focus_later(root, selector);
    });
    let toggle = Callback::new(move |id: StepId| act.run(ChecklistAction::StepToggled(id)));
    let toggle_how_to = Callback::new(move |id: StepId| act.run(ChecklistAction::HowToToggled(id)));
    let snooze = Callback::new(move |_: ()| {
        act.run(ChecklistAction::Snoozed);
        focus_later(root, String::from("[data-pill]"));
    });
    let resume = Callback::new(move |_: ()| {
        act.run(ChecklistAction::Resumed);
        focus_guide(root);
    });
    let dismiss = Callback::new(move |_: ()| {
        act.run(ChecklistAction::Dismissed);
        focus_later(root, String::from("[data-setup-guide]"));
    });
    // A message that waits to fade belongs to the round it came up in.
    let replay = Callback::new(move |_: ()| {
        timeouts.clear_all();
        restart.run(());
    });

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=root
                class="bg-background text-foreground @container relative flex min-h-dvh w-full flex-col"
            >
                <header class="flex h-14 shrink-0 items-center gap-2.5 px-4">
                    <CompanyMark seed=WORKSPACE_NAME.to_string() size=CompanyMarkSize::Lg />
                    <p class="min-w-0 flex-1 truncate text-sm font-medium">{WORKSPACE_NAME}</p>
                    <ReplayButton is_shown=can_replay on_replay=replay label="Replay" />
                    <Show when=move || guide.is_mounted()>
                        <span class="inline-flex" style=move || guide.style() node_ref=guide.node()>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                attr:data-setup-guide="true"
                                on_click=move |_| resume.run(())
                            >
                                "Setup guide"
                                <span class="text-muted-foreground tabular-nums">
                                    {move || done_count.get()}
                                    " of "
                                    {TOTAL}
                                </span>
                            </Button>
                        </span>
                    </Show>
                </header>

                <main class="flex flex-1 flex-col gap-4 p-4 pt-2 @md:px-6">
                    <h1 class="text-lg font-semibold">"Home"</h1>
                    <div class="hairline-border border-foreground/20 flex flex-col items-start gap-2 rounded-xl border-dashed p-5">
                        <span
                            aria-hidden="true"
                            class="keycap-3d text-muted-foreground mb-1 inline-flex size-10 items-center justify-center rounded-lg"
                        >
                            <InboxIcon class="size-5" />
                        </span>
                        <p class="text-sm font-medium">"No agent has run yet"</p>
                        <p class="text-muted-foreground max-w-sm text-[13px] leading-relaxed text-pretty">
                            "Runs, requests and results show up on this page once your first agent has done its first job"
                        </p>
                    </div>
                </main>

                <div class="pointer-events-none absolute inset-x-3 bottom-3 z-10 flex justify-end @md:inset-x-auto @md:end-4 @md:bottom-4">
                    <For each=move || face_rows.rows() key=|row| row.key let:row>
                        {match row.key {
                            Face::Card => view! {
                                <CardFace
                                    presence=row.presence
                                    motion=card_motion
                                    state=state
                                    pressed=pressed
                                    on_toggle=toggle
                                    on_toggle_how_to=toggle_how_to
                                    on_complete=complete
                                    on_snooze=snooze
                                    on_dismiss=dismiss
                                />
                            }
                            .into_any(),
                            Face::Pill => view! {
                                <PillFace
                                    presence=row.presence
                                    motion=pill_motion
                                    done_count=done_count
                                    is_pressed=is_pill_pressed
                                    on_resume=resume
                                />
                            }
                            .into_any(),
                        }}
                    </For>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
    .into_any()
}

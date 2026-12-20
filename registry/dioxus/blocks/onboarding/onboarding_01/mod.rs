pub mod calm_check;
pub mod checklist_card;
pub mod data;
pub mod progress_ring;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::InboxIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

/// The button of the current step when there is one, the first step
/// otherwise.
const FOCUS_GUIDE: &str = r#"
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"]`);
  const action = root?.querySelector("[data-step-cta]");
  const firstRow = root?.querySelector("[data-step-row]");
  (action ?? firstRow)?.focus();
});
"#;

/// A focus that sat on the closing message goes to the button that brings
/// the guide back, once the message has gone.
const FOCUS_GUIDE_BUTTON_IF_ON_MESSAGE: &str = r#"
const root = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"]`);
const completion = root?.querySelector("[data-complete]");
if (completion != null && completion === document.activeElement) {
  requestAnimationFrame(() => root.querySelector("[data-setup-guide]")?.focus());
}
"#;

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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

/// The card, popping out of the flow as it leaves.
#[component]
fn CardFace(
    presence: PresenceRow,
    motion: PresenceMotion,
    state: ChecklistState,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<StepId>,
    on_toggle_how_to: EventHandler<StepId>,
    on_complete: EventHandler<StepId>,
    on_snooze: EventHandler<()>,
    on_dismiss: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let mut kept = use_hook(|| CopyValue::new(state.clone()));
    let last = kept.cloned();
    let shown = kept_state_of(state, Some(&last));
    kept.set(shown.clone());
    rsx! {
        section {
            "aria-label": "Setup guide",
            class: "surface-raised pointer-events-auto w-full origin-bottom-right rounded-xl @md:w-[22rem]",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            ChecklistCard {
                state: shown,
                pressed,
                on_toggle,
                on_toggle_how_to,
                on_complete,
                on_snooze,
                on_dismiss,
            }
        }
    }
}

/// The pill the card folds into when snoozed.
#[component]
fn PillFace(
    presence: PresenceRow,
    motion: PresenceMotion,
    done_count: usize,
    is_pressed: bool,
    on_resume: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let label = format!("Open the setup guide: {done_count} of {TOTAL} steps done");
    let class = cn(&[PILL_CLASS, pressed_quiet_of(is_pressed)]);
    rsx! {
        button {
            r#type: "button",
            "data-pill": "true",
            "aria-label": label,
            onclick: move |_| on_resume.call(()),
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            ProgressRing { done: done_count, total: TOTAL, size: ProgressRingSize::Sm }
            "Setup"
            span { class: "text-muted-foreground tabular-nums", "{done_count} of {TOTAL}" }
        }
    }
}

/// A workspace on its first day, with a setup guide in the corner: five
/// steps done in order, each opening the next, a how-to under some, a pill
/// it folds into when snoozed and a short message once every step is done.
#[component]
pub fn Onboarding01() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let done_count = state.done.len();
    let is_put_away = state.view == View::Gone;
    let guide_motion = rise_presence_of(should_reduce_motion());
    let guide = use_presence(is_put_away, guide_motion);
    let faces = faces_of(state.view);
    let face_list = use_presence_list(&faces, |face: &Face| *face, PresenceMode::PopLayout);
    let face_rows = face_list.rows();
    let leaving = leaving_of(&state);
    let card_motion = motion_of(should_reduce_motion(), card_motion_of(leaving));
    let pill_motion = motion_of(should_reduce_motion(), PILL);
    let is_pill_pressed = pressed == Some("pill");
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;

    // The message leaves on its own: a focus that sat on it goes to the
    // button that brings the guide back.
    let fade_completion = move || {
        run_in_block(FOCUS_GUIDE_BUTTON_IF_ON_MESSAGE, session.mark());
        session.act(ChecklistAction::CompletionFaded(Source::Person));
    };
    // The button that was pressed folds away with its step, so the focus
    // goes to the button of the next one.
    let complete = move |id: StepId| {
        let next_id = step_after(id);
        session.act(ChecklistAction::StepCompleted(id, Source::Person));
        let Some(next_id) = next_id else {
            focus_later(session.mark(), "[data-complete]");
            timeouts.schedule(fade_completion, COMPLETE_FOR_MS);
            return;
        };
        let selector = format!("[data-step-cta=\"{next_id}\"]");
        focus_later(session.mark(), &selector);
    };
    let toggle = move |id: StepId| session.act(ChecklistAction::StepToggled(id));
    let toggle_how_to = move |id: StepId| session.act(ChecklistAction::HowToToggled(id));
    let snooze = move |_: ()| {
        session.act(ChecklistAction::Snoozed);
        focus_later(session.mark(), "[data-pill]");
    };
    let resume = move |_: ()| {
        session.act(ChecklistAction::Resumed);
        run_in_block(FOCUS_GUIDE, session.mark());
    };
    let dismiss = move |_: ()| {
        session.act(ChecklistAction::Dismissed);
        focus_later(session.mark(), "[data-setup-guide]");
    };
    // A message that waits to fade belongs to the round it came up in.
    let replay = move |_: ()| {
        timeouts.clear_all();
        session.restart();
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container relative flex min-h-dvh w-full flex-col",
                header { class: "flex h-14 shrink-0 items-center gap-2.5 px-4",
                    CompanyMark { seed: WORKSPACE_NAME, size: CompanyMarkSize::Lg }
                    p { class: "min-w-0 flex-1 truncate text-sm font-medium", "{WORKSPACE_NAME}" }
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay: replay,
                        label: "Replay",
                    }
                    if guide.is_mounted() {
                        span {
                            class: "inline-flex",
                            style: guide.style(),
                            "data-ndekoui-presence": guide.mark(),
                            onmounted: move |event| guide.on_mounted(event),
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                "data-setup-guide": "true",
                                onclick: move |_| resume(()),
                                "Setup guide"
                                span { class: "text-muted-foreground tabular-nums",
                                    "{done_count} of {TOTAL}"
                                }
                            }
                        }
                    }
                }

                main { class: "flex flex-1 flex-col gap-4 p-4 pt-2 @md:px-6",
                    h1 { class: "text-lg font-semibold", "Home" }
                    div { class: "hairline-border border-foreground/20 flex flex-col items-start gap-2 rounded-xl border-dashed p-5",
                        span {
                            "aria-hidden": "true",
                            class: "keycap-3d text-muted-foreground mb-1 inline-flex size-10 items-center justify-center rounded-lg",
                            InboxIcon { class: "size-5" }
                        }
                        p { class: "text-sm font-medium", "No agent has run yet" }
                        p { class: "text-muted-foreground max-w-sm text-[13px] leading-relaxed text-pretty",
                            "Runs, requests and results show up on this page once your first agent has done its first job"
                        }
                    }
                }

                div { class: "pointer-events-none absolute inset-x-3 bottom-3 z-10 flex justify-end @md:inset-x-auto @md:end-4 @md:bottom-4",
                    for row in face_rows {
                        if row.key == Face::Card {
                            CardFace {
                                key: "{row.key:?}",
                                presence: row.presence,
                                motion: card_motion,
                                state: state.clone(),
                                pressed,
                                on_toggle: toggle,
                                on_toggle_how_to: toggle_how_to,
                                on_complete: complete,
                                on_snooze: snooze,
                                on_dismiss: dismiss,
                            }
                        } else {
                            PillFace {
                                key: "{row.key:?}",
                                presence: row.presence,
                                motion: pill_motion,
                                done_count,
                                is_pressed: is_pill_pressed,
                                on_resume: resume,
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}

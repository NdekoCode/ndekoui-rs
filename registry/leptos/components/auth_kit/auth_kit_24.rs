use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BotIcon, HandIcon};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, ErrorPresence, StepSwap};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const HOLD_MS: u64 = 2000;

const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

const EARLY: &str = "Almost. Keep holding until the button is full";

const ANSWERS: [&str; 3] = ["Harbor", "Heron", "Hammer"];

const RIGHT_ANSWER: &str = "Heron";

const HOLD_BUTTON: &str = "h-12 w-full touch-manipulation select-none [-webkit-touch-callout:none]";

const HOLD_CONTENT: &str = "flex items-center justify-center gap-2";

const FILL_LAYER: &str = "bg-primary text-primary-foreground pointer-events-none absolute inset-0 flex items-center justify-center gap-2 rounded-[inherit]";

const FILL_BY_CLIP: &str = "[clip-path:inset(0_100%_0_0)] transition-[clip-path] duration-200 ease-(--ease-out-strong) group-data-filled/button:[clip-path:inset(0)] group-data-filled/button:duration-2000 group-data-filled/button:ease-linear";

const FILL_BY_FADE: &str = "opacity-0 transition-opacity duration-200 ease-(--ease-out-strong) group-data-filled/button:opacity-100 group-data-filled/button:duration-2000 group-data-filled/button:ease-linear";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Hold,
    Question,
    Verified,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Hold => "hold",
        Step::Question => "question",
        Step::Verified => "verified",
    }
}

fn fill_motion_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return FILL_BY_FADE;
    }
    FILL_BY_CLIP
}

fn filled_mark_of(is_filled: bool) -> Option<&'static str> {
    is_filled.then_some("true")
}

fn is_hold_key(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    HOLD_KEYS.contains(&key.as_str())
}

#[component]
fn HoldButton(
    #[prop(into)] on_held: Callback<()>,
    #[prop(into)] on_early: Callback<()>,
) -> impl IntoView {
    let is_holding = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let finish = move || {
        is_holding.set(false);
        on_held.run(());
    };
    use_after(move || is_holding.get(), HOLD_MS, finish);

    let release = move || {
        let was_holding = is_holding.get_untracked();
        if !was_holding {
            return;
        }
        is_holding.set(false);
        on_early.run(());
    };
    let press_pointer = move |event: ev::PointerEvent| {
        let is_primary_button = event.button() == 0;
        if is_primary_button {
            is_holding.set(true);
        }
    };
    let press_key = move |event: ev::KeyboardEvent| {
        if !is_hold_key(&event) {
            return;
        }
        event.prevent_default();
        if event.repeat() {
            return;
        }
        is_holding.set(true);
    };
    let release_key = move |event: ev::KeyboardEvent| {
        if is_hold_key(&event) {
            release();
        }
    };
    let prevent_context_menu = move |event: ev::MouseEvent| event.prevent_default();
    let fill_class = move || {
        let fill_motion = fill_motion_of(should_reduce_motion.get());
        cn(&[FILL_LAYER, fill_motion])
    };
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Outline
            size=ButtonSize::Lg
            class=HOLD_BUTTON
            attr:data-filled=move || filled_mark_of(is_holding.get())
            on_pointer_down=press_pointer
            on_key_down=press_key
            on_key_up=release_key
            on:pointerup=move |_| release()
            on:pointerleave=move |_| release()
            on:pointercancel=move |_| release()
            on:blur=move |_| release()
            on:contextmenu=prevent_context_menu
        >
            <span class=HOLD_CONTENT>
                <HandIcon />
                "Press and hold"
            </span>
            <span aria-hidden="true" class=fill_class>
                <HandIcon />
                "Press and hold"
            </span>
        </Button>
    }
}

#[component]
pub fn AuthKit24() -> impl IntoView {
    let step = RwSignal::new(Step::Hold);
    let problem = RwSignal::new(None::<String>);
    let open = move |next: Step| {
        problem.set(None);
        step.set(next);
    };
    let pick = move |answer: &'static str| {
        if answer == RIGHT_ANSWER {
            open(Step::Verified);
            return;
        }
        let text = format!("{answer} is not a bird. Pick another word");
        problem.set(Some(text));
    };

    let hold_step = move || {
        view! {
            <AuthHead mark=|| view! { <AuthMark><BotIcon /></AuthMark> } title="One quick check">
                "Hold the button for two seconds. A finger, a mouse, the space bar or Enter all work."
            </AuthHead>
            <div>
                <HoldButton
                    on_held=move |_: ()| open(Step::Verified)
                    on_early=move |_: ()| problem.set(Some(EARLY.to_string()))
                />
                <div role="status">
                    <ErrorPresence error=problem />
                </div>
            </div>
            <StepAction is_quiet=true on_action=move |_: ()| open(Step::Question)>
                "I cannot hold a button"
            </StepAction>
        }
        .into_any()
    };
    let question_step = move || {
        let answers = ANSWERS.into_iter().map(|answer| {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Lg
                    on_click=move |_: ev::MouseEvent| pick(answer)
                >
                    {answer}
                </Button>
            }
        });
        view! {
            <AuthHead title="Which one is a bird">
                "Pick one word instead of holding the button."
            </AuthHead>
            <div>
                <div role="group" aria-label="Answers" class="grid gap-2 sm:grid-cols-3">
                    {answers.collect_view()}
                </div>
                <div role="status">
                    <ErrorPresence error=problem />
                </div>
            </div>
            <StepAction is_quiet=true on_action=move |_: ()| open(Step::Hold)>
                "Back to the button"
            </StepAction>
        }
        .into_any()
    };
    let verified_step = move || {
        view! {
            <DoneStep
                title="Thank you, you are through"
                action="Check again"
                on_action=move |_: ()| open(Step::Hold)
            >
                "We look at how the check was done, never at who you are."
            </DoneStep>
        }
        .into_any()
    };
    let shown_step = move || match step.get() {
        Step::Hold => hold_step(),
        Step::Question => question_step(),
        Step::Verified => verified_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}

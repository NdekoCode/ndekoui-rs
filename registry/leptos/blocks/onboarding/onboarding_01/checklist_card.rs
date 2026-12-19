use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, LockIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};

use super::calm_check::CalmCheck;
use super::data::{STEPS, SetupStep, StepId, WORKSPACE_NAME};
use super::progress_ring::ProgressRing;
use super::session::{ChecklistState, StepStatus, TOTAL, View, status_of};

const NUMBER: &str = "inline-flex size-[18px] items-center justify-center rounded-full text-[11px] leading-none font-medium tabular-nums";

const ROW: &str = "focus-visible:ring-ring/25 flex h-10 w-full items-center gap-2.5 rounded-lg px-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const HOW_TO_TOGGLE: &str = "text-primary-ink focus-visible:ring-ring/25 -mx-1 flex h-6 w-fit cursor-pointer items-center gap-1 rounded-sm px-1 text-xs font-medium outline-none transition-[background-color,scale] duration-150 hover:bg-foreground/[0.05] focus-visible:ring-[3px]";

const ROW_CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-[rotate] duration-200 ease-(--ease-out-strong)";

const HOW_TO_CHEVRON: &str = "size-3.5 transition-[rotate] duration-200 ease-(--ease-out-strong)";

const REVEAL: &str =
    "grid transition-[grid-template-rows,opacity] duration-300 ease-(--ease-out-strong)";

fn row_tone_of(status: StepStatus) -> &'static str {
    if status == StepStatus::Locked {
        return "text-muted-foreground cursor-not-allowed";
    }
    "hover:bg-foreground/[0.04] cursor-pointer"
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn steps_left_line_of(left: usize) -> String {
    if left == 0 {
        return String::from("Every step is done");
    }
    if left == 1 {
        return String::from("1 step left");
    }
    format!("{left} steps left")
}

fn status_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Done => "done",
        StepStatus::Current => "current",
        StepStatus::Locked => "locked",
    }
}

/// Whether the demonstration holds down the control `prefix-id`.
fn is_pressed_as(pressed: Option<&str>, prefix: &str, id: StepId) -> bool {
    let Some(pressed) = pressed else {
        return false;
    };
    let control = format!("{prefix}-{id}");
    pressed == control
}

fn rows_of(is_open: bool) -> &'static str {
    if is_open {
        return "grid-rows-[1fr] opacity-100";
    }
    "grid-rows-[0fr] opacity-0"
}

fn mark_view_of(status: StepStatus, number: usize, starts_at_rest: bool) -> AnyView {
    match status {
        StepStatus::Done => view! {
            <DrawnCheck
                tone=DrawnCheckTone::Success
                entrance=DrawnCheckEntrance::Draw
                pace=DrawnCheckPace::Calm
                starts_at_rest=starts_at_rest
            />
        }
        .into_any(),
        StepStatus::Current => {
            let class = cn(&[NUMBER, "bg-primary text-primary-foreground"]);
            view! { <span class=class>{number}</span> }.into_any()
        }
        StepStatus::Locked => {
            let class = cn(&[NUMBER, "bg-foreground/[0.06] text-muted-foreground"]);
            view! { <span class=class>{number}</span> }.into_any()
        }
    }
}

/// The number becomes a check when the step is done. Steps that are done
/// when the mark first draws show their check at once, as inside
/// `AnimatePresence initial={false}`.
#[component]
fn StepMark(status: Signal<StepStatus>, number: usize) -> impl IntoView {
    // Effects run after mount, and never on the server.
    let has_rendered = StoredValue::new(false);
    Effect::new(move |_| has_rendered.set_value(true));
    let swap_key = Signal::derive(move || {
        let word = status_word_of(status.get());
        word.to_string()
    });
    let mark = move || {
        let starts_at_rest = !has_rendered.get_value();
        mark_view_of(status.get(), number, starts_at_rest)
    };
    view! {
        <Swap swap_key=swap_key class="size-[18px] shrink-0 justify-center">
            {mark}
        </Swap>
    }
}

fn how_to_line_of(line: &&'static str) -> impl IntoView {
    view! { <li class="ps-0.5">{*line}</li> }
}

/// The how-to of a step, folded under its toggle.
#[component]
fn HowTo(
    step_id: StepId,
    lines: &'static [&'static str],
    is_open: Signal<bool>,
    is_pressed: Signal<bool>,
    on_toggle: Callback<StepId>,
) -> impl IntoView {
    let how_to_id = use_id();
    let toggle_class = move || cn(&[HOW_TO_TOGGLE, pressed_quiet_of(is_pressed.get())]);
    let chevron_class = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[HOW_TO_CHEVRON, turn])
    });
    let is_expanded = move || is_open.get().to_string();
    let items = lines.iter().map(how_to_line_of).collect_view();
    view! {
        <div class="flex w-full flex-col">
            <button
                type="button"
                aria-expanded=is_expanded
                aria-controls=how_to_id.clone()
                on:click=move |_| on_toggle.run(step_id)
                class=toggle_class
            >
                "How it works"
                <ChevronDownIcon class=chevron_class />
            </button>
            <Fold open=is_open id=how_to_id>
                <ol class="text-muted-foreground flex list-decimal flex-col gap-1 ps-4 pt-1.5 text-xs leading-5 marker:tabular-nums">
                    {items}
                </ol>
            </Fold>
        </div>
    }
}

/// One step: its row opens a fold with what it asks, its how-to and, for
/// the current step, the button that does it.
#[component]
fn StepRow(
    step: &'static SetupStep,
    number: usize,
    state: Signal<ChecklistState>,
    pressed: Signal<Option<&'static str>>,
    on_toggle: Callback<StepId>,
    on_toggle_how_to: Callback<StepId>,
    on_complete: Callback<StepId>,
) -> impl IntoView {
    let body_id = use_id();
    let status = Signal::derive(move || state.with(|state| status_of(&state.done, step.id)));
    let is_open = Signal::derive(move || state.with(|state| state.open_id == Some(step.id)));
    let is_how_to_open =
        Signal::derive(move || state.with(|state| state.how_to_id == Some(step.id)));
    let is_locked = move || status.get() == StepStatus::Locked;
    let is_unlocked = move || !is_locked();
    let is_current = move || status.get() == StepStatus::Current;
    let row_class = move || cn(&[ROW, row_tone_of(status.get())]);
    let chevron_class = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[ROW_CHEVRON, turn])
    });
    let is_expanded = move || is_open.get().to_string();
    let is_how_to_pressed = Signal::derive(move || is_pressed_as(pressed.get(), "howto", step.id));
    let cta_class = Signal::derive(move || {
        let is_cta_pressed = is_pressed_as(pressed.get(), "cta", step.id);
        pressed_solid_of(is_cta_pressed).to_string()
    });
    let how_to = step.how_to.map(|lines| {
        view! {
            <HowTo
                step_id=step.id
                lines=lines
                is_open=is_how_to_open
                is_pressed=is_how_to_pressed
                on_toggle=on_toggle_how_to
            />
        }
    });
    let action = step.action.map(|label| {
        view! {
            <Show when=is_current>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    attr:data-step-cta=step.id
                    on_click=move |_| on_complete.run(step.id)
                    class=cta_class
                >
                    {label}
                </Button>
            </Show>
        }
    });
    view! {
        <li>
            <button
                type="button"
                data-step-row=step.id
                aria-expanded=is_expanded
                aria-controls=body_id.clone()
                disabled=is_locked
                on:click=move |_| on_toggle.run(step.id)
                class=row_class
            >
                <StepMark status=status number=number />
                <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{step.title}</span>
                <Show when=is_locked>
                    <LockIcon class="size-3.5 shrink-0" />
                    <span class="sr-only">"Locked"</span>
                </Show>
                <Show when=is_unlocked>
                    <ChevronDownIcon class=chevron_class />
                </Show>
            </button>
            <Fold open=is_open id=body_id>
                <div class="flex flex-col items-start gap-2.5 ps-[2.375rem] pe-2 pb-2.5">
                    <p class="text-muted-foreground text-xs leading-5 text-pretty">{step.detail}</p>
                    {how_to}
                    {action}
                </div>
            </Fold>
        </li>
    }
}

/// A part of the card that opens to the height of what it holds. The row of
/// a grid does it, so the steps inside keep folding at their own pace
/// without a second measure chasing them.
#[component]
fn Reveal(is_open: Signal<bool>, children: Children) -> impl IntoView {
    let class = move || cn(&[REVEAL, rows_of(is_open.get())]);
    let is_inert = move || !is_open.get();
    view! {
        <div class=class>
            <div inert=is_inert class="min-h-0 overflow-hidden">
                {children()}
            </div>
        </div>
    }
}

/// The card closes over its steps and opens on its closing message: it is
/// the same card, saying something shorter.
#[component]
pub fn ChecklistCard(
    #[prop(into)] state: Signal<ChecklistState>,
    pressed: Signal<Option<&'static str>>,
    on_toggle: Callback<StepId>,
    on_toggle_how_to: Callback<StepId>,
    on_complete: Callback<StepId>,
    on_snooze: Callback<()>,
    on_dismiss: Callback<()>,
) -> impl IntoView {
    let heading_id = use_id();
    let done_count = Memo::new(move |_| state.with(|state| state.done.len()));
    let is_complete = Signal::derive(move || state.with(|state| state.view == View::Complete));
    let is_listing = Signal::derive(move || !is_complete.get());
    let number_value = Signal::derive(move || done_count.get() as f64);
    let done_line = move || format!("{} of {TOTAL} steps done. ", done_count.get());
    let left_line = move || {
        let left = TOTAL - done_count.get();
        steps_left_line_of(left)
    };
    let snooze_class = Signal::derive(move || {
        let is_snooze_pressed = pressed.get() == Some("snooze");
        cn(&["text-muted-foreground", pressed_quiet_of(is_snooze_pressed)])
    });
    let rows = STEPS
        .iter()
        .enumerate()
        .map(|(index, step)| {
            view! {
                <StepRow
                    step=step
                    number=index + 1
                    state=state
                    pressed=pressed
                    on_toggle=on_toggle
                    on_toggle_how_to=on_toggle_how_to
                    on_complete=on_complete
                />
            }
        })
        .collect_view();
    view! {
        <Reveal is_open=is_complete>
            <Show when=move || is_complete.get()>
                <div data-complete="true" tabindex="-1" class="flex items-center gap-3 p-4 outline-none">
                    <CalmCheck />
                    <div class="flex min-w-0 flex-col gap-0.5">
                        <p class="text-sm font-medium">{WORKSPACE_NAME}" is set up"</p>
                        <p class="text-muted-foreground text-xs text-pretty">
                            "This guide stays under Setup guide in the top bar"
                        </p>
                    </div>
                </div>
            </Show>
        </Reveal>
        <Reveal is_open=is_listing>
            <header class="flex items-center gap-3 p-3.5 pb-2">
                <ProgressRing done=done_count total=TOTAL>
                    <MotionNumber value=number_value class="text-xs leading-none font-semibold" />
                </ProgressRing>
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <h2 id=heading_id.clone() class="truncate text-sm font-medium">
                        "Set up "
                        {WORKSPACE_NAME}
                    </h2>
                    <p class="text-muted-foreground text-xs tabular-nums">
                        <span class="sr-only">{done_line}</span>
                        {left_line}
                    </p>
                </div>
            </header>
            <ol aria-labelledby=heading_id class="flex flex-col px-1.5">
                {rows}
            </ol>
            <footer class="flex items-center justify-end gap-1 p-1.5 pt-1">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:data-snooze="true"
                    on_click=move |_| on_snooze.run(())
                    class=snooze_class
                >
                    "Snooze"
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_| on_dismiss.run(())
                    class="text-muted-foreground"
                >
                    "Dismiss"
                </Button>
            </footer>
        </Reveal>
    }
}

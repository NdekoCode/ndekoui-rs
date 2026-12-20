use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, LockIcon};
use ndekoui_dioxus::{cn, use_id};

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

/// A closed part is inert. Dioxus writes `inert="false"` for `false`, which
/// the browser reads as inert too, so an open part has no attribute at all.
fn inert_of(is_open: bool) -> Option<bool> {
    if is_open {
        return None;
    }
    Some(true)
}

fn mark_view_of(status: StepStatus, number: usize, starts_at_rest: bool) -> Element {
    match status {
        StepStatus::Done => rsx! {
            DrawnCheck {
                tone: DrawnCheckTone::Success,
                entrance: DrawnCheckEntrance::Draw,
                pace: DrawnCheckPace::Calm,
                starts_at_rest,
            }
        },
        StepStatus::Current => {
            let class = cn(&[NUMBER, "bg-primary text-primary-foreground"]);
            rsx! {
                span { class, "{number}" }
            }
        }
        StepStatus::Locked => {
            let class = cn(&[NUMBER, "bg-foreground/[0.06] text-muted-foreground"]);
            rsx! {
                span { class, "{number}" }
            }
        }
    }
}

/// The number becomes a check when the step is done. Steps that are done
/// when the mark first draws show their check at once, as inside
/// `AnimatePresence initial={false}`.
#[component]
fn StepMark(status: StepStatus, number: usize) -> Element {
    let mut has_rendered = use_hook(|| CopyValue::new(false));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || has_rendered.set(true));
    let starts_at_rest = !has_rendered.cloned();
    let swap_key = status_word_of(status);
    let mark = mark_view_of(status, number, starts_at_rest);
    rsx! {
        Swap { swap_key, class: "size-[18px] shrink-0 justify-center", {mark} }
    }
}

/// The how-to of a step, folded under its toggle.
#[component]
fn HowTo(
    step_id: StepId,
    lines: &'static [&'static str],
    is_open: bool,
    is_pressed: bool,
    on_toggle: EventHandler<StepId>,
) -> Element {
    let how_to_id = use_id();
    let toggle_class = cn(&[HOW_TO_TOGGLE, pressed_quiet_of(is_pressed)]);
    let chevron_class = cn(&[HOW_TO_CHEVRON, chevron_turn_of(is_open)]);
    rsx! {
        div { class: "flex w-full flex-col",
            button {
                r#type: "button",
                "aria-expanded": "{is_open}",
                "aria-controls": "{how_to_id}",
                onclick: move |_| on_toggle.call(step_id),
                class: toggle_class,
                "How it works"
                ChevronDownIcon { class: chevron_class }
            }
            Fold { open: is_open, id: how_to_id.clone(),
                ol { class: "text-muted-foreground flex list-decimal flex-col gap-1 ps-4 pt-1.5 text-xs leading-5 marker:tabular-nums",
                    for line in lines {
                        li { key: "{line}", class: "ps-0.5", "{line}" }
                    }
                }
            }
        }
    }
}

/// One step: its row opens a fold with what it asks, its how-to and, for
/// the current step, the button that does it.
#[component]
fn StepRow(
    step: &'static SetupStep,
    number: usize,
    status: StepStatus,
    is_open: bool,
    is_how_to_open: bool,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<StepId>,
    on_toggle_how_to: EventHandler<StepId>,
    on_complete: EventHandler<StepId>,
) -> Element {
    let body_id = use_id();
    let is_locked = status == StepStatus::Locked;
    let is_current = status == StepStatus::Current;
    let row_class = cn(&[ROW, row_tone_of(status)]);
    let chevron_class = cn(&[ROW_CHEVRON, chevron_turn_of(is_open)]);
    let is_how_to_pressed = is_pressed_as(pressed, "howto", step.id);
    let is_cta_pressed = is_pressed_as(pressed, "cta", step.id);
    rsx! {
        li {
            button {
                r#type: "button",
                "data-step-row": step.id,
                "aria-expanded": "{is_open}",
                "aria-controls": "{body_id}",
                disabled: is_locked,
                onclick: move |_| on_toggle.call(step.id),
                class: row_class,
                StepMark { status, number }
                span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{step.title}" }
                if is_locked {
                    LockIcon { class: "size-3.5 shrink-0" }
                    span { class: "sr-only", "Locked" }
                } else {
                    ChevronDownIcon { class: chevron_class }
                }
            }
            Fold { open: is_open, id: body_id.clone(),
                div { class: "flex flex-col items-start gap-2.5 ps-[2.375rem] pe-2 pb-2.5",
                    p { class: "text-muted-foreground text-xs leading-5 text-pretty",
                        "{step.detail}"
                    }
                    if let Some(lines) = step.how_to {
                        HowTo {
                            step_id: step.id,
                            lines,
                            is_open: is_how_to_open,
                            is_pressed: is_how_to_pressed,
                            on_toggle: on_toggle_how_to,
                        }
                    }
                    if let Some(label) = step.action {
                        if is_current {
                            Button {
                                r#type: "button",
                                size: ButtonSize::Sm,
                                "data-step-cta": step.id,
                                onclick: move |_| on_complete.call(step.id),
                                class: pressed_solid_of(is_cta_pressed),
                                "{label}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A part of the card that opens to the height of what it holds. The row of
/// a grid does it, so the steps inside keep folding at their own pace
/// without a second measure chasing them.
#[component]
fn Reveal(is_open: bool, children: Element) -> Element {
    let class = cn(&[REVEAL, rows_of(is_open)]);
    let inert = inert_of(is_open);
    rsx! {
        div { class,
            div { inert, class: "min-h-0 overflow-hidden", {children} }
        }
    }
}

/// The card closes over its steps and opens on its closing message: it is
/// the same card, saying something shorter.
#[component]
pub fn ChecklistCard(
    state: ChecklistState,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<StepId>,
    on_toggle_how_to: EventHandler<StepId>,
    on_complete: EventHandler<StepId>,
    on_snooze: EventHandler<()>,
    on_dismiss: EventHandler<()>,
) -> Element {
    let heading_id = use_id();
    let done_count = state.done.len();
    let left = TOTAL - done_count;
    let is_complete = state.view == View::Complete;
    let number_value = done_count as f64;
    let left_line = steps_left_line_of(left);
    let is_snooze_pressed = pressed == Some("snooze");
    let snooze_class = cn(&["text-muted-foreground", pressed_quiet_of(is_snooze_pressed)]);
    rsx! {
        Reveal { is_open: is_complete,
            if is_complete {
                div {
                    "data-complete": "true",
                    tabindex: "-1",
                    class: "flex items-center gap-3 p-4 outline-none",
                    CalmCheck {}
                    div { class: "flex min-w-0 flex-col gap-0.5",
                        p { class: "text-sm font-medium", "{WORKSPACE_NAME} is set up" }
                        p { class: "text-muted-foreground text-xs text-pretty",
                            "This guide stays under Setup guide in the top bar"
                        }
                    }
                }
            }
        }
        Reveal { is_open: !is_complete,
            header { class: "flex items-center gap-3 p-3.5 pb-2",
                ProgressRing { done: done_count, total: TOTAL,
                    MotionNumber {
                        value: number_value,
                        class: "text-xs leading-none font-semibold",
                    }
                }
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    h2 {
                        id: heading_id.clone(),
                        class: "truncate text-sm font-medium",
                        "Set up {WORKSPACE_NAME}"
                    }
                    p { class: "text-muted-foreground text-xs tabular-nums",
                        span { class: "sr-only", "{done_count} of {TOTAL} steps done. " }
                        "{left_line}"
                    }
                }
            }
            ol { "aria-labelledby": heading_id, class: "flex flex-col px-1.5",
                for (index, step) in STEPS.iter().enumerate() {
                    StepRow {
                        key: "{step.id}",
                        step,
                        number: index + 1,
                        status: status_of(&state.done, step.id),
                        is_open: state.open_id == Some(step.id),
                        is_how_to_open: state.how_to_id == Some(step.id),
                        pressed,
                        on_toggle,
                        on_toggle_how_to,
                        on_complete,
                    }
                }
            }
            footer { class: "flex items-center justify-end gap-1 p-1.5 pt-1",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "data-snooze": "true",
                    onclick: move |_| on_snooze.call(()),
                    class: snooze_class,
                    "Snooze"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_dismiss.call(()),
                    class: "text-muted-foreground",
                    "Dismiss"
                }
            }
        }
    }
}

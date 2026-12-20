use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};

use super::data::{Phase, PhaseId};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PhaseStatus {
    Done,
    Current,
    Upcoming,
}

const NUMBER: &str = "inline-flex size-[18px] items-center justify-center rounded-full text-[11px] leading-none font-medium tabular-nums";

const fn key_of(status: PhaseStatus) -> &'static str {
    match status {
        PhaseStatus::Done => "done",
        PhaseStatus::Current => "current",
        PhaseStatus::Upcoming => "upcoming",
    }
}

/// A summary that arrives after the first move fades in. Nothing fades when
/// the page loads.
fn arrival_of(has_moved: bool) -> &'static str {
    if has_moved {
        return "transition-opacity duration-300 starting:opacity-0";
    }
    ""
}

fn mark_view_of(status: PhaseStatus, number: usize, starts_at_rest: bool) -> Element {
    match status {
        PhaseStatus::Done => rsx! {
            DrawnCheck {
                tone: DrawnCheckTone::Success,
                entrance: DrawnCheckEntrance::Draw,
                pace: DrawnCheckPace::Calm,
                starts_at_rest,
            }
        },
        PhaseStatus::Current => {
            let class = cn(&[NUMBER, "bg-primary text-primary-foreground"]);
            rsx! {
                span { class, "{number}" }
            }
        }
        PhaseStatus::Upcoming => {
            let class = cn(&[NUMBER, "bg-foreground/[0.06] text-muted-foreground"]);
            rsx! {
                span { class, "{number}" }
            }
        }
    }
}

/// The number turns into a check that draws itself when its step is done.
/// A step done when the page loads shows its check at once.
#[component]
fn Marker(status: PhaseStatus, number: usize) -> Element {
    let mut has_rendered = use_hook(|| CopyValue::new(false));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || has_rendered.set(true));
    let starts_at_rest = !has_rendered.cloned();
    let swap_key = key_of(status);
    let mark = mark_view_of(status, number, starts_at_rest);
    rsx! {
        Swap { swap_key, class: "size-[18px] shrink-0 justify-center", {mark} }
    }
}

/// One step of the setup. Done, it folds into a single line that says what
/// it left behind, with the way back to it; current, it opens under its
/// heading; upcoming, it waits in the faint ink.
#[component]
pub fn PhaseRow(
    phase: &'static Phase,
    number: usize,
    status: PhaseStatus,
    /// The mark beside the step. The last step stays open on its result
    /// and shows its check once its run is over.
    marker: PhaseStatus,
    /// What a step that is done left behind, said in one line.
    summary: String,
    /// True once the session moved between steps at least once.
    has_moved: bool,
    on_edit: EventHandler<PhaseId>,
    /// What the step asks for, while it is the current one.
    body: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let is_done = status == PhaseStatus::Done;
    let is_current = status == PhaseStatus::Current;
    let is_upcoming = status == PhaseStatus::Upcoming;
    let presence = use_presence(is_current, motion);
    let summary_class = cn(&[
        "flex min-w-0 flex-1 items-baseline gap-2",
        arrival_of(has_moved),
    ]);

    rsx! {
        li { class: "flex flex-col",
            div { class: "flex min-h-10 items-center gap-3",
                Marker { status: marker, number }
                if is_done {
                    p { class: summary_class,
                        span { class: "text-muted-foreground shrink-0 text-xs",
                            span { class: "sr-only", "Done: " }
                            "{phase.label}"
                        }
                        span { class: "min-w-0 truncate text-[13px]", "{summary}" }
                    }
                }
                if is_current {
                    h2 {
                        "data-phase-heading": "true",
                        tabindex: "-1",
                        class: "focus-visible:ring-ring/25 min-w-0 flex-1 rounded-sm text-sm font-medium text-balance outline-none focus-visible:ring-[3px]",
                        span { class: "sr-only", "Current step: " }
                        "{phase.title}"
                    }
                }
                if is_upcoming {
                    p { class: "text-muted-foreground min-w-0 flex-1 truncate text-[13px]",
                        span { class: "sr-only", "Upcoming: " }
                        "{phase.title}"
                    }
                }
                if is_done {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        "aria-label": "Edit {phase.label}",
                        onclick: move |_| on_edit.call(phase.id),
                        class: "text-muted-foreground -me-1.5 shrink-0",
                        "Edit"
                    }
                }
            }
            if presence.is_mounted() {
                div {
                    class: "-mx-1 overflow-hidden px-1",
                    style: presence.style(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    div { class: "flex flex-col gap-4 pt-0.5 pb-4 @md:ps-[1.875rem]",
                        p { class: "text-muted-foreground text-xs leading-5 text-pretty",
                            "{phase.lead}"
                        }
                        {body}
                    }
                }
            }
        }
    }
}

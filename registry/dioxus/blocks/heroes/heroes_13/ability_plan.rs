use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::hold;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::data::{
    DAY_EVENTS, DAY_HOURS, DAY_START_HOUR, DayEvent, MOVED_REVIEW_START, NEW_EVENT, PLAN_NOTES,
};
use super::use_resting_state::use_resting_state;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlanStage {
    Calm,
    Clash,
    Moved,
}

const BLOCK: &str = "absolute flex flex-col justify-center rounded-lg px-2.5 text-xs transition-[translate,opacity] duration-500 ease-(--ease-out-strong) translate-y-[calc(var(--start)*3rem+0.125rem)] h-[calc(var(--hours)*3rem-0.25rem)]";

const BLOCK_ARRIVAL: &str = "starting:opacity-0 motion-safe:starting:translate-x-6 motion-safe:starting:translate-y-[calc(var(--start)*3rem+0.125rem)]";

const EVENT_LOOK: &str = "bg-foreground/[0.06] inset-x-0";

const CLASH_LOOK: &str = "bg-warning/10 text-warning-foreground";

const NEW_EVENT_LOOK: &str =
    "bg-info/10 text-info-foreground start-6 end-0 z-10 shadow-[0_1px_2px_rgb(0_0_0/0.06)]";

const CARD: &str = "bg-card hairline-ring ring-border flex w-full max-w-sm flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_32px_-16px_rgb(0_0_0/0.12)]";

const CLASH_AFTER_MS: f64 = 1500.0;

const MOVED_AFTER_MS: f64 = 1900.0;

const HOLD_MS: f64 = 3600.0;

const LOOP_AFTER_MS: f64 = 1200.0;

fn block_style_of(start: f64, hours: f64) -> String {
    format!("--start:{start};--hours:{hours}")
}

fn start_of(event: &DayEvent, stage: PlanStage) -> f64 {
    let is_review = event.id == "review";
    let has_moved = stage == PlanStage::Moved;
    if is_review && has_moved {
        return MOVED_REVIEW_START;
    }
    event.start
}

fn tone_of_stage(stage: PlanStage) -> StatusOrbTone {
    if stage == PlanStage::Clash {
        return StatusOrbTone::Warning;
    }
    StatusOrbTone::Success
}

fn note_of_stage(stage: PlanStage) -> &'static str {
    if stage == PlanStage::Clash {
        return PLAN_NOTES.overlap;
    }
    if stage == PlanStage::Moved {
        return PLAN_NOTES.moved;
    }
    PLAN_NOTES.calm
}

fn is_clashing(event: &DayEvent, stage: PlanStage) -> bool {
    let is_review = event.id == "review";
    is_review && stage == PlanStage::Clash
}

fn clash_look_of(has_clash: bool) -> &'static str {
    if has_clash {
        return CLASH_LOOK;
    }
    ""
}

#[component]
fn EventBlock(index: usize, stage: PlanStage) -> Element {
    let event = &DAY_EVENTS[index];
    let start = start_of(event, stage);
    let style = block_style_of(start, event.hours);
    let has_clash = is_clashing(event, stage);
    let classes = cn(&[BLOCK, EVENT_LOOK, clash_look_of(has_clash)]);

    rsx! {
        li { style, class: classes,
            span { class: "truncate font-medium", "{event.title}" }
            span { class: "text-muted-foreground tabular-nums", "{event.time_label}" }
        }
    }
}

#[component]
fn NewEventBlock() -> Element {
    let style = block_style_of(NEW_EVENT.start, NEW_EVENT.hours);
    let classes = cn(&[BLOCK, BLOCK_ARRIVAL, NEW_EVENT_LOOK]);

    rsx! {
        li { style, class: classes,
            span { class: "truncate font-medium", "{NEW_EVENT.title}" }
            span { class: "tabular-nums", "{NEW_EVENT.time_label}" }
        }
    }
}

/// A sample day: a new event lands on top of another one, and the one that
/// can move moves.
#[component]
pub fn PlanDemo() -> Element {
    let mut stage = use_signal(|| PlanStage::Calm);
    let steps = vec![
        AutoplayStep::new(CLASH_AFTER_MS, move || stage.set(PlanStage::Clash)),
        AutoplayStep::new(MOVED_AFTER_MS, move || stage.set(PlanStage::Moved)),
        AutoplayStep::new(HOLD_MS, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || stage.set(PlanStage::Calm));
    let autoplay = use_autoplay(steps, options);
    let is_handed_over = use_memo(move || !autoplay.is_autoplaying());
    use_resting_state(is_handed_over.into(), PlanStage::Moved, stage);
    let kept = use_kept_height();
    let current = stage();
    let has_new_event = current != PlanStage::Calm;
    let note = note_of_stage(current);
    let tone = tone_of_stage(current);
    let has_clash = current == PlanStage::Clash;
    let hour_labels: Vec<String> = (0..DAY_HOURS)
        .map(|index| format!("{}:00", DAY_START_HOUR + index))
        .collect();
    let day_height = format!("height:{}rem", DAY_HOURS * 3);

    rsx! {
        div {
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            role: "img",
            aria_label: "A sample day where a new event lands on top of another one and Murmura moves the one that can move",
            class: CARD,
            div { class: "flex items-center justify-between gap-3 px-1 pt-1",
                p { class: "text-muted-foreground text-xs font-medium", "Thursday" }
                if has_clash {
                    Chip { color: "var(--warning)", "Overlap" }
                }
            }
            div { class: "flex gap-3",
                ol { class: "text-muted-foreground flex w-9 shrink-0 flex-col text-xs tabular-nums",
                    for label in hour_labels {
                        li { key: "{label}", class: "h-12", "{label}" }
                    }
                }
                ul { style: day_height, class: "relative min-w-0 flex-1",
                    for (index, event) in DAY_EVENTS.iter().enumerate() {
                        EventBlock { key: "{event.id}", index, stage: current }
                    }
                    if has_new_event {
                        NewEventBlock {}
                    }
                }
            }
            p { class: "bg-foreground/[0.04] flex min-h-10 items-center gap-2.5 rounded-lg px-2.5 py-2 text-[13px]",
                StatusOrb { tone, size: StatusOrbSize::Sm }
                Swap { swap_key: note, class: "min-w-0 text-start", "{note}" }
            }
        }
    }
}

use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon, RotateCcwIcon};

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::panel::{HINT, Meter, PICK, PanelCard, use_steps};

const TICK_MS: u64 = 140;

const LAST_STEP: usize = 60;

const STEPS_PER_EPOCH: usize = 12;

const EPOCHS: usize = LAST_STEP / STEPS_PER_EPOCH;

const BEST_STEP: f64 = 38.0;

const PLOT_WIDTH: f64 = 600.0;

const PLOT_HEIGHT: f64 = 180.0;

const TOP_LOSS: f64 = 2.4;

const VIEW_BOX: &str = "0 0 600 180";

const TRAIN_LINE: &str = "fill:none;stroke:var(--series-1);stroke-width:2";

const CHECK_LINE: &str = "fill:none;stroke:var(--series-3);stroke-width:2;stroke-dasharray:5 4";

const DOT: &str = "size-2 rounded-full";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    Training,
    Check,
}

fn wobble_of(step: usize) -> f64 {
    let folded = (step * 37) % 11;
    let centred = folded as f64 - 5.0;
    centred / 90.0
}

fn loss_at(line: Line, step: usize) -> f64 {
    let position = step as f64;
    let decay = (-position / 14.0).exp();
    match line {
        Line::Training => 0.28 + 1.9 * decay + wobble_of(step),
        Line::Check => {
            let distance = (position - BEST_STEP).max(0.0);
            0.46 + 1.75 * decay + distance * 0.011
        }
    }
}

fn point_of(line: Line, step: usize) -> (f64, f64) {
    let share = step as f64 / LAST_STEP as f64;
    let height = loss_at(line, step) / TOP_LOSS;
    let x = share * PLOT_WIDTH;
    let y = PLOT_HEIGHT - height * PLOT_HEIGHT;
    (x, y)
}

fn points_of(line: Line, step: usize) -> String {
    let mut points = Vec::new();
    for index in 0..=step {
        let (x, y) = point_of(line, index);
        points.push(format!("{x:.1},{y:.1}"));
    }
    points.join(" ")
}

fn epoch_of(step: usize) -> usize {
    let epoch = step / STEPS_PER_EPOCH + 1;
    epoch.min(EPOCHS)
}

fn checkpoints_of(step: usize) -> Vec<usize> {
    let finished = step / STEPS_PER_EPOCH;
    (1..=finished).collect()
}

fn check_loss_of(epoch: usize) -> f64 {
    loss_at(Line::Check, epoch * STEPS_PER_EPOCH)
}

fn checkpoint_label_of(epoch: usize) -> String {
    let loss = check_loss_of(epoch);
    format!("Loss {loss:.2}")
}

fn best_epoch_of(step: usize) -> Option<usize> {
    let checkpoints = checkpoints_of(step);
    checkpoints.into_iter().min_by(|left, right| {
        let left_loss = check_loss_of(*left);
        let right_loss = check_loss_of(*right);
        left_loss.total_cmp(&right_loss)
    })
}

fn status_of(step: usize, is_running: bool) -> &'static str {
    if step >= LAST_STEP {
        return "Finished";
    }
    if is_running {
        return "Training";
    }
    if step == 0 {
        return "Ready";
    }
    "Paused"
}

fn status_variant_of(step: usize, is_running: bool) -> BadgeVariant {
    if step >= LAST_STEP {
        return BadgeVariant::Success;
    }
    if is_running {
        return BadgeVariant::Info;
    }
    BadgeVariant::Secondary
}

fn progress_line_of(step: usize) -> String {
    let epoch = epoch_of(step);
    format!("Pass {epoch} of {EPOCHS}, step {step} of {LAST_STEP}")
}

fn progress_of(step: usize) -> f64 {
    let share = step as f64 / LAST_STEP as f64;
    share * 100.0
}

fn loss_label_of(line: Line, step: usize) -> String {
    let loss = loss_at(line, step);
    format!("{loss:.2}")
}

fn chart_label_of(step: usize) -> String {
    let training = loss_label_of(Line::Training, step);
    let check = loss_label_of(Line::Check, step);
    format!("Loss after {step} steps: {training} on training rows, {check} on check rows")
}

fn checkpoint_class_of(is_picked: bool) -> String {
    let base = "flex flex-col gap-0.5 px-3 py-2 text-[13px]";
    if is_picked {
        return cn(&[PICK, base, "bg-primary/[0.08]"]);
    }
    cn(&[
        PICK,
        base,
        "bg-foreground/[0.03] hover:bg-foreground/[0.05]",
    ])
}

fn action_label_of(step: usize, is_running: bool) -> &'static str {
    if is_running {
        return "Pause";
    }
    if step == 0 {
        return "Start training";
    }
    if step >= LAST_STEP {
        return "Train again";
    }
    "Resume"
}

fn advice_of(step: usize, picked: Option<usize>) -> String {
    let Some(best) = best_epoch_of(step) else {
        return "A checkpoint is saved after each pass over the data.".to_string();
    };
    let is_past_best = step > best * STEPS_PER_EPOCH + STEPS_PER_EPOCH;
    let chosen = picked.unwrap_or(best);
    if is_past_best {
        return format!(
            "Checkpoint {chosen} is selected. Loss on check rows rises after pass {best}."
        );
    }
    format!("Checkpoint {chosen} is selected.")
}

#[component]
pub fn AiStudio06() -> Element {
    let mut step = use_signal(|| 0_usize);
    let mut is_running = use_signal(|| false);
    let mut picked = use_signal(|| None::<usize>);
    let current = step();
    let running = is_running();
    let best = best_epoch_of(current);
    let selected = picked().or(best);

    use_steps(is_running, TICK_MS, move || {
        let next = *step.peek() + 1;
        step.set(next);
        if next >= LAST_STEP {
            is_running.set(false);
        }
    });

    let toggle = move |_| {
        if *is_running.peek() {
            is_running.set(false);
            return;
        }
        if *step.peek() >= LAST_STEP {
            step.set(0);
            picked.set(None);
        }
        is_running.set(true);
    };

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "Tone of voice, small model",
            hint: "Fine-tuning on 1,240 labelled replies.",
            note: "Simulated job. The curves are illustrative.",
            action: rsx! {
                div { class: "flex items-center gap-2",
                    Badge { variant: status_variant_of(current, running), {status_of(current, running)} }
                    Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline, onclick: toggle,
                        if running {
                            PauseIcon {}
                        } else if current >= LAST_STEP {
                            RotateCcwIcon {}
                        } else {
                            PlayIcon {}
                        }
                        {action_label_of(current, running)}
                    }
                }
            },
            div { class: "flex flex-col gap-2",
                p { class: "text-[13px] tabular-nums", {progress_line_of(current)} }
                Meter { value: progress_of(current), label: "Training progress" }
            }
            div { class: "flex flex-wrap gap-x-5 gap-y-1 text-xs",
                span { class: "flex items-center gap-1.5",
                    span { "aria-hidden": "true", class: DOT, style: "background-color:var(--series-1)" }
                    "Training rows"
                    span { class: "font-medium tabular-nums", {loss_label_of(Line::Training, current)} }
                }
                span { class: "flex items-center gap-1.5",
                    span { "aria-hidden": "true", class: DOT, style: "background-color:var(--series-3)" }
                    "Check rows"
                    span { class: "font-medium tabular-nums", {loss_label_of(Line::Check, current)} }
                }
            }
            div { class: "relative",
                svg {
                    "role": "img",
                    "aria-label": chart_label_of(current),
                    "viewBox": VIEW_BOX,
                    "preserveAspectRatio": "none",
                    class: "h-44 w-full overflow-visible",
                    for level in 0..4 {
                        line {
                            key: "{level}",
                            "x1": "0",
                            "x2": "600",
                            "y1": "{level * 60}",
                            "y2": "{level * 60}",
                            "vector-effect": "non-scaling-stroke",
                            style: "stroke:var(--border);stroke-width:1",
                        }
                    }
                    polyline {
                        "points": points_of(Line::Training, current),
                        "vector-effect": "non-scaling-stroke",
                        style: TRAIN_LINE,
                    }
                    polyline {
                        "points": points_of(Line::Check, current),
                        "vector-effect": "non-scaling-stroke",
                        style: CHECK_LINE,
                    }
                }
                div { "aria-hidden": "true", class: "text-muted-foreground mt-1.5 flex justify-between text-[11px] tabular-nums",
                    span { "Step 0" }
                    span { "Step {LAST_STEP}" }
                }
            }
            div { class: "flex flex-col gap-2",
                h4 { class: "text-[13px] font-medium", "Checkpoints" }
                div { class: "grid grid-cols-2 gap-1.5 sm:grid-cols-5",
                    for epoch in checkpoints_of(current) {
                        button {
                            key: "{epoch}",
                            r#type: "button",
                            "aria-pressed": "{selected == Some(epoch)}",
                            class: checkpoint_class_of(selected == Some(epoch)),
                            onclick: move |_| picked.set(Some(epoch)),
                            span { class: "font-medium", "Pass {epoch}" }
                            span { class: "text-muted-foreground text-xs tabular-nums",
                                {checkpoint_label_of(epoch)}
                            }
                            if best == Some(epoch) {
                                span { class: "text-success-foreground text-xs", "Lowest so far" }
                            }
                        }
                    }
                }
                p { "aria-live": "polite", class: HINT, {advice_of(current, picked())} }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

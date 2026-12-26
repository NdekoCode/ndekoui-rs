use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon, RotateCcwIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::panel::{HINT, Meter, PICK, PanelCard, use_steps};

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
pub fn AiStudio06() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let is_running = RwSignal::new(false);
    let picked = RwSignal::new(None::<usize>);
    let best = Memo::new(move |_| best_epoch_of(step.get()));
    let selected = move || picked.get().or(best.get());

    use_steps(is_running, TICK_MS, move || {
        let next = step.get_untracked() + 1;
        step.set(next);
        if next >= LAST_STEP {
            is_running.set(false);
        }
    });

    let toggle = move |_: ev::MouseEvent| {
        if is_running.get_untracked() {
            is_running.set(false);
            return;
        }
        if step.get_untracked() >= LAST_STEP {
            step.set(0);
            picked.set(None);
        }
        is_running.set(true);
    };
    let status_variant = Signal::derive(move || status_variant_of(step.get(), is_running.get()));
    let progress = Signal::derive(move || progress_of(step.get()));
    let idle_glyph = move || {
        view! {
            <Show when={move || step.get() >= LAST_STEP} fallback=|| view! { <PlayIcon /> }>
                <RotateCcwIcon />
            </Show>
        }
    };
    let grid = (0..4).map(|level| {
        let y = level * 60;
        view! {
            <line
                x1="0"
                x2="600"
                y1=y.to_string()
                y2=y.to_string()
                vector-effect="non-scaling-stroke"
                style="stroke:var(--border);stroke-width:1"
            />
        }
    });
    let checkpoint = move |epoch: usize| {
        let is_picked = move || selected() == Some(epoch);
        let is_best = move || best.get() == Some(epoch);
        view! {
            <button
                type="button"
                aria-pressed=move || is_picked().to_string()
                class=move || checkpoint_class_of(is_picked())
                on:click=move |_| picked.set(Some(epoch))
            >
                <span class="font-medium">{format!("Pass {epoch}")}</span>
                <span class="text-muted-foreground text-xs tabular-nums">
                    {checkpoint_label_of(epoch)}
                </span>
                <Show when=is_best>
                    <span class="text-success-foreground text-xs">"Lowest so far"</span>
                </Show>
            </button>
        }
    };

    view! {
        <PanelCard
            class="max-w-2xl"
            title="Tone of voice, small model"
            hint="Fine-tuning on 1,240 labelled replies."
            note="Simulated job. The curves are illustrative."
            action=move || {
                view! {
                    <div class="flex items-center gap-2">
                        <Badge variant=status_variant>
                            {move || status_of(step.get(), is_running.get())}
                        </Badge>
                        <Button
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Outline
                            on_click=toggle
                        >
                            <Show when=move || is_running.get() fallback=idle_glyph>
                                <PauseIcon />
                            </Show>
                            {move || action_label_of(step.get(), is_running.get())}
                        </Button>
                    </div>
                }
            }
        >
            <div class="flex flex-col gap-2">
                <p class="text-[13px] tabular-nums">{move || progress_line_of(step.get())}</p>
                <Meter value=progress label="Training progress" />
            </div>
            <div class="flex flex-wrap gap-x-5 gap-y-1 text-xs">
                <span class="flex items-center gap-1.5">
                    <span
                        aria-hidden="true"
                        class=DOT
                        style="background-color:var(--series-1)"
                    ></span>
                    "Training rows"
                    <span class="font-medium tabular-nums">
                        {move || loss_label_of(Line::Training, step.get())}
                    </span>
                </span>
                <span class="flex items-center gap-1.5">
                    <span
                        aria-hidden="true"
                        class=DOT
                        style="background-color:var(--series-3)"
                    ></span>
                    "Check rows"
                    <span class="font-medium tabular-nums">
                        {move || loss_label_of(Line::Check, step.get())}
                    </span>
                </span>
            </div>
            <div class="relative">
                <svg
                    role="img"
                    aria-label=move || chart_label_of(step.get())
                    viewBox=VIEW_BOX
                    preserveAspectRatio="none"
                    class="h-44 w-full overflow-visible"
                >
                    {grid.collect_view()}
                    <polyline
                        points=move || points_of(Line::Training, step.get())
                        vector-effect="non-scaling-stroke"
                        style=TRAIN_LINE
                    />
                    <polyline
                        points=move || points_of(Line::Check, step.get())
                        vector-effect="non-scaling-stroke"
                        style=CHECK_LINE
                    />
                </svg>
                <div
                    aria-hidden="true"
                    class="text-muted-foreground mt-1.5 flex justify-between text-[11px] tabular-nums"
                >
                    <span>"Step 0"</span>
                    <span>{format!("Step {LAST_STEP}")}</span>
                </div>
            </div>
            <div class="flex flex-col gap-2">
                <h4 class="text-[13px] font-medium">"Checkpoints"</h4>
                <div class="grid grid-cols-2 gap-1.5 sm:grid-cols-5">
                    <For
                        each=move || checkpoints_of(step.get())
                        key=|epoch| *epoch
                        children=checkpoint
                    />
                </div>
                <p aria-live="polite" class=HINT>
                    {move || advice_of(step.get(), picked.get())}
                </p>
            </div>
        </PanelCard>
    }
}

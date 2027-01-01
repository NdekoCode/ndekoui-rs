use ndekoui_gpui::icons::{PauseIcon, PlayIcon, RotateCcwIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::panel::{Meter, PanelCard, hint_look, pick_look, use_steps};

const TICK_MS: u64 = 140;

const LAST_STEP: usize = 60;

const STEPS_PER_EPOCH: usize = 12;

const EPOCHS: usize = LAST_STEP / STEPS_PER_EPOCH;

const BEST_STEP: f64 = 38.0;

const PLOT_WIDTH: f64 = 600.0;

const PLOT_HEIGHT: f64 = 180.0;

const TOP_LOSS: f64 = 2.4;

const VIEW_BOX: &str = "0 0 600 180";

fn train_line_look() -> Look {
    Look::new()
        .fill_none()
        .stroke(theme().series_1)
        .stroke_width(px(2.0))
}

fn check_line_look() -> Look {
    Look::new()
        .fill_none()
        .stroke(theme().series_3)
        .stroke_width(px(2.0))
        .stroke_dash(&[5.0, 4.0])
}

fn dot_look() -> Look {
    Look::new().size_2().rounded_full()
}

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

fn checkpoint_look_of(is_picked: bool) -> Look {
    let base = Look::new()
        .flex()
        .flex_col()
        .gap_0p5()
        .px_3()
        .py_2()
        .text_size(px(13.0));
    if is_picked {
        return cn([
            pick_look(),
            base,
            Look::new().bg(theme().primary.opacity(0.08)),
        ]);
    }
    cn([
        pick_look(),
        base,
        Look::new()
            .bg(theme().foreground.opacity(0.03))
            .hover(|look| look.bg(theme().foreground.opacity(0.05))),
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

pub struct AiStudio06 {
    key: Key,
}

component!(AiStudio06);
ndekoui_gpui::default_new!(AiStudio06);

#[allow(dead_code)]
impl AiStudio06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || 0_usize);
        let is_running = use_signal(window, cx, || false);
        let picked = use_signal(window, cx, || None::<usize>);
        let current = step();
        let running = is_running();
        let best = best_epoch_of(current);
        let selected = picked().or(best);

        use_steps(window, cx, is_running, TICK_MS, {
            let is_running = is_running.clone();
            let step = step.clone();
            move || {
                let next = *step.peek() + 1;
                step.set(next);
                if next >= LAST_STEP {
                    is_running.set(false);
                }
            }
        });

        let toggle = {
            let picked = picked.clone();
            move |_| {
                if *is_running.peek() {
                    is_running.set(false);
                    return;
                }
                if *step.peek() >= LAST_STEP {
                    step.set(0);
                    picked.set(None);
                }
                is_running.set(true);
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Tone of voice, small model")
            .hint("Fine-tuning on 1,240 labelled replies.")
            .note("Simulated job. The curves are illustrative.")
            .action(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        Badge::new()
                            .variant(status_variant_of(current, running))
                            .child(status_of(current, running)),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(toggle)
                            .map(|parent| {
                                if running {
                                    return parent.child(PauseIcon::new());
                                }
                                if current >= LAST_STEP {
                                    return parent.child(RotateCcwIcon::new());
                                }
                                parent.child(PlayIcon::new())
                            })
                            .child(action_label_of(current, running)),
                    )
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).tabular())
                            .child(progress_line_of(current)),
                    )
                    .child(
                        Meter::new()
                            .value(progress_of(current))
                            .label("Training progress"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .gap_x_5()
                            .gap_y_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                div()
                                    .look(cn([dot_look(), Look::new().bg(theme().series_1)]))
                                    .data("aria-hidden", true),
                            )
                            .child("Training rows")
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM).tabular())
                                    .child(loss_label_of(Line::Training, current)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                div()
                                    .look(cn([dot_look(), Look::new().bg(theme().series_3)]))
                                    .data("aria-hidden", true),
                            )
                            .child("Check rows")
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM).tabular())
                                    .child(loss_label_of(Line::Check, current)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        paint::vector_in(VIEW_BOX)
                            .look(Look::new().h(rems(11.0)).w_full().overflow_visible())
                            .aria_label(chart_label_of(current))
                            .stretched()
                            .shapes((0..4).map(|level| {
                                paint::line(
                                    (0.0, (level * 60) as f32),
                                    (600.0, (level * 60) as f32),
                                )
                                .look(Look::new().stroke(theme().border).stroke_width(px(1.0)))
                                .attribute("vector-effect", "non-scaling-stroke")
                            }))
                            .shape(
                                paint::points("polyline", &points_of(Line::Training, current))
                                    .look(train_line_look())
                                    .attribute("vector-effect", "non-scaling-stroke"),
                            )
                            .shape(
                                paint::points("polyline", &points_of(Line::Check, current))
                                    .look(check_line_look())
                                    .attribute("vector-effect", "non-scaling-stroke"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_1p5()
                                    .flex()
                                    .justify_between()
                                    .text_size(px(11.0))
                                    .tabular(),
                            )
                            .data("aria-hidden", true)
                            .child(div().child("Step 0"))
                            .child(div().child(format!("Step {LAST_STEP}"))),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Checkpoints"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_cols(2)
                                    .gap_1p5()
                                    .sm(|look| look.grid_cols(5)),
                            )
                            .children(checkpoints_of(current).into_iter().map(|epoch| {
                                html::button()
                                    .key(epoch)
                                    .look(checkpoint_look_of(selected == Some(epoch)))
                                    .aria_pressed(selected == Some(epoch))
                                    .on_click({
                                        let epoch = epoch.clone();
                                        let picked = picked.clone();
                                        move |_| picked.set(Some(epoch))
                                    })
                                    .child(
                                        div()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .child(format!("Pass {epoch}")),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(checkpoint_label_of(epoch)),
                                    )
                                    .when(best == Some(epoch), |parent| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().success_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child("Lowest so far"),
                                        )
                                    })
                            })),
                    )
                    .child(div().look(hint_look()).child(advice_of(current, picked()))),
            )
    }
}

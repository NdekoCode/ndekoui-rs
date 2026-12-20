use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;

use super::data::STAGES;
use super::morph_path::MorphPath;

const VIEW_WIDTH: f64 = 1000.0;

const ROW_HEIGHT: f64 = 40.0;

const ROW_GAP: f64 = 4.0;

const MIN_SHARE: f64 = 0.12;

const NECK: f64 = 0.86;

const STAGE_COUNT: usize = STAGES.len();

const FUNNEL_HEIGHT: f64 = ROW_HEIGHT * STAGE_COUNT as f64;

/// The first four stages are the primary colour, fading as the funnel narrows. The last one is a
/// won deal.
const ROW_FILL: [&str; STAGE_COUNT] = [
    "fill-primary/90",
    "fill-primary/75",
    "fill-primary/60",
    "fill-primary/45",
    "fill-success/80",
];

const RATE: &str = "text-muted-foreground hidden w-9 text-end text-xs tabular-nums @md/page:block";

fn share_of(count: u32, first: u32) -> f64 {
    if first == 0 {
        return MIN_SHARE;
    }
    let share = f64::from(count) / f64::from(first);
    share.max(MIN_SHARE)
}

fn shares_of(counts: &[u32; STAGE_COUNT]) -> Vec<f64> {
    let first = counts[0];
    let shares = counts.iter().map(|count| share_of(*count, first));
    shares.collect()
}

fn bottom_share_of(index: usize, shares: &[f64]) -> f64 {
    let next = shares.get(index + 1);
    let Some(next) = next else {
        return shares[index] * NECK;
    };
    *next
}

/// A row runs from the width of its stage to the width of the next one, so the rows join into
/// one funnel.
fn row_path_of(index: usize, shares: &[f64]) -> String {
    let half = VIEW_WIDTH / 2.0;
    let top_half = shares[index] * half;
    let bottom_half = bottom_share_of(index, shares) * half;
    let position = index as f64;
    let top = position * ROW_HEIGHT + ROW_GAP / 2.0;
    let bottom = (position + 1.0) * ROW_HEIGHT - ROW_GAP / 2.0;
    let top_left = half - top_half;
    let top_right = half + top_half;
    let bottom_left = half - bottom_half;
    let bottom_right = half + bottom_half;
    format!(
        "M{top_left} {top} L{top_right} {top} L{bottom_right} {bottom} L{bottom_left} {bottom} Z"
    )
}

fn move_on_of(count: u32, before: u32) -> f64 {
    if before == 0 {
        return 0.0;
    }
    let ratio = f64::from(count) / f64::from(before);
    let percent = ratio * 100.0;
    percent.round()
}

fn before_of(counts: &[u32; STAGE_COUNT], index: usize) -> u32 {
    let Some(previous) = index.checked_sub(1) else {
        return 0;
    };
    counts[previous]
}

/// How many of the deals of the stage before reached the stage `index`, in percent.
fn rate_at(counts: &[u32; STAGE_COUNT], index: usize) -> f64 {
    let before = before_of(counts, index);
    move_on_of(counts[index], before)
}

fn rates_of(counts: &[u32; STAGE_COUNT]) -> Vec<f64> {
    let rates = (0..STAGE_COUNT).map(|index| rate_at(counts, index));
    rates.collect()
}

fn rate_class_of(has_share: bool) -> String {
    if has_share {
        return RATE.to_string();
    }
    cn(&[RATE, "invisible"])
}

/// How many deals reached each stage, beside a funnel whose rows glide to their new widths when
/// the counts change.
#[component]
pub fn PipelineFunnel(counts: [u32; STAGE_COUNT]) -> Element {
    let title_id = use_id();
    let shares = shares_of(&counts);
    let rates = rates_of(&counts);
    let view_box = format!("0 0 {VIEW_WIDTH} {FUNNEL_HEIGHT}");
    let height_style = format!("height:{FUNNEL_HEIGHT}px");
    rsx! {
        section {
            "data-section": "pipeline",
            "aria-labelledby": "{title_id}",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex scroll-mt-4 flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex flex-col leading-tight",
                h2 { id: "{title_id}", class: "text-sm font-medium", "Pipeline" }
                p { class: "text-muted-foreground text-xs", "Deals that reached each stage" }
            }
            div { class: "grid grid-cols-[9.5rem_minmax(0,1fr)] gap-x-3",
                ol { "aria-label": "Deals by stage", class: "flex flex-col",
                    for (index, (stage, rate)) in STAGES.iter().zip(rates).enumerate() {
                        li {
                            key: "{stage.label}",
                            class: "flex h-10 items-center gap-2 text-[13px]",
                            span { class: "text-muted-foreground min-w-0 flex-1 truncate",
                                "{stage.label}"
                            }
                            MotionNumber {
                                value: f64::from(counts[index]),
                                class: "w-9 justify-end font-medium",
                            }
                            span { class: rate_class_of(index > 0),
                                "{rate}%"
                                span { class: "sr-only", " of the stage before" }
                            }
                        }
                    }
                }
                svg {
                    "aria-hidden": "true",
                    "viewBox": "{view_box}",
                    "preserveAspectRatio": "none",
                    class: "w-full overflow-visible",
                    style: "{height_style}",
                    for (index, stage) in STAGES.iter().enumerate() {
                        MorphPath {
                            key: "{stage.label}",
                            d: row_path_of(index, &shares),
                            class: ROW_FILL[index],
                        }
                    }
                }
            }
        }
    }
}

use leptos::prelude::*;
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;

use super::data::STAGES;
use super::morph_path::MorphPath;

const VIEW_WIDTH: f64 = 1000.0;

const ROW_HEIGHT: f64 = 40.0;

const ROW_GAP: f64 = 4.0;

const MIN_SHARE: f64 = 0.12;

const NECK: f64 = 0.86;

/// `0 0 VIEW_WIDTH FUNNEL_HEIGHT`, the funnel being a row of `ROW_HEIGHT` per stage.
const VIEW_BOX: &str = "0 0 1000 200";

/// `{ height: FUNNEL_HEIGHT }`.
const FUNNEL_STYLE: &str = "height:200px";

const SHARE: &str = "text-muted-foreground hidden w-9 text-end text-xs tabular-nums @md/page:block";

/// The first four stages are the primary colour, fading as the funnel narrows. The last one is a
/// won deal.
const ROW_FILL: [&str; 5] = [
    "fill-primary/90",
    "fill-primary/75",
    "fill-primary/60",
    "fill-primary/45",
    "fill-success/80",
];

fn share_of(count: u32, first: u32) -> f64 {
    if first == 0 {
        return MIN_SHARE;
    }
    let ratio = f64::from(count) / f64::from(first);
    ratio.max(MIN_SHARE)
}

fn shares_of(counts: &[u32; 5]) -> Vec<f64> {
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

/// A row runs from the width of its stage to the width of the next one, so the rows join into one
/// funnel.
fn row_path_of(index: usize, shares: &[f64]) -> String {
    let half = VIEW_WIDTH / 2.0;
    let top_half = shares[index] * half;
    let bottom_share = bottom_share_of(index, shares);
    let bottom_half = bottom_share * half;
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

fn move_on_of(count: u32, before: u32) -> i64 {
    if before == 0 {
        return 0;
    }
    let ratio = f64::from(count) / f64::from(before);
    let percent = ratio * 100.0;
    percent.round() as i64
}

fn invisible_of(has_share: bool) -> &'static str {
    if has_share {
        return "";
    }
    "invisible"
}

fn before_of(counts: &[u32; 5], index: usize) -> u32 {
    let Some(previous) = index.checked_sub(1) else {
        return 0;
    };
    counts[previous]
}

fn stage_row(index: usize, label: &'static str, counts: Signal<[u32; 5]>) -> impl IntoView {
    let count = Signal::derive(move || {
        let current = counts.get();
        f64::from(current[index])
    });
    let share = move || {
        let current = counts.get();
        let before = before_of(&current, index);
        move_on_of(current[index], before)
    };
    let has_share = index > 0;
    let share_class = cn(&[SHARE, invisible_of(has_share)]);
    view! {
        <li class="flex h-10 items-center gap-2 text-[13px]">
            <span class="text-muted-foreground min-w-0 flex-1 truncate">{label}</span>
            <MotionNumber value=count class="w-9 justify-end font-medium" />
            <span class=share_class>
                {share}
                "%"
                <span class="sr-only">" of the stage before"</span>
            </span>
        </li>
    }
}

fn stage_shape(index: usize, counts: Signal<[u32; 5]>) -> impl IntoView {
    let path = Signal::derive(move || {
        let current = counts.get();
        let shares = shares_of(&current);
        row_path_of(index, &shares)
    });
    view! { <MorphPath d=path class=ROW_FILL[index] /> }
}

/// The deals that reached each stage, and the share that moved on from the stage before, drawn
/// as one funnel whose rows glide to their new widths.
#[component]
pub fn PipelineFunnel(#[prop(into)] counts: Signal<[u32; 5]>) -> impl IntoView {
    let title_id = use_id();
    let heading_id = title_id.clone();
    let rows = move || {
        STAGES
            .iter()
            .enumerate()
            .map(|(index, stage)| stage_row(index, stage.label, counts))
            .collect_view()
    };
    let shapes = move || {
        (0..STAGES.len())
            .map(|index| stage_shape(index, counts))
            .collect_view()
    };
    view! {
        <section
            data-section="pipeline"
            aria-labelledby=title_id
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex scroll-mt-4 flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex flex-col leading-tight">
                <h2 id=heading_id class="text-sm font-medium">
                    "Pipeline"
                </h2>
                <p class="text-muted-foreground text-xs">"Deals that reached each stage"</p>
            </header>
            <div class="grid grid-cols-[9.5rem_minmax(0,1fr)] gap-x-3">
                <ol aria-label="Deals by stage" class="flex flex-col">
                    {rows}
                </ol>
                <svg
                    aria-hidden="true"
                    viewBox=VIEW_BOX
                    preserveAspectRatio="none"
                    class="w-full overflow-visible"
                    style=FUNNEL_STYLE
                >
                    {shapes}
                </svg>
            </div>
        </section>
    }
}

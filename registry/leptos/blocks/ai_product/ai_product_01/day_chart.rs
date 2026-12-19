use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::use_prefers_reduced_motion;

use super::usage_bar::{grow_from, scale_transform_of};

const RISE_S: f64 = 0.6;

const STAGGER_S: f64 = 0.02;

/// Bars rise only after a change, and never under reduced motion.
fn grows_of(has_changed: bool, should_reduce_motion: bool) -> bool {
    if should_reduce_motion {
        return false;
    }
    has_changed
}

fn tone_of(is_latest: bool) -> &'static str {
    if is_latest {
        return "bg-primary";
    }
    "bg-primary/35"
}

fn height_share_of(value: u32, tallest: u32) -> f64 {
    if tallest == 0 {
        return 0.0;
    }
    f64::from(value) / f64::from(tallest)
}

fn tallest_of(values: &[u32]) -> u32 {
    let highest = values.iter().copied().max();
    let highest = highest.unwrap_or_default();
    highest.max(1)
}

/// One bar of the chart, drawn at its height, which rises from nothing
/// when it mounts after a change.
#[component]
fn Bar(share: f64, delay: f64, is_latest: bool, grows: bool) -> impl IntoView {
    let node = NodeRef::<Span>::new();
    let drawn = scale_transform_of("scaleY", share);
    let style = format!("transform:{drawn}");
    let class = cn(&["absolute inset-0 origin-bottom", tone_of(is_latest)]);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        if grows {
            grow_from(&element, "scaleY(0)", &drawn, delay, RISE_S);
        }
    });
    view! {
        <span class="bg-foreground/[0.04] relative flex-1 overflow-hidden rounded-[3px]">
            <span node_ref=node style=style class=class></span>
        </span>
    }
}

/// The credits of the period as bars, the latest one solid, with three
/// labels under them and a table for screen readers. The parent draws a
/// new chart for each period, as React keys the bars by period.
#[component]
pub fn DayChart(
    values: &'static [u32],
    labels: [&'static str; 3],
    caption: String,
    has_changed: bool,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduced = should_reduce_motion.get_untracked();
    let grows = grows_of(has_changed, reduced);
    let tallest = tallest_of(values);
    let last_index = values.len().saturating_sub(1);
    let bar_of = move |(index, value): (usize, &u32)| {
        let share = height_share_of(*value, tallest);
        let delay = index as f64 * STAGGER_S;
        let is_latest = index == last_index;
        view! { <Bar share=share delay=delay is_latest=is_latest grows=grows /> }
    };
    let row_of = |(index, value): (usize, &u32)| {
        let number = index + 1;
        view! {
            <tr>
                <th scope="row">{number}</th>
                <td>{*value}</td>
            </tr>
        }
    };
    let bars = values.iter().enumerate().map(bar_of);
    let label_spans = labels.iter().map(|label| view! { <span>{*label}</span> });
    let rows = values.iter().enumerate().map(row_of);
    view! {
        <div class="relative flex flex-col gap-2">
            <div aria-hidden="true" class="flex h-28 items-stretch gap-0.5">
                {bars.collect_view()}
            </div>
            <p
                aria-hidden="true"
                class="text-muted-foreground flex justify-between text-[11px] tabular-nums"
            >
                {label_spans.collect_view()}
            </p>
            <div class="sr-only">
                <table>
                    <caption>{caption}</caption>
                    <tbody>{rows.collect_view()}</tbody>
                </table>
            </div>
        </div>
    }
}

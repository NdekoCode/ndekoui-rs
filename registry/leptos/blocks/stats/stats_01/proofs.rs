use leptos::prelude::*;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

/// How long a line takes to glide to the next period's, as `{ duration: 0.5 }`.
const GLIDE_MS: f64 = 500.0;

const PLOT_WIDTH: f64 = 320.0;

const PLOT_HEIGHT: f64 = 72.0;

const PLOT_TOP: f64 = 6.0;

const PLOT_BOTTOM: f64 = 2.0;

const VIEW_BOX: &str = "0 0 320 72";

const BASELINE_Y: f64 = PLOT_HEIGHT - 0.5;

const BAR: &str = "bg-primary h-full flex-1 origin-bottom rounded-[3px]";

const FILL: &str = "bg-primary absolute inset-0 origin-left rounded-full";

fn eased_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "transition-none";
    }
    "transition-transform duration-500 ease-(--ease-out-strong)"
}

fn plot_height_of() -> f64 {
    let margins = PLOT_TOP + PLOT_BOTTOM;
    PLOT_HEIGHT - margins
}

/// The height of each point from the top of the plot.
fn ys_of(values: &[f64], max: f64) -> Vec<f64> {
    let plot_height = plot_height_of();
    let mut ys = Vec::new();
    for value in values {
        let level = value / max;
        let drop = 1.0 - level;
        let offset = drop * plot_height;
        ys.push(PLOT_TOP + offset);
    }
    ys
}

fn command_of(index: usize) -> &'static str {
    if index == 0 {
        return "M";
    }
    "L"
}

/// Every period has as many points, so the two outlines share one structure
/// and the path can glide.
fn line_path_of(ys: &[f64]) -> String {
    let last_position = ys.len().saturating_sub(1);
    let last_count = last_position.max(1);
    let last_index = last_count as f64;
    let mut segments = Vec::new();
    for (index, y) in ys.iter().enumerate() {
        let position = index as f64;
        let share = position / last_index;
        let x = share * PLOT_WIDTH;
        let command = command_of(index);
        segments.push(format!("{command} {x:.2} {y:.2}"));
    }
    segments.join(" ")
}

fn area_path_of(line: &str) -> String {
    format!("{line} L {PLOT_WIDTH} {PLOT_HEIGHT} L 0 {PLOT_HEIGHT} Z")
}

fn row_name_of(point_name: &str, index: usize) -> String {
    let position = index + 1;
    format!("{point_name} {position}")
}

fn value_at(values: &[f64], index: usize) -> f64 {
    let found = values.get(index);
    let Some(value) = found else {
        return 0.0;
    };
    *value
}

fn bar_style_of(percent: f64) -> String {
    let share = percent / 100.0;
    format!("transform:scaleY({share})")
}

fn fill_style_of(percent: f64) -> String {
    let share = percent / 100.0;
    format!("transform:scaleX({share})")
}

fn initial_of(day: &str) -> String {
    let first = day.chars().next();
    let Some(letter) = first else {
        return String::new();
    };
    letter.to_string()
}

/// The heights `amount` of the way from one line to the other.
fn mixed_ys_of(from: &[f64], to: &[f64], amount: f64) -> Vec<f64> {
    let mut mixed = Vec::new();
    for (start, end) in from.iter().zip(to) {
        let span = end - start;
        mixed.push(start + span * amount);
    }
    mixed
}

/// One frame of a glide, then the next, until the glide is done or a newer
/// one took over.
fn play_glide(
    shown: RwSignal<Vec<f64>>,
    generation: StoredValue<u64>,
    glide: u64,
    started_at: f64,
    from: Vec<f64>,
    to: Vec<f64>,
) {
    request_animation_frame(move || {
        let is_current = generation.get_value() == glide;
        if !is_current {
            return;
        }
        let elapsed = now_ms() - started_at;
        let progress = elapsed / GLIDE_MS;
        if progress >= 1.0 {
            shown.set(to);
            return;
        }
        let bounded = progress.max(0.0);
        let eased = EASE_OUT_STRONG.ease(bounded);
        let mixed = mixed_ys_of(&from, &to, eased);
        shown.set(mixed);
        play_glide(shown, generation, glide, started_at, from, to);
    });
}

/// The heights of the line's points, gliding to each new period's as motion
/// morphs a path's `d`, or put there at once under reduced motion.
fn use_glided_ys(values: Signal<&'static [f64]>, max: f64) -> RwSignal<Vec<f64>> {
    let should_reduce_motion = use_prefers_reduced_motion();
    let first = ys_of(values.get_untracked(), max);
    let shown = RwSignal::new(first);
    let generation = StoredValue::new(0_u64);
    Effect::watch(
        move || values.get(),
        move |next, _, _| {
            generation.update_value(|count| *count += 1);
            let target = ys_of(next, max);
            let reduces_motion = should_reduce_motion.get_untracked();
            if reduces_motion {
                shown.set(target);
                return;
            }
            let glide = generation.get_value();
            let from = shown.get_untracked();
            let started_at = now_ms();
            play_glide(shown, generation, glide, started_at, from, target);
        },
        false,
    );
    shown
}

/// The trend of a figure as a line over a soft area, gliding between
/// periods, with its values in a table for screen readers.
#[component]
pub fn TrendLine(
    #[prop(into)] values: Signal<&'static [f64]>,
    max: f64,
    #[prop(into)] caption: Signal<String>,
    #[prop(into)] point_name: Signal<&'static str>,
    format_value: fn(f64) -> String,
) -> impl IntoView {
    let ys = use_glided_ys(values, max);
    let line = move || ys.with(|current| line_path_of(current));
    let area = move || {
        let shown_line = line();
        area_path_of(&shown_line)
    };
    let rows = move || {
        let name = point_name.get();
        let shown_values = values.get();
        let rows = shown_values.iter().enumerate().map(|(index, value)| {
            let row_name = row_name_of(name, index);
            let text = format_value(*value);
            view! {
                <tr>
                    <th scope="row">{row_name}</th>
                    <td>{text}</td>
                </tr>
            }
        });
        rows.collect_view()
    };
    view! {
        <div class="relative">
            <svg
                viewBox=VIEW_BOX
                preserveAspectRatio="none"
                aria-hidden="true"
                class="h-16 w-full overflow-visible"
            >
                <line
                    x1="0"
                    x2=PLOT_WIDTH.to_string()
                    y1=BASELINE_Y.to_string()
                    y2=BASELINE_Y.to_string()
                    stroke-width="1"
                    vector-effect="non-scaling-stroke"
                    class="stroke-border"
                />
                <path d=area class="fill-primary/10" />
                <path
                    d=line
                    fill="none"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    vector-effect="non-scaling-stroke"
                    class="stroke-primary"
                />
            </svg>
            <div class="sr-only">
                <table>
                    <caption>{caption}</caption>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        </div>
    }
}

/// One bar per day of the week, rising to each period's share.
#[component]
pub fn WeekdayBars(
    #[prop(into)] values: Signal<&'static [f64]>,
    days: &'static [&'static str],
    caption: String,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let class = move || {
        let eased = eased_of(should_reduce_motion.get());
        cn(&[BAR, eased])
    };
    let bars = days.iter().enumerate().map(|(index, _)| {
        let style = move || {
            let value = values.with(|current| value_at(current, index));
            bar_style_of(value)
        };
        view! { <span style=style class=class></span> }
    });
    let bars = bars.collect_view();
    let initials = days.iter().map(|day| {
        let letter = initial_of(day);
        view! { <span class="text-muted-foreground flex-1 text-center text-[10px]">{letter}</span> }
    });
    let initials = initials.collect_view();
    let rows = days.iter().enumerate().map(|(index, day)| {
        let text = move || {
            let value = values.with(|current| value_at(current, index));
            format!("{value}%")
        };
        view! {
            <tr>
                <th scope="row">{*day}</th>
                <td>{text}</td>
            </tr>
        }
    });
    let rows = rows.collect_view();
    view! {
        <div class="relative flex flex-col gap-1.5">
            <div aria-hidden="true" class="flex h-16 items-end gap-1.5">
                {bars}
            </div>
            <div aria-hidden="true" class="flex gap-1.5">
                {initials}
            </div>
            <div class="sr-only">
                <table>
                    <caption>{caption}</caption>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        </div>
    }
}

/// How much people change a draft, one bar per bucket.
#[component]
pub fn Distribution(
    #[prop(into)] values: Signal<&'static [f64]>,
    buckets: &'static [&'static str],
    caption: &'static str,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let class = move || {
        let eased = eased_of(should_reduce_motion.get());
        cn(&[FILL, eased])
    };
    let items = buckets.iter().enumerate().map(|(index, bucket)| {
        let style = move || {
            let value = values.with(|current| value_at(current, index));
            fill_style_of(value)
        };
        let text = move || {
            let value = values.with(|current| value_at(current, index));
            format!("{value}%")
        };
        view! {
            <li class="grid grid-cols-[6.5rem_minmax(0,1fr)_2.25rem] items-center gap-2 text-xs">
                <span class="text-muted-foreground truncate">{*bucket}</span>
                <span class="bg-foreground/[0.06] relative h-1.5 overflow-hidden rounded-full">
                    <span style=style class=class></span>
                </span>
                <span class="text-end tabular-nums">{text}</span>
            </li>
        }
    });
    let items = items.collect_view();
    let rows = buckets.iter().enumerate().map(|(index, bucket)| {
        let text = move || {
            let value = values.with(|current| value_at(current, index));
            format!("{value}%")
        };
        view! {
            <tr>
                <th scope="row">{*bucket}</th>
                <td>{text}</td>
            </tr>
        }
    });
    let rows = rows.collect_view();
    view! {
        <div class="relative">
            <ul aria-hidden="true" class="flex flex-col gap-2">
                {items}
            </ul>
            <div class="sr-only">
                <table>
                    <caption>{caption}</caption>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        </div>
    }
}

use leptos::prelude::*;
use ndekoui_leptos::motion::{CubicBezier, Transition};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::chart_kit::{
    ActiveIndex, ChartBubble, bubble_align_of, column_center_of, nice_scale, percent_of, px_of,
    use_active_index,
};
use super::weekly_figures::{DayBar, format_duration};

const PLOT_HEIGHT: f64 = 180.0;

const PLOT_STYLE: &str = "height:180px";

const MAX_LINES: f64 = 4.0;

const EMPTY_SCALE_HOURS: f64 = 8.0;

const STUB_PX: f64 = 3.0;

const BUBBLE_GAP_PX: f64 = 8.0;

const MINUTES_PER_HOUR: f64 = 60.0;

const MOVE_TRANSITION: Transition = Transition::tween(0.3, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

/// The bar's own dimming fade, as `transition-opacity duration-150`, kept next to the move
/// the inline transition adds.
const DIM_FADE: &str = "opacity 150ms var(--default-transition-timing-function)";

const BAR: &str = "absolute inset-0 rounded-t-[5px] transition-opacity duration-150";

const AXIS_LABEL: &str =
    "text-muted-foreground flex-1 text-center text-[11px] whitespace-nowrap tabular-nums";

fn move_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MOVE_TRANSITION
}

fn max_minutes_of(bars: &[DayBar]) -> u32 {
    let mut max = 0;
    for bar in bars {
        max = max.max(bar.minutes);
    }
    max
}

fn scale_hours_of(bars: &[DayBar]) -> f64 {
    let max_minutes = max_minutes_of(bars);
    if max_minutes == 0 {
        return EMPTY_SCALE_HOURS;
    }
    f64::from(max_minutes) / MINUTES_PER_HOUR
}

fn filled_ratio_of(bar: &DayBar, top_minutes: f64) -> f64 {
    if bar.minutes == 0 {
        return STUB_PX / PLOT_HEIGHT;
    }
    f64::from(bar.minutes) / top_minutes
}

/// The bar slides up from below its slot, as motion writes `y`: `none` once fully up.
fn bar_transform_of(ratio: f64) -> String {
    let hidden = 1.0 - ratio;
    if hidden == 0.0 {
        return "none".to_string();
    }
    let offset = percent_of(hidden);
    format!("translateY({offset})")
}

fn bar_style_of(ratio: f64, transition: Transition) -> String {
    let transform = bar_transform_of(ratio);
    let timing = transition.css_timing();
    let glide = timing.transition("transform");
    format!("transform:{transform};transition:{glide}, {DIM_FADE}")
}

fn tick_top_of(tick_hours: f64, top_hours: f64) -> f64 {
    let ratio = tick_hours / top_hours;
    let from_bottom = ratio * PLOT_HEIGHT;
    PLOT_HEIGHT - from_bottom
}

fn bubble_top_of(bar: &DayBar, top_minutes: f64) -> f64 {
    if bar.is_ahead {
        let middle = PLOT_HEIGHT / 2.0;
        return middle - BUBBLE_GAP_PX;
    }
    let ratio = filled_ratio_of(bar, top_minutes);
    let bar_height = ratio * PLOT_HEIGHT;
    let bar_top = PLOT_HEIGHT - bar_height;
    bar_top - BUBBLE_GAP_PX
}

fn bubble_value_of(bar: &DayBar) -> String {
    if bar.is_ahead {
        return "Day ahead".to_string();
    }
    format_duration(bar.minutes)
}

fn bubble_label_of(bar: &DayBar) -> String {
    if bar.is_today {
        return format!("{}, so far", bar.label);
    }
    bar.label.clone()
}

fn table_value_of(bar: &DayBar) -> String {
    if bar.is_ahead {
        return "Day ahead".to_string();
    }
    format_duration(bar.minutes)
}

/// The bubble opens on today, or on the last day with time when the week is over.
fn default_index_of(bars: &[DayBar]) -> usize {
    let today_index = bars.iter().position(|bar| bar.is_today);
    if let Some(today_index) = today_index {
        return today_index;
    }
    let mut last_worked_index = 0;
    for (index, bar) in bars.iter().enumerate() {
        if bar.minutes > 0 {
            last_worked_index = index;
        }
    }
    last_worked_index
}

fn tone_of(is_empty_day: bool) -> &'static str {
    if is_empty_day {
        return "bg-foreground/15";
    }
    "bg-primary"
}

fn dimmed_class_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-55";
    }
    ""
}

fn today_class_of(is_today: bool) -> &'static str {
    if is_today {
        return "text-foreground font-medium";
    }
    ""
}

fn text_when(is_shown: bool, text: String) -> Option<String> {
    if is_shown {
        return Some(text);
    }
    None
}

/// The bar at `index`, or an empty one for a column that is on its way out.
fn bar_at(bars: &[DayBar], index: usize) -> DayBar {
    let bar = bars.get(index);
    let bar = bar.cloned();
    bar.unwrap_or_default()
}

/// The columns of the plot, each known by its day, so a new week draws new columns.
fn columns_of(bars: &[DayBar]) -> Vec<(usize, String)> {
    let mut columns = Vec::new();
    for (index, bar) in bars.iter().enumerate() {
        columns.push((index, bar.label.clone()));
    }
    columns
}

/// One day's column. The bar moves to its new height when the day's time changes.
#[component]
fn DayColumn(
    index: usize,
    bars: Signal<Vec<DayBar>>,
    top_minutes: Signal<f64>,
    reading: ActiveIndex,
    transition: Signal<Transition>,
) -> impl IntoView {
    let bar = Memo::new(move |_| bars.with(|current| bar_at(current, index)));
    let is_ahead = move || bar.with(|current| current.is_ahead);
    let bar_class = move || {
        let is_empty_day = bar.with(|current| current.minutes == 0);
        let is_shown = reading.shown_index() == index;
        let is_active = reading.is_active();
        let is_dimmed = is_active && !is_shown;
        let tone = tone_of(is_empty_day);
        let dimmed = dimmed_class_of(is_dimmed);
        cn(&[BAR, tone, dimmed])
    };
    let bar_style = move || {
        let top = top_minutes.get();
        let ratio = bar.with(|current| filled_ratio_of(current, top));
        let current_transition = transition.get();
        bar_style_of(ratio, current_transition)
    };
    let filled = move || {
        view! {
            <span class="relative h-full w-[56%] max-w-10 overflow-hidden">
                <span class=bar_class style=bar_style></span>
            </span>
        }
    };
    view! {
        <div class="flex flex-1 justify-center">
            <Show when=is_ahead fallback=filled>
                <span class="hairline-border border-foreground/15 h-full w-[56%] max-w-10 rounded-md border-dashed"></span>
            </Show>
        </div>
    }
}

/// Hours per day as rounded bars. Bars move to their new height when the data changes, never
/// on mount. The children show over the empty plot, which keeps its hour lines and day slots.
#[component]
pub fn DayBars(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] bars: Signal<Vec<DayBar>>,
    #[prop(into)] is_empty: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || move_transition_of(should_reduce_motion.get()));
    let count = Signal::derive(move || bars.with(Vec::len));
    let scale = Memo::new(move |_| {
        let scale_hours = bars.with(|current| scale_hours_of(current));
        nice_scale(scale_hours, MAX_LINES)
    });
    let top_minutes = Signal::derive(move || {
        let top = scale.with(|current| current.top);
        top * MINUTES_PER_HOUR
    });
    let default_index = bars.with_untracked(|current| default_index_of(current));
    let reading = use_active_index(count, default_index);
    let shown_bar = move || {
        let index = reading.shown_index();
        bars.with(|current| bar_at(current, index))
    };
    let bubble_left = Signal::derive(move || {
        let index = reading.shown_index();
        let total = count.get();
        let center = column_center_of(index, total);
        percent_of(center)
    });
    let bubble_top = Signal::derive(move || {
        let bar = shown_bar();
        let top = top_minutes.get();
        bubble_top_of(&bar, top)
    });
    let bubble_align = Signal::derive(move || {
        let index = reading.shown_index();
        let total = count.get();
        bubble_align_of(index, total)
    });
    let is_active = Signal::derive(move || reading.is_active());
    let bubble_label = move || {
        let bar = shown_bar();
        bubble_label_of(&bar)
    };
    let bubble_value = move || {
        let bar = shown_bar();
        bubble_value_of(&bar)
    };
    let reading_text = move || {
        let label = bubble_label();
        let value = bubble_value();
        let text = format!("{label}: {value}");
        let is_reading_by_keys = reading.is_reading_by_keys();
        text_when(is_reading_by_keys, text)
    };
    let plot_label = move || {
        let current = title.get();
        format!("{current}. Use the arrow keys to read each day.")
    };
    let tick_labels = move || {
        let current = scale.get();
        let labels = current.ticks.iter().map(|tick| {
            let top = tick_top_of(*tick, current.top);
            let top_px = px_of(top);
            let style = format!("top:{top_px}");
            view! {
                <span
                    class="text-muted-foreground absolute right-2.5 -translate-y-1/2 text-[11px] tabular-nums"
                    style=style
                >
                    {format!("{tick}h")}
                </span>
            }
        });
        labels.collect_view()
    };
    let grid_lines = move || {
        let current = scale.get();
        let lines = current.ticks.iter().map(|tick| {
            let top = tick_top_of(*tick, current.top);
            let top_px = px_of(top);
            let style = format!("top:{top_px}");
            view! {
                <span
                    aria-hidden="true"
                    class="hairline-t border-border absolute inset-x-0"
                    style=style
                ></span>
            }
        });
        lines.collect_view()
    };
    let axis_labels = move || {
        bars.with(|current| {
            let labels = current.iter().map(|bar| {
                let today_class = today_class_of(bar.is_today);
                let class = cn(&[AXIS_LABEL, today_class]);
                let text = bar.axis_label.clone();
                view! { <span class=class>{text}</span> }
            });
            labels.collect_view()
        })
    };
    let rows = move || {
        bars.with(|current| {
            let rows = current.iter().map(|bar| {
                let label = bubble_label_of(bar);
                let value = table_value_of(bar);
                view! {
                    <tr>
                        <th scope="row">{label}</th>
                        <td>{value}</td>
                    </tr>
                }
            });
            rows.collect_view()
        })
    };
    view! {
        <div class="flex flex-col">
            <div class="grid grid-cols-[2.5rem_minmax(0,1fr)]">
                <div aria-hidden="true" class="relative" style=PLOT_STYLE>
                    {tick_labels}
                </div>
                <div
                    role="group"
                    tabindex="0"
                    aria-label=plot_label
                    class="focus-visible:ring-ring/25 relative touch-pan-y rounded-md outline-none focus-visible:ring-[3px]"
                    style=PLOT_STYLE
                    on:pointermove=move |event| reading.point_at(&event)
                    on:pointerdown=move |event| reading.point_at(&event)
                    on:pointerleave=move |event| reading.leave(&event)
                    on:focus=move |event| reading.focus(&event)
                    on:blur=move |_| reading.blur()
                    on:keydown=move |event| reading.step(&event)
                >
                    {grid_lines}
                    <div aria-hidden="true" class="absolute inset-0 flex">
                        <For
                            each=move || bars.with(|current| columns_of(current))
                            key=|column| column.1.clone()
                            let:column
                        >
                            <DayColumn
                                index=column.0
                                bars=bars
                                top_minutes=top_minutes
                                reading=reading
                                transition=transition
                            />
                        </For>
                    </div>
                    <Show when=move || is_empty.get()>
                        <div class="pointer-events-none absolute inset-0 flex items-center justify-center px-4 text-center *:pointer-events-auto">
                            {children()}
                        </div>
                    </Show>
                    <ChartBubble
                        left=bubble_left
                        top=bubble_top
                        align=bubble_align
                        is_visible=is_active
                    >
                        <span class="text-muted-foreground">{bubble_label}</span>
                        <span class="text-[13px] font-medium tabular-nums">{bubble_value}</span>
                    </ChartBubble>
                </div>
                <span aria-hidden="true"></span>
                <div aria-hidden="true" class="mt-2 flex">
                    {axis_labels}
                </div>
            </div>
            <span aria-live="polite" class="sr-only">
                {reading_text}
            </span>
            <div class="sr-only">
                <table>
                    <caption>{move || title.get()}</caption>
                    <thead>
                        <tr>
                            <th scope="col">"Day"</th>
                            <th scope="col">"Tracked time"</th>
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        </div>
    }
}

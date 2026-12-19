use leptos::prelude::*;
use ndekoui_leptos::motion::CubicBezier;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::chart_kit::{
    ChartBubble, bubble_align_of, column_center_of, nice_scale, percent_of, px_of, use_active_index,
};

const PLOT_HEIGHT: f64 = 200.0;

const VIEW_WIDTH: f64 = 1000.0;

const VIEW_BOX: &str = "0 0 1000 200";

const PLOT_STYLE: &str = "height:200px";

const MAX_LINES: f64 = 4.0;

const PHONE_LABEL_STEP: usize = 3;

const BUBBLE_GAP_PX: f64 = 10.0;

/// How long the line takes to move to its new shape, as `{ duration: 0.3 }`.
const MOVE_MS: f64 = 300.0;

const MOVE_EASE: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

const AXIS_LABEL: &str = "text-muted-foreground absolute top-0 -translate-x-1/2 text-[11px] whitespace-nowrap tabular-nums";

/// One column of the chart: its axis label, its full name and its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrendPoint {
    pub axis_label: &'static str,
    pub label: &'static str,
    pub value: f64,
}

fn y_of(value: f64, top: f64) -> f64 {
    let ratio = value / top;
    let height = ratio * PLOT_HEIGHT;
    PLOT_HEIGHT - height
}

fn ys_of(points: &[TrendPoint], top: f64) -> Vec<f64> {
    let mut ys = Vec::new();
    for point in points {
        ys.push(y_of(point.value, top));
    }
    ys
}

fn x_of(index: usize, count: usize) -> f64 {
    let share = column_center_of(index, count);
    share * VIEW_WIDTH
}

fn max_value_of(points: &[TrendPoint]) -> f64 {
    let mut max = f64::NEG_INFINITY;
    for point in points {
        max = max.max(point.value);
    }
    max
}

fn command_of(index: usize, x: f64, y: f64) -> String {
    if index == 0 {
        return format!("M{x:.1} {y:.1}");
    }
    format!("L{x:.1} {y:.1}")
}

fn line_path_of(ys: &[f64]) -> String {
    let count = ys.len();
    let mut commands = Vec::new();
    for (index, y) in ys.iter().enumerate() {
        let x = x_of(index, count);
        commands.push(command_of(index, x, *y));
    }
    commands.join(" ")
}

fn area_path_of(ys: &[f64]) -> String {
    let line = line_path_of(ys);
    let count = ys.len();
    let last_index = count.saturating_sub(1);
    let first_x = x_of(0, count);
    let last_x = x_of(last_index, count);
    format!("{line} L{last_x:.1} {PLOT_HEIGHT} L{first_x:.1} {PLOT_HEIGHT} Z")
}

fn left_of(index: usize, count: usize) -> String {
    let share = column_center_of(index, count);
    percent_of(share)
}

fn is_phone_label(index: usize, count: usize) -> bool {
    let is_last = index + 1 == count;
    let is_on_step = index.is_multiple_of(PHONE_LABEL_STEP);
    is_last || is_on_step
}

fn phone_class_of(index: usize, count: usize) -> &'static str {
    if is_phone_label(index, count) {
        return "";
    }
    "hidden sm:block"
}

fn last_class_of(index: usize, count: usize) -> &'static str {
    let is_last = index + 1 == count;
    if is_last {
        return "text-foreground font-medium";
    }
    ""
}

fn value_at(values: &[f64], index: usize) -> f64 {
    let found = values.get(index);
    let Some(value) = found else {
        return 0.0;
    };
    *value
}

fn text_when(is_shown: bool, text: String) -> Option<String> {
    if is_shown {
        return Some(text);
    }
    None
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

/// One frame of a move, then the next, until the move is done or a newer one took over.
fn play_move(
    shown: RwSignal<Vec<f64>>,
    generation: StoredValue<u64>,
    run: u64,
    started_at: f64,
    from: Vec<f64>,
    to: Vec<f64>,
) {
    request_animation_frame(move || {
        let is_current = generation.get_value() == run;
        if !is_current {
            return;
        }
        let elapsed = now_ms() - started_at;
        let progress = elapsed / MOVE_MS;
        if progress >= 1.0 {
            shown.set(to);
            return;
        }
        let bounded = progress.max(0.0);
        let eased = MOVE_EASE.ease(bounded);
        let mixed = mixed_ys_of(&from, &to, eased);
        shown.set(mixed);
        play_move(shown, generation, run, started_at, from, to);
    });
}

/// The heights of the line's points, moving to each new shape as motion morphs a path's `d`,
/// or put there at once under reduced motion. The first shape is drawn at rest.
fn use_moved_ys(target: Memo<Vec<f64>>) -> RwSignal<Vec<f64>> {
    let should_reduce_motion = use_prefers_reduced_motion();
    let first = target.get_untracked();
    let shown = RwSignal::new(first);
    let generation = StoredValue::new(0_u64);
    Effect::watch(
        move || target.get(),
        move |next, _, _| {
            generation.update_value(|count| *count += 1);
            let reduces_motion = should_reduce_motion.get_untracked();
            if reduces_motion {
                shown.set(next.clone());
                return;
            }
            let run = generation.get_value();
            let from = shown.get_untracked();
            let started_at = now_ms();
            play_move(shown, generation, run, started_at, from, next.clone());
        },
        false,
    );
    shown
}

/// One series as a line over twelve columns. The line moves to its new shape when the data changes.
#[component]
pub fn TrendChart(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] value_heading: Signal<&'static str>,
    #[prop(into)] points: Signal<Vec<TrendPoint>>,
    format_value: Callback<f64, String>,
) -> impl IntoView {
    let count = Signal::derive(move || points.with(Vec::len));
    let first_count = count.get_untracked();
    let first_last_index = first_count.saturating_sub(1);
    let reading = use_active_index(count, first_last_index);
    let scale = Memo::new(move |_| {
        let max_value = points.with(|current| max_value_of(current));
        nice_scale(max_value, MAX_LINES)
    });
    let target_ys = Memo::new(move |_| {
        let top = scale.with(|current| current.top);
        points.with(|current| ys_of(current, top))
    });
    let ys = use_moved_ys(target_ys);
    let line_path = move || ys.with(|current| line_path_of(current));
    let area_path = move || ys.with(|current| area_path_of(current));
    let last_dot_style = move || {
        let total = count.get();
        let last_index = total.saturating_sub(1);
        let last_left = left_of(last_index, total);
        let last_y = ys.with(|current| value_at(current, last_index));
        format!("left:{last_left};transform:translateY({last_y}px)")
    };
    let shown_point = move || {
        let index = reading.shown_index();
        points.with(|current| current[index])
    };
    let shown_y = move || {
        let index = reading.shown_index();
        target_ys.with(|current| value_at(current, index))
    };
    let shown_left = move || {
        let index = reading.shown_index();
        let total = count.get();
        left_of(index, total)
    };
    let shown_value = move || {
        let point = shown_point();
        format_value.run(point.value)
    };
    let reading_text = move || {
        let point = shown_point();
        let value = shown_value();
        let text = format!("{}: {value}", point.label);
        let is_reading_by_keys = reading.is_reading_by_keys();
        text_when(is_reading_by_keys, text)
    };
    let guide_style = move || {
        let left = shown_left();
        format!("left:{left}")
    };
    let ring_style = move || {
        let left = shown_left();
        let top = px_of(shown_y());
        format!("left:{left};top:{top}")
    };
    let bubble_left = Signal::derive(shown_left);
    let bubble_top = Signal::derive(move || {
        let y = shown_y();
        y - BUBBLE_GAP_PX
    });
    let bubble_align = Signal::derive(move || {
        let index = reading.shown_index();
        let total = count.get();
        bubble_align_of(index, total)
    });
    let is_active = Signal::derive(move || reading.is_active());
    let plot_label = move || {
        let current = title.get();
        format!("{current}. Use the arrow keys to read each value.")
    };
    let tick_labels = move || {
        let current = scale.get();
        let labels = current.ticks.iter().map(|tick| {
            let top = y_of(*tick, current.top);
            let top_px = px_of(top);
            let style = format!("top:{top_px}");
            let text = format_value.run(*tick);
            view! {
                <span
                    class="text-muted-foreground absolute right-2.5 -translate-y-1/2 text-[11px] tabular-nums"
                    style=style
                >
                    {text}
                </span>
            }
        });
        labels.collect_view()
    };
    let grid_lines = move || {
        let current = scale.get();
        let lines = current.ticks.iter().map(|tick| {
            let y = y_of(*tick, current.top);
            let y_text = y.to_string();
            view! {
                <line
                    x1="0"
                    x2=VIEW_WIDTH.to_string()
                    y1=y_text.clone()
                    y2=y_text
                    stroke-width="1"
                    vector-effect="non-scaling-stroke"
                    class="stroke-border"
                />
            }
        });
        lines.collect_view()
    };
    let axis_labels = move || {
        let total = count.get();
        points.with(|current| {
            let labels = current.iter().enumerate().map(|(index, point)| {
                let left = left_of(index, total);
                let style = format!("left:{left}");
                let phone_class = phone_class_of(index, total);
                let last_class = last_class_of(index, total);
                let class = cn(&[AXIS_LABEL, phone_class, last_class]);
                view! {
                    <span class=class style=style>
                        {point.axis_label}
                    </span>
                }
            });
            labels.collect_view()
        })
    };
    let rows = move || {
        points.with(|current| {
            let rows = current.iter().map(|point| {
                let text = format_value.run(point.value);
                view! {
                    <tr>
                        <th scope="row">{point.label}</th>
                        <td>{text}</td>
                    </tr>
                }
            });
            rows.collect_view()
        })
    };
    view! {
        <div class="flex flex-col">
            <div class="grid grid-cols-[2.75rem_minmax(0,1fr)]">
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
                    <svg
                        aria-hidden="true"
                        viewBox=VIEW_BOX
                        preserveAspectRatio="none"
                        class="absolute inset-0 size-full overflow-visible"
                    >
                        {grid_lines}
                        <path d=area_path class="fill-primary/[0.08]" />
                        <path
                            d=line_path
                            fill="none"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            vector-effect="non-scaling-stroke"
                            class="stroke-primary"
                        />
                    </svg>
                    <Show when=move || is_active.get()>
                        <span
                            aria-hidden="true"
                            class="bg-foreground/15 pointer-events-none absolute inset-y-0 w-px"
                            style=guide_style
                        ></span>
                    </Show>
                    <span
                        aria-hidden="true"
                        class="bg-primary ring-card pointer-events-none absolute top-0 size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2"
                        style=last_dot_style
                    ></span>
                    <Show when=move || is_active.get()>
                        <span
                            aria-hidden="true"
                            class="bg-card ring-primary pointer-events-none absolute size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2"
                            style=ring_style
                        ></span>
                    </Show>
                    <ChartBubble
                        left=bubble_left
                        top=bubble_top
                        align=bubble_align
                        is_visible=is_active
                    >
                        <span class="text-muted-foreground">
                            {move || shown_point().label}
                        </span>
                        <span class="text-[13px] font-medium tabular-nums">{shown_value}</span>
                    </ChartBubble>
                </div>
                <span aria-hidden="true"></span>
                <div aria-hidden="true" class="relative mt-2 h-4">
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
                            <th scope="col">"Period"</th>
                            <th scope="col">{move || value_heading.get()}</th>
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        </div>
    }
}

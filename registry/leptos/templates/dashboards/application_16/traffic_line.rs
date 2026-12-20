use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::progress::number_text;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::chat_motion::Swap;

use super::chart_card::ChartCard;
use super::chart_math::{
    GRID_STEPS, Scale, VIEW_WIDTH, area_path_of, line_path_of, nice_scale_of, points_of, share_of,
};
use super::data::SectionId;
use super::format::{COMPACT_FORMAT, COUNT_FORMAT, format_count};
use super::morph_path::MorphPath;
use super::period_data::{PeriodData, TRAFFIC_POINTS};
use super::use_reading::{ReadingMode, use_reading};

const PLOT_HEIGHT: f64 = 176.0;

const PLOT_STYLE: &str = "height:176px";

const MIDDLE_POINT: usize = TRAFFIC_POINTS / 2;

const LAST_POINT: usize = TRAFFIC_POINTS - 1;

const LINE_STROKE: &str = "fill-none stroke-2 [stroke-linecap:round] [stroke-linejoin:round]";

const GUIDE: &str = "pointer-events-none absolute inset-y-0 left-0 w-0 transition-[opacity,transform] duration-150 ease-(--ease-out-strong)";

const SLIDER: &str = "focus-visible:ring-ring/25 @container relative touch-pan-y rounded-md outline-none focus-visible:ring-[3px]";

fn grid_top_of(step: usize) -> f64 {
    let share = step as f64 / GRID_STEPS as f64;
    PLOT_HEIGHT - share * PLOT_HEIGHT
}

/// A `top` as React writes a number: in pixels, and a bare 0.
fn top_style_of(top: f64) -> String {
    if top == 0.0 {
        return String::from("top:0");
    }
    let number = number_text(top);
    format!("top:{number}px")
}

fn readout_class_of(is_reading: bool) -> &'static str {
    if is_reading {
        return "opacity-100";
    }
    "opacity-0"
}

fn largest_of(data: &PeriodData) -> f64 {
    let mut largest = f64::NEG_INFINITY;
    let values = data.traffic.iter().chain(&data.previous_traffic);
    for value in values {
        largest = largest.max(*value);
    }
    largest
}

fn reading_caption_of(
    is_reading: bool,
    data: &PeriodData,
    label: &str,
    current: f64,
    previous: f64,
) -> String {
    if !is_reading {
        return data.visits_change.clone();
    }
    let current_count = format_count(current);
    let previous_count = format_count(previous);
    format!("{label}: {current_count} a day, {previous_count} before")
}

fn view_box() -> String {
    format!("0 0 {VIEW_WIDTH} {PLOT_HEIGHT}")
}

fn tick_label(scale: Memo<Scale>, step: usize) -> impl IntoView {
    let tick = Signal::derive(move || scale.with(|current| current.ticks[step]));
    let top = grid_top_of(step);
    let style = top_style_of(top);
    view! {
        <span
            class="text-muted-foreground absolute right-0 -translate-y-1/2 text-[11px]"
            style=style
        >
            <MotionNumber value=tick format=COMPACT_FORMAT />
        </span>
    }
}

fn grid_line(step: usize) -> impl IntoView {
    let top = grid_top_of(step);
    let style = top_style_of(top);
    view! {
        <span
            aria-hidden="true"
            class="hairline-t border-border pointer-events-none absolute inset-x-0"
            style=style
        ></span>
    }
}

fn axis_label(data: Signal<&'static PeriodData>, point: usize) -> impl IntoView {
    let label = Signal::derive(move || {
        let current = data.get();
        current.bucket_labels[point].clone()
    });
    view! { <Swap swap_key=label>{label.get_untracked()}</Swap> }
}

/// Average visits a day across the period, against the same span before it. The plot reads
/// each point under the pointer or the arrow keys.
#[component]
pub fn TrafficLine(#[prop(into)] data: Signal<&'static PeriodData>) -> impl IntoView {
    let count = Signal::derive(|| TRAFFIC_POINTS);
    let reading = use_reading(count, ReadingMode::Point);
    let is_reading = Memo::new(move |_| reading.is_reading());
    let scale = Memo::new(move |_| {
        let current = data.get();
        let largest = largest_of(current);
        nice_scale_of(largest)
    });
    let max = move || scale.with(|current| current.max);
    let area_path = Signal::derive(move || {
        let current = data.get();
        let top = max();
        let points = points_of(&current.traffic, top, PLOT_HEIGHT);
        area_path_of(&points, PLOT_HEIGHT)
    });
    let previous_path = Signal::derive(move || {
        let current = data.get();
        let top = max();
        let points = points_of(&current.previous_traffic, top, PLOT_HEIGHT);
        line_path_of(&points)
    });
    let current_path = Signal::derive(move || {
        let current = data.get();
        let top = max();
        let points = points_of(&current.traffic, top, PLOT_HEIGHT);
        line_path_of(&points)
    });
    let index = move || reading.shown_index();
    let current_value = move || {
        let current = data.get();
        let position = index();
        let visits = current.traffic[position];
        visits.round()
    };
    let previous_value = move || {
        let current = data.get();
        let position = index();
        let visits = current.previous_traffic[position];
        visits.round()
    };
    let label = move || {
        let current = data.get();
        let position = index();
        current.bucket_labels[position].clone()
    };
    let caption = Signal::derive(move || {
        let current = data.get();
        let is_read = is_reading.get();
        let point_label = label();
        let visits = current_value();
        let visits_before = previous_value();
        reading_caption_of(is_read, current, &point_label, visits, visits_before)
    });
    let spoken = move || {
        let point_label = label();
        let visits = current_value();
        let visits_before = previous_value();
        let current_count = format_count(visits);
        let previous_count = format_count(visits_before);
        format!(
            "{point_label}, {current_count} visits a day, {previous_count} in the period before"
        )
    };
    let guide_style = move || {
        let position = index() as f64;
        let share = position / LAST_POINT as f64;
        let percent = share * 100.0;
        let travel = number_text(percent);
        format!("transform:translateX({travel}cqw)")
    };
    let guide_class = move || {
        let readout = readout_class_of(is_reading.get());
        cn(&[GUIDE, readout])
    };
    let current_top = move || {
        let visits = current_value();
        let top = max();
        let share = share_of(visits, top);
        let top = PLOT_HEIGHT - share * PLOT_HEIGHT;
        top_style_of(top)
    };
    let previous_top = move || {
        let visits = previous_value();
        let top = max();
        let share = share_of(visits, top);
        let top = PLOT_HEIGHT - share * PLOT_HEIGHT;
        top_style_of(top)
    };
    let reference_label = Signal::derive(move || {
        let months = data.get().months;
        format!("The {months} months before")
    });
    let total = Signal::derive(move || data.get().total_visits);
    let idle_caption = move || {
        let is_idle = !is_reading.get();
        is_idle.then(|| {
            view! {
                <Swap swap_key=caption class="text-muted-foreground text-xs">
                    {caption.get_untracked()}
                </Swap>
            }
        })
    };
    let reading_caption = move || {
        let is_shown = is_reading.get();
        is_shown.then(|| {
            view! { <p class="text-muted-foreground text-xs">{move || caption.get()}</p> }
        })
    };
    let ticks = move || {
        let steps = 0..=GRID_STEPS;
        let views = steps.map(|step| tick_label(scale, step));
        views.collect_view()
    };
    let lines = move || {
        let steps = 0..=GRID_STEPS;
        let views = steps.map(grid_line);
        views.collect_view()
    };
    let previous_class = cn(&[LINE_STROKE, "stroke-foreground/40 [stroke-dasharray:4_4]"]);
    let current_class = cn(&[LINE_STROKE, "stroke-primary"]);
    let description = move || {
        view! { <p class="text-muted-foreground text-xs">"Average visits per day"</p> }
    };
    view! {
        <ChartCard title="Traffic" section=SectionId::Traffic description=description>
            <div class="flex flex-col gap-1">
                <p class="flex items-baseline gap-1.5">
                    <MotionNumber
                        value=total
                        format=COUNT_FORMAT
                        class="text-2xl leading-8 font-semibold"
                    />
                    <span class="text-muted-foreground text-[13px]">"visits"</span>
                </p>
                {idle_caption}
                {reading_caption}
            </div>
            <div class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-2">
                <div aria-hidden="true" class="relative w-9 shrink-0" style=PLOT_STYLE>
                    {ticks}
                </div>
                <div
                    role="slider"
                    tabindex="0"
                    aria-label="Visits per day. The arrow keys read each point"
                    aria-orientation="horizontal"
                    aria-valuemin="0"
                    aria-valuemax=LAST_POINT.to_string()
                    aria-valuenow=move || index().to_string()
                    aria-valuetext=spoken
                    class=SLIDER
                    style=PLOT_STYLE
                    on:pointermove=move |event| reading.read_from_pointer(&event)
                    on:pointerleave=move |_| reading.stop_reading()
                    on:keydown=move |event| reading.read_from_keys(&event)
                    on:blur=move |_| reading.stop_reading()
                >
                    {lines}
                    <svg
                        aria-hidden="true"
                        viewBox=view_box()
                        preserveAspectRatio="none"
                        class="pointer-events-none absolute inset-0 size-full overflow-visible"
                    >
                        <MorphPath d=area_path class="fill-primary/10" />
                        <MorphPath d=previous_path class=previous_class />
                        <MorphPath d=current_path class=current_class />
                    </svg>
                    <div aria-hidden="true" class=guide_class style=guide_style>
                        <span class="bg-foreground/15 absolute inset-y-0 w-px -translate-x-1/2"></span>
                        <span
                            class="bg-foreground/40 ring-card absolute size-2 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2"
                            style=previous_top
                        ></span>
                        <span
                            class="bg-primary ring-card absolute size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2"
                            style=current_top
                        ></span>
                    </div>
                </div>
                <div
                    aria-hidden="true"
                    class="text-muted-foreground col-start-2 mt-2 flex h-4 justify-between text-[11px] tabular-nums"
                >
                    {axis_label(data, 0)}
                    {axis_label(data, MIDDLE_POINT)}
                    {axis_label(data, LAST_POINT)}
                </div>
            </div>
            <ul class="text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-1 text-xs">
                <li class="flex items-center gap-1.5">
                    <span aria-hidden="true" class="bg-primary h-0.5 w-4 rounded-full"></span>
                    "This period"
                </li>
                <li class="flex items-center gap-1.5">
                    <span
                        aria-hidden="true"
                        class="border-foreground/40 w-4 border-t-2 border-dashed"
                    ></span>
                    <Swap swap_key=reference_label>{reference_label.get_untracked()}</Swap>
                </li>
            </ul>
        </ChartCard>
    }
}

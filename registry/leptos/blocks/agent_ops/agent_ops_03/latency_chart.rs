use leptos::prelude::*;
use ndekoui_leptos::motion::CubicBezier;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;

use super::data::Service;

const VIEW_WIDTH: f64 = 1000.0;

const PLOT_HEIGHT: f64 = 168.0;

const VIEW_BOX: &str = "0 0 1000 168";

const PLOT_STYLE: &str = "height:168px";

/// How long the lines take to move to their new shape, as `MOVE`.
const MOVE_MS: f64 = 450.0;

const MOVE_EASE: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

const P50_SERIES: SeriesSlot = SeriesSlot::One;

const P95_SERIES: SeriesSlot = SeriesSlot::Two;

/// The three ticks, top first: their share of the chart's top, the top of
/// their label and the height of their line.
static TICKS: [(f64, &str, &str); 3] = [
    (1.0, "top:0", "0"),
    (0.5, "top:84px", "84"),
    (0.0, "top:168px", "168"),
];

const VALUE: &str = "text-lg leading-7 font-semibold transition-colors duration-300 @md:text-xl";

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const TARGET_LINE: &str = "pointer-events-none absolute inset-x-0 top-0 transition-transform duration-[450ms] ease-(--ease-in-out-strong)";

fn y_of(value_ms: f64, top_ms: f64) -> f64 {
    let share = value_ms / top_ms;
    let floored = share.max(0.0);
    let bounded = floored.min(1.0);
    PLOT_HEIGHT - bounded * PLOT_HEIGHT
}

/// The heights of both lines, p50 first, then p95.
fn ys_of(service: &Service) -> Vec<f64> {
    let top_ms = f64::from(service.top_ms);
    let mut ys = Vec::new();
    for value_ms in service.p50.iter().chain(&service.p95) {
        let value = f64::from(*value_ms);
        let y = y_of(value, top_ms);
        ys.push(y);
    }
    ys
}

/// The p50 heights and the p95 heights.
fn halves_of(ys: &[f64]) -> (&[f64], &[f64]) {
    let middle = ys.len() / 2;
    ys.split_at(middle)
}

fn command_of(hour: usize, count: usize, y: f64) -> String {
    let last_hour = count.saturating_sub(1);
    let position = hour as f64;
    let span = last_hour as f64;
    let share = position / span;
    let x = share * VIEW_WIDTH;
    if hour == 0 {
        return format!("M{x:.1} {y:.1}");
    }
    format!("L{x:.1} {y:.1}")
}

fn path_of(ys: &[f64]) -> String {
    let count = ys.len();
    let mut commands = Vec::new();
    for (hour, y) in ys.iter().enumerate() {
        commands.push(command_of(hour, count, *y));
    }
    commands.join(" ")
}

/// 80 ms, 900 ms, 2.4 s.
fn format_ms(value_ms: f64) -> String {
    if value_ms < 1000.0 {
        return format!("{value_ms} ms");
    }
    let seconds = value_ms / 1000.0;
    format!("{seconds:.1} s")
}

fn hour_label_of(hour: usize, count: usize) -> String {
    let hours_ago = count - 1 - hour;
    if hours_ago == 0 {
        return "Now".to_string();
    }
    format!("{hours_ago} h ago")
}

fn p95_tone_of(is_over_target: bool) -> &'static str {
    if is_over_target {
        return "text-warning-foreground";
    }
    "text-foreground"
}

/// The value of the last hour.
fn now_of(values: &[u32]) -> u32 {
    let last = values.last();
    last.copied().unwrap_or(0)
}

fn stroke_of(series: SeriesSlot) -> String {
    let color = series_color_of(series);
    format!("stroke:{color}")
}

/// The heights `amount` of the way from one shape to the other.
fn mixed_ys_of(from: &[f64], to: &[f64], amount: f64) -> Vec<f64> {
    let mut mixed = Vec::new();
    for (start, end) in from.iter().zip(to) {
        let span = end - start;
        mixed.push(start + span * amount);
    }
    mixed
}

/// One frame of a move, then the next, until the move is done or a newer
/// one took over.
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

/// The heights of the lines' points, moving to each new shape as motion
/// morphs a path's `d`, or put there at once under reduced motion. The
/// first shape is drawn at rest.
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

/// One figure over the chart: a label, with the dot of its line when it
/// has one, and a value in milliseconds.
#[component]
fn Figure(
    label: &'static str,
    #[prop(optional)] series: Option<SeriesSlot>,
    #[prop(into)] value_ms: Signal<f64>,
    #[prop(into, optional)] class: Signal<&'static str>,
) -> impl IntoView {
    let dot = series.map(|slot| {
        let color = series_color_of(slot);
        let style = format!("background-color:{color}");
        view! { <span aria-hidden="true" style=style class="size-2 shrink-0 rounded-full"></span> }
    });
    let value_class = move || cn(&[VALUE, class.get()]);

    view! {
        <div class="flex min-w-0 flex-col gap-0.5">
            <dt class="text-muted-foreground flex items-center gap-1.5 text-xs">{dot}{label}</dt>
            <dd class=value_class>
                <MotionNumber value=value_ms suffix=" ms" />
            </dd>
        </div>
    }
}

/// The response time of one service over the last 24 hours: p50 and p95
/// lines under the target, with the values of the last hour over them.
/// The lines move to the shape of each new service.
#[component]
pub fn LatencyChart(#[prop(into)] service: Signal<&'static Service>) -> impl IntoView {
    let target_ys = Memo::new(move |_| ys_of(service.get()));
    let ys = use_moved_ys(target_ys);
    let p50_path = move || {
        ys.with(|current| {
            let (p50, _) = halves_of(current);
            path_of(p50)
        })
    };
    let p95_path = move || {
        ys.with(|current| {
            let (_, p95) = halves_of(current);
            path_of(p95)
        })
    };
    let service_key = Signal::derive(move || service.get().id.value().to_string());
    let measure = move || {
        let measure = service.get().measure;
        format!("{measure}, last 24 hours")
    };
    let p50_now = Signal::derive(move || {
        let now = now_of(&service.get().p50);
        f64::from(now)
    });
    let p95_now = Signal::derive(move || {
        let now = now_of(&service.get().p95);
        f64::from(now)
    });
    let target_value = Signal::derive(move || f64::from(service.get().target_ms));
    let p95_class = Signal::derive(move || {
        let target_ms = target_value.get();
        let is_over_target = p95_now.get() > target_ms;
        p95_tone_of(is_over_target)
    });
    let target_style = move || {
        let current = service.get();
        let target_ms = f64::from(current.target_ms);
        let top_ms = f64::from(current.top_ms);
        let target_y = y_of(target_ms, top_ms);
        format!("transform:translateY({target_y}px)")
    };
    let title = move || {
        let name = service.get().name;
        format!("{name}: response time over 24 hours")
    };
    let tick_labels = move || {
        let labels = TICKS.iter().map(|&(share, top_style, _)| {
            let label = Signal::derive(move || {
                let top_ms = f64::from(service.get().top_ms);
                let tick_ms = top_ms * share;
                format_ms(tick_ms)
            });
            view! {
                <span
                    class="text-muted-foreground absolute right-2.5 -translate-y-1/2 text-[11px] tabular-nums"
                    style=top_style
                >
                    <Swap swap_key=label>{move || label.get()}</Swap>
                </span>
            }
        });
        labels.collect_view()
    };
    let grid_lines = TICKS.iter().map(|&(_, _, y)| {
        view! {
            <line
                x1="0"
                x2="1000"
                y1=y
                y2=y
                stroke-width="1"
                vector-effect="non-scaling-stroke"
                class="stroke-border"
            />
        }
    });
    let grid_lines = grid_lines.collect_view();
    let rows = move || {
        let current = service.get();
        let count = current.p50.len();
        let hours = current.p50.iter().zip(&current.p95);
        let rows = hours.enumerate().map(|(hour, (p50_ms, p95_ms))| {
            let label = hour_label_of(hour, count);
            let p50_value = f64::from(*p50_ms);
            let p95_value = f64::from(*p95_ms);
            let p50_text = format_ms(p50_value);
            let p95_text = format_ms(p95_value);
            view! {
                <tr>
                    <th scope="row">{label}</th>
                    <td>{p50_text}</td>
                    <td>{p95_text}</td>
                </tr>
            }
        });
        rows.collect_view()
    };

    view! {
        <section aria-label="Response time" class=CARD>
            <header class="flex items-start justify-between gap-3">
                <div class="flex min-w-0 flex-col gap-0.5">
                    <h2 class="text-sm font-medium">
                        <Swap swap_key=service_key>{move || service.get().name}</Swap>
                    </h2>
                    <p class="text-muted-foreground text-xs">
                        <Swap swap_key=service_key>{measure}</Swap>
                    </p>
                </div>
                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
            </header>

            <dl class="grid grid-cols-3 gap-3">
                <Figure label="p50 now" series=P50_SERIES value_ms=p50_now />
                <Figure label="p95 now" series=P95_SERIES value_ms=p95_now class=p95_class />
                <Figure label="Target" value_ms=target_value />
            </dl>

            <div class="grid grid-cols-[2.75rem_minmax(0,1fr)]">
                <div aria-hidden="true" class="relative" style=PLOT_STYLE>
                    {tick_labels}
                </div>
                <div aria-hidden="true" class="relative" style=PLOT_STYLE>
                    <svg
                        viewBox=VIEW_BOX
                        preserveAspectRatio="none"
                        class="absolute inset-0 size-full overflow-visible"
                    >
                        {grid_lines}
                        <path
                            d=p95_path
                            fill="none"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            vector-effect="non-scaling-stroke"
                            style=stroke_of(P95_SERIES)
                        />
                        <path
                            d=p50_path
                            fill="none"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            vector-effect="non-scaling-stroke"
                            style=stroke_of(P50_SERIES)
                        />
                    </svg>
                    <div style=target_style class=TARGET_LINE>
                        <span class="bg-foreground/35 absolute inset-x-0 top-0 h-(--hairline)"></span>
                        <span class="text-muted-foreground absolute end-0 -top-4 text-[11px] leading-4">
                            "Target"
                        </span>
                    </div>
                </div>
                <span aria-hidden="true"></span>
                <div aria-hidden="true" class="text-muted-foreground mt-2 flex justify-between text-[11px]">
                    <span>"24 h ago"</span>
                    <span>"12 h ago"</span>
                    <span>"Now"</span>
                </div>
            </div>

            <div class="sr-only">
                <table>
                    <caption>{title}</caption>
                    <thead>
                        <tr>
                            <th scope="col">"Hour"</th>
                            <th scope="col">"p50"</th>
                            <th scope="col">"p95"</th>
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        </section>
    }
}

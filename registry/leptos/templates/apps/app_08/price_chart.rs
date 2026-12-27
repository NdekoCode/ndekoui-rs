use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::segments::{Segment, Segments};

use super::geometry::{Cell, Mark};
use super::looks::move_look_of;
use super::model::{Desk, INTERVALS};

const WICK: &str = "absolute left-1/2 w-px -translate-x-1/2";

const BODY: &str = "absolute inset-x-[15%] rounded-[1px]";

const VOLUME: &str = "absolute inset-x-[15%] bottom-0 rounded-t-[1px] opacity-35";

fn ink_of(is_up: bool) -> &'static str {
    if is_up {
        return "bg-success";
    }
    "bg-destructive"
}

fn column_look_of(is_pointed: bool) -> &'static str {
    if is_pointed {
        return "bg-foreground/[0.07] relative min-w-0 flex-1";
    }
    "relative min-w-0 flex-1"
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowRight" => 1,
        "ArrowLeft" => -1,
        _ => 0,
    }
}

fn interval_segments() -> Vec<Segment> {
    let intervals = INTERVALS.iter();
    let segments = intervals.map(|interval| Segment::new(interval.0, interval.0));
    segments.collect()
}

#[component]
fn Column(cell: Cell, desk: RwSignal<Desk>) -> impl IntoView {
    let index = cell.index;
    let ink = ink_of(cell.is_up);
    let is_pointed = Memo::new(move |_| desk.with(|desk| desk.pointed == Some(index)));
    view! {
        <div
            on:pointerenter=move |_| desk.update(|desk| desk.point_at(Some(index)))
            class=move || column_look_of(is_pointed.get())
        >
            <div class="absolute inset-x-0 top-0 h-[80%]">
                <span class=cn(&[WICK, ink]) style=cell.wick></span>
                <span class=cn(&[BODY, ink]) style=cell.body></span>
            </div>
            <div class="absolute inset-x-0 bottom-0 h-[16%]">
                <span class=cn(&[VOLUME, ink]) style=cell.volume></span>
            </div>
        </div>
    }
}

fn grid_line_of(mark: Mark) -> impl IntoView {
    view! { <span class="bg-foreground/[0.06] absolute inset-x-0 h-px" style=mark.style></span> }
}

fn axis_label_of(mark: Mark) -> impl IntoView {
    view! {
        <span class="text-muted-foreground absolute end-0 -translate-y-1/2" style=mark.style>
            {mark.label}
        </span>
    }
}

fn entry_line_of(entry: Mark) -> impl IntoView {
    view! {
        <span
            class="border-primary absolute inset-x-0 z-10 border-t border-dashed"
            style=entry.style
        >
            <span class="bg-card text-primary-ink absolute start-0 bottom-0.5 rounded-sm px-1 text-xs tabular-nums">
                "Your average " {entry.label}
            </span>
        </span>
    }
}

#[component]
pub fn PriceChart(desk: RwSignal<Desk>) -> impl IntoView {
    let quote = Memo::new(move |_| desk.with(Desk::quote));
    let frame = Memo::new(move |_| desk.with(Desk::frame));
    let reading = Memo::new(move |_| desk.with(Desk::candle_reading));
    let interval = Signal::derive(move || desk.with(Desk::interval_label));
    let segments = Signal::derive(interval_segments);
    let change_interval = Callback::new(move |label: String| {
        desk.update(|desk| desk.change_interval(&label));
    });
    let chart_label = move || {
        let symbol = quote.get().symbol;
        format!("Candles of {symbol}, arrow keys read each one")
    };
    let walk = move |event: ev::KeyboardEvent| {
        let step = step_of(&event.key());
        if step == 0 {
            return;
        }
        event.prevent_default();
        desk.update(|desk| desk.step_pointed(step));
    };
    let lines = move || {
        let marks = frame.get().marks;
        marks.into_iter().map(grid_line_of).collect_view()
    };
    let entry = move || frame.get().entry.map(entry_line_of);
    let columns = move || {
        let cells = frame.get().cells;
        cells
            .into_iter()
            .map(|cell| view! { <Column cell=cell desk=desk /> })
            .collect_view()
    };
    let labels = move || {
        let marks = frame.get().marks;
        marks.into_iter().map(axis_label_of).collect_view()
    };
    let times = move || {
        let times = frame.get().times;
        times
            .into_iter()
            .map(|time| view! { <span>{time}</span> })
            .collect_view()
    };
    view! {
        <div class="flex shrink-0 flex-wrap items-center justify-between gap-x-4 gap-y-2 px-3 pt-3">
            <div class="flex min-w-0 items-baseline gap-2">
                <h2 class="text-lg font-semibold">{move || quote.get().symbol}</h2>
                <span class="text-lg tabular-nums">{move || quote.get().price}</span>
                <span class=move || {
                    cn(&["text-[13px]", move_look_of(quote.get().is_up)])
                }>{move || quote.get().change}</span>
                <span class="text-muted-foreground hidden truncate text-xs @2xl:inline">
                    {move || quote.get().name}
                    ", "
                    {move || quote.get().sector}
                </span>
            </div>
            <Segments
                label="Candle length"
                value=interval
                segments=segments
                on_value_change=change_interval
            />
        </div>
        <p class="text-muted-foreground shrink-0 px-3 py-2 text-xs whitespace-pre-wrap tabular-nums">
            {move || reading.get()}
        </p>
        <div class="flex min-h-56 flex-1 px-3">
            <div
                role="group"
                tabindex="0"
                aria-label=chart_label
                on:keydown=walk
                on:pointerleave=move |_| desk.update(|desk| desk.point_at(None))
                class="focus-visible:ring-ring/25 relative flex min-w-0 flex-1 rounded-md outline-none focus-visible:ring-[3px]"
            >
                <div
                    aria-hidden="true"
                    class="pointer-events-none absolute inset-x-0 top-0 h-[80%]"
                >
                    {lines}
                    {entry}
                </div>
                {columns}
            </div>
            <div aria-hidden="true" class="relative w-14 shrink-0 text-xs tabular-nums">
                <div class="absolute inset-x-0 top-0 h-[80%]">
                    {labels}
                    <span
                        class="bg-foreground text-background absolute end-0 -translate-y-1/2 rounded-sm px-1 py-0.5"
                        style=move || frame.get().last.style
                    >
                        {move || frame.get().last.label}
                    </span>
                </div>
            </div>
        </div>
        <div
            aria-hidden="true"
            class="text-muted-foreground flex shrink-0 justify-between py-2 ps-3 pe-17 text-xs tabular-nums"
        >
            {times}
        </div>
    }
}

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, use_drag,
};

use crate::components::lib::words::count_of;

use super::plan::{Plan, Zoom, is_too_early, plan_named, span_text, ticks_of, weekends_of};

const SCROLLER: &str = "bg-card hairline-ring ring-border overflow-x-auto overscroll-x-contain rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SHEET: &str =
    "relative w-[calc(var(--names)+var(--chart))] min-w-full [--names:8.5rem] sm:[--names:11rem]";

const NAME: &str = "bg-card hairline-r border-border sticky start-0 z-20 flex w-(--names) shrink-0 items-center px-3";

const ROW: &str = "group/row hover:bg-foreground/[0.02] flex h-10 transition-colors duration-150";

const TICK: &str = "text-muted-foreground absolute inset-y-0 flex items-center gap-1 overflow-hidden ps-1.5 text-xs whitespace-nowrap tabular-nums";

const BAR: &str = "focus-visible:ring-ring/50 relative flex h-6 w-full cursor-pointer items-center overflow-hidden rounded-md text-xs outline-none select-none focus-visible:ring-[3px] aria-pressed:ring-2 aria-pressed:ring-foreground/40";

const BAR_MOVES: &str = "cursor-grab touch-none active:cursor-grabbing";

const DIAMOND: &str = "focus-visible:ring-ring/50 mx-auto block size-3.5 shrink-0 rotate-45 cursor-pointer rounded-[3px] outline-none focus-visible:ring-[3px] aria-pressed:ring-2 aria-pressed:ring-foreground/40";

const GRIP: &str = "after:bg-foreground/40 absolute inset-y-0 end-0 flex w-2.5 cursor-ew-resize touch-none items-center justify-center opacity-0 transition-opacity duration-150 group-focus-within/bar:opacity-100 group-hover/bar:opacity-100 after:h-3 after:w-0.5 after:rounded-full pointer-coarse:opacity-100";

const PLACE: &str = "group/bar absolute inset-y-0 start-0 z-10 flex items-center transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const ROW_HEIGHT: f64 = 40.0;

const TURN: f64 = 6.0;

const ROOM_FOR_TEXT: f64 = 52.0;

const STILL: DragLimits = DragLimits::Sides(BoxSides {
    left: Some(0.0),
    right: Some(0.0),
    top: Some(0.0),
    bottom: Some(0.0),
});

#[derive(Clone, Debug, PartialEq)]
struct Link {
    id: String,
    path: String,
    is_broken: bool,
}

fn link_path_of(from: Plan, to: Plan, rows: (usize, usize), width: f64) -> String {
    let start_x = from.end() as f64 * width;
    let end_x = to.start as f64 * width;
    let start_y = (rows.0 as f64 + 0.5) * ROW_HEIGHT;
    let end_y = (rows.1 as f64 + 0.5) * ROW_HEIGHT;
    let out_x = start_x + TURN;
    let in_x = end_x - TURN;
    let gap_y = (rows.0 as f64 + 1.0) * ROW_HEIGHT;
    let arrow = "m-4 -3.5l4 3.5l-4 3.5";
    if out_x <= in_x {
        return format!("M{start_x} {start_y}H{out_x}V{end_y}H{end_x}{arrow}");
    }
    format!("M{start_x} {start_y}H{out_x}V{gap_y}H{in_x}V{end_y}H{end_x}{arrow}")
}

fn links_of(plans: &[Plan], width: f64) -> Vec<Link> {
    let mut links = Vec::new();
    for (row, plan) in plans.iter().enumerate() {
        for id in plan.after {
            let from_row = plans.iter().position(|listed| listed.id == *id);
            let from = plan_named(plans, id);
            let (Some(from_row), Some(from)) = (from_row, from) else {
                continue;
            };
            links.push(Link {
                id: format!("{id}-{}", plan.id),
                path: link_path_of(from, *plan, (from_row, row), width),
                is_broken: plan.start < from.end(),
            });
        }
    }
    links
}

fn link_class_of(is_broken: bool) -> &'static str {
    if is_broken {
        return "stroke-destructive transition-colors duration-150";
    }
    "stroke-foreground/35 transition-colors duration-150"
}

fn span_style_of(day: i64, length: i64, width: f64) -> String {
    let left = day as f64 * width;
    let size = length as f64 * width;
    format!("left:{left}px;width:{size}px")
}

fn place_style_of(plan: Plan, width: f64) -> String {
    let left = plan.start as f64 * width;
    let size = plan.length as f64 * width;
    format!("transform:translateX({left}px);width:{size}px")
}

fn still_if(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "transition-none";
    }
    ""
}

fn bar_style_of(plan: Plan) -> String {
    let color = plan.color;
    format!("background:color-mix(in oklab, {color} 24%, var(--card))")
}

fn fill_style_of(plan: Plan) -> String {
    let color = plan.color;
    let share = f64::from(plan.progress) / 100.0;
    format!("background:color-mix(in oklab, {color} 48%, var(--card));transform:scaleX({share})")
}

fn moves_class_of(can_change: bool) -> &'static str {
    if can_change {
        return BAR_MOVES;
    }
    ""
}

fn bar_text_of(plan: Plan, width: f64) -> String {
    let size = plan.length as f64 * width;
    if size < ROOM_FOR_TEXT {
        return String::new();
    }
    if plan.progress > 0 {
        return format!("{}%", plan.progress);
    }
    count_of(plan.length as usize, "day", None)
}

fn bar_label_of(plan: Plan, first: i64, is_early: bool, can_change: bool) -> String {
    let mut label = format!("{}, {}", plan.name, span_text(first, plan));
    if plan.is_milestone {
        label.push_str(", milestone");
    }
    if plan.progress > 0 {
        label.push_str(&format!(", {}% done", plan.progress));
    }
    if is_early {
        label.push_str(", starts too early");
    }
    if can_change {
        label.push_str(". Arrow keys move it, Shift and arrow keys change its length");
    }
    label
}

fn days_of_key(key: &str) -> Option<i64> {
    match key {
        "ArrowLeft" => Some(-1),
        "ArrowRight" => Some(1),
        _ => None,
    }
}

fn days_moved_by(info: &PanInfo, width: f64) -> i64 {
    (info.offset.x / width).round() as i64
}

fn chart_style_of(days: i64, width: f64) -> String {
    let size = days as f64 * width;
    format!("--chart:{size}px")
}

fn today_style_of(today: i64, width: f64) -> String {
    let left = (today as f64 + 0.5) * width;
    format!("left:{left}px")
}

fn still_drag(
    on_start: Callback<PanInfo>,
    on_drag: Callback<PanInfo>,
    listens: bool,
) -> DragOptions {
    DragOptions {
        limits: STILL,
        elastic: DragElastic::Off,
        has_momentum: false,
        listens,
        on_start: Some(on_start),
        on_drag: Some(on_drag),
        ..DragOptions::new(Some(DragDirection::X))
    }
}

#[component]
fn GanttBar(
    plan: Memo<Plan>,
    first: i64,
    days: i64,
    #[prop(into)] width: Signal<f64>,
    #[prop(into)] is_early: Signal<bool>,
    #[prop(into)] is_selected: Signal<bool>,
    on_select: Option<Callback<&'static str>>,
    on_grab: Option<Callback<()>>,
    on_change: Option<Callback<Plan>>,
) -> impl IntoView {
    let held = StoredValue::new(plan.get_untracked());
    let can_change = on_change.is_some();
    let grab = Callback::new(move |_: PanInfo| {
        held.set_value(plan.get_untracked());
        if let Some(on_grab) = on_grab {
            on_grab.run(());
        }
    });
    let send = move |next: Plan| {
        let Some(on_change) = on_change else {
            return;
        };
        if next != plan.get_untracked() {
            on_change.run(next);
        }
    };
    let slide = Callback::new(move |info: PanInfo| {
        let by = days_moved_by(&info, width.get_untracked());
        send(held.get_value().moved(by, days));
    });
    let stretch = Callback::new(move |info: PanInfo| {
        let by = days_moved_by(&info, width.get_untracked());
        send(held.get_value().stretched(by, days));
    });
    let bar = use_drag(still_drag(grab, slide, can_change));
    let grip = use_drag(still_drag(grab, stretch, can_change));
    let press_key = move |event: ev::KeyboardEvent| {
        let Some(by) = days_of_key(&event.key()) else {
            return;
        };
        if !can_change {
            return;
        }
        event.prevent_default();
        if let Some(on_grab) = on_grab {
            on_grab.run(());
        }
        let current = plan.get_untracked();
        if event.shift_key() {
            send(current.stretched(by, days));
            return;
        }
        send(current.moved(by, days));
    };
    let select = move |_: ev::MouseEvent| {
        if let Some(on_select) = on_select {
            on_select.run(plan.get_untracked().id);
        }
    };
    let place_classes = move || {
        let is_dragging = bar.is_dragging() || grip.is_dragging();
        cn(&[PLACE, still_if(is_dragging)])
    };
    let label = move || bar_label_of(plan.get(), first, is_early.get(), can_change);
    let is_milestone = plan.get_untracked().is_milestone;
    let color = plan.get_untracked().color;
    let can_stretch = can_change && !is_milestone;
    let mark = match is_milestone {
        true => view! {
            <button
                type="button"
                aria-label=label
                aria-pressed=move || is_selected.get().to_string()
                node_ref=bar.node()
                on:click=select
                on:keydown=press_key
                style=format!("background:{color}")
                class=cn(&[DIAMOND, moves_class_of(can_change)])
            ></button>
        }
        .into_any(),
        false => view! {
            <button
                type="button"
                aria-label=label
                aria-pressed=move || is_selected.get().to_string()
                node_ref=bar.node()
                on:click=select
                on:keydown=press_key
                style=move || bar_style_of(plan.get())
                class=cn(&[BAR, moves_class_of(can_change)])
            >
                <span
                    aria-hidden="true"
                    style=move || fill_style_of(plan.get())
                    class="absolute inset-0 origin-left transition-transform duration-200 motion-reduce:transition-none"
                ></span>
                <span class="relative truncate px-2 tabular-nums">
                    {move || bar_text_of(plan.get(), width.get())}
                </span>
            </button>
        }
        .into_any(),
    };
    let grip = can_stretch
        .then(|| view! { <span aria-hidden="true" node_ref=grip.node() class=GRIP></span> });
    view! {
        <div style=move || place_style_of(plan.get(), width.get()) class=place_classes>
            {mark}
            {grip}
        </div>
    }
}

#[component]
pub fn GanttChart(
    #[prop(into)] label: String,
    #[prop(into)] plans: Signal<Vec<Plan>>,
    first: i64,
    days: i64,
    #[prop(into, optional)] zoom: Signal<Zoom>,
    #[prop(optional)] today: Option<i64>,
    #[prop(into, optional)] selected: Signal<Option<&'static str>>,
    #[prop(into, optional)] on_select: Option<Callback<&'static str>>,
    #[prop(into, optional)] on_grab: Option<Callback<()>>,
    #[prop(into, optional)] on_change: Option<Callback<Plan>>,
) -> impl IntoView {
    let width = Signal::derive(move || zoom.get().day_width());
    let height = move || plans.with(Vec::len) as f64 * ROW_HEIGHT;
    let chart_width = move || days as f64 * width.get();
    let ticks = move || {
        let width = width.get();
        let ticks = ticks_of(zoom.get(), first, days)
            .into_iter()
            .map(move |tick| {
                let number = tick
                    .has_number
                    .then(|| view! { <span class="text-foreground">{tick.number}</span> });
                view! {
                    <span style=span_style_of(tick.day, tick.length, width) class=TICK>
                        {number}
                        {tick.label}
                    </span>
                }
            });
        ticks.collect_view()
    };
    let lines = move || {
        let width = width.get();
        let lines = ticks_of(zoom.get(), first, days)
            .into_iter()
            .map(move |tick| {
                view! {
                    <span
                        style=span_style_of(tick.day, tick.length, width)
                        class="hairline-r border-border/60 absolute inset-y-0"
                    ></span>
                }
            });
        lines.collect_view()
    };
    let weekends = move || {
        let width = width.get();
        let weekends = weekends_of(zoom.get(), first, days)
            .into_iter()
            .map(move |day| {
                view! {
                    <span
                        style=span_style_of(day, 1, width)
                        class="bg-foreground/[0.03] absolute inset-y-0"
                    ></span>
                }
            });
        weekends.collect_view()
    };
    let links = move || {
        let links = plans.with(|plans| links_of(plans, width.get()));
        let links = links
            .into_iter()
            .map(|link| view! { <path d=link.path class=link_class_of(link.is_broken) /> });
        links.collect_view()
    };
    let today_line = today.map(|today| {
        view! {
            <span
                style=move || today_style_of(today, width.get())
                class="bg-primary absolute inset-y-0 w-px"
            ></span>
        }
    });
    let row = move |first_plan: Plan| {
        let id = first_plan.id;
        let plan = Memo::new(move |_| {
            let found = plans.with(|plans| plan_named(plans, id));
            found.unwrap_or(first_plan)
        });
        let is_early = Signal::derive(move || plans.with(|plans| is_too_early(plans, plan.get())));
        let is_selected = Signal::derive(move || selected.get() == Some(id));
        view! {
            <li class=ROW>
                <div class=NAME>
                    <span class="truncate text-[13px]" title=first_plan.name>
                        {first_plan.name}
                    </span>
                </div>
                <div class="relative w-(--chart) shrink-0">
                    <GanttBar
                        plan=plan
                        first=first
                        days=days
                        width=width
                        is_early=is_early
                        is_selected=is_selected
                        on_select=on_select
                        on_grab=on_grab
                        on_change=on_change
                    />
                </div>
            </li>
        }
    };
    view! {
        <div role="group" aria-label=label class=SCROLLER>
            <div style=move || chart_style_of(days, width.get()) class=SHEET>
                <div class="hairline-b border-border flex h-9">
                    <div class=NAME></div>
                    <div aria-hidden="true" class="relative w-(--chart) shrink-0">
                        {ticks}
                    </div>
                </div>
                <div class="relative">
                    <div
                        aria-hidden="true"
                        class="pointer-events-none absolute inset-y-0 start-(--names) w-(--chart)"
                    >
                        {weekends}
                        {lines}
                        {today_line}
                        <svg
                            width=chart_width
                            height=height
                            fill="none"
                            stroke-width="1.5"
                            stroke-linejoin="round"
                            stroke-linecap="round"
                            class="absolute start-0 top-0 overflow-visible"
                        >
                            {links}
                        </svg>
                    </div>
                    <ul>
                        <For each=move || plans.get() key=|plan| plan.id children=row />
                    </ul>
                </div>
            </div>
        </div>
    }
}

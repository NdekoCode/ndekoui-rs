use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PinIcon, PinOffIcon};

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

use super::parts::cells::{GRID_CARD, HINT, TOOLBAR};

const WEEKS: usize = 12;

const FIRST_WIDTH: usize = 144;

const WEEK_WIDTH: usize = 84;

const FULL: u32 = 100;

struct Depot {
    name: &'static str,
    loads: [u32; WEEKS],
}

const DEPOTS: [Depot; 6] = [
    Depot {
        name: "Harbor Row",
        loads: [62, 70, 74, 81, 88, 96, 104, 98, 90, 84, 72, 66],
    },
    Depot {
        name: "Mill Bridge",
        loads: [48, 52, 57, 60, 66, 71, 77, 80, 76, 70, 61, 55],
    },
    Depot {
        name: "Pinecrest",
        loads: [83, 86, 91, 97, 103, 109, 106, 99, 94, 89, 85, 80],
    },
    Depot {
        name: "Quarry Lane",
        loads: [35, 38, 44, 47, 52, 58, 63, 61, 54, 49, 42, 37],
    },
    Depot {
        name: "Saltmarsh",
        loads: [71, 69, 73, 78, 82, 87, 92, 101, 97, 88, 79, 74],
    },
    Depot {
        name: "Windmill Yard",
        loads: [55, 59, 64, 68, 70, 75, 79, 83, 78, 72, 65, 60],
    },
];

const HEAD_CELL: &str = "bg-card text-muted-foreground hairline-b border-border h-10 px-2 text-xs font-medium whitespace-nowrap";

const BODY_CELL: &str = "hairline-b border-border h-10 px-1 text-[13px]";

const STUCK: &str = "bg-card sticky z-10";

const LEFT_EDGE: &str = "after:bg-border after:absolute after:inset-y-0 after:right-0 after:w-(--hairline) after:opacity-0 after:transition-opacity after:duration-150 data-lifted:after:opacity-100";

const RIGHT_EDGE: &str =
    "before:bg-border before:absolute before:inset-y-0 before:left-0 before:w-(--hairline)";

const PIN: &str = "hover:text-foreground hover:bg-foreground/5 focus-visible:ring-ring/40 aria-pressed:text-primary-ink mx-auto flex h-7 cursor-pointer items-center gap-1 rounded-md px-1.5 tabular-nums outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-3 [&_svg]:opacity-60";

const LOAD: &str =
    "flex h-8 items-center justify-center rounded-md tabular-nums transition-colors duration-150";

fn week_label(week: usize) -> String {
    format!("Week {}", week + 1)
}

fn ordered_weeks(pinned: Option<usize>) -> Vec<usize> {
    let others = (0..WEEKS).filter(|week| Some(*week) != pinned);
    let mut weeks: Vec<usize> = pinned.into_iter().collect();
    weeks.extend(others);
    weeks
}

fn average_of(loads: &[u32]) -> u32 {
    let total: u32 = loads.iter().sum();
    total / loads.len() as u32
}

fn load_style_of(load: u32) -> String {
    if load > FULL {
        return String::new();
    }
    let share = load / 5;
    format!("background:color-mix(in oklab, var(--primary) {share}%, transparent)")
}

fn load_class_of(load: u32) -> String {
    if load > FULL {
        return cn(&[LOAD, "bg-warning/15 text-warning-foreground font-medium"]);
    }
    LOAD.to_string()
}

fn pinned_class_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "bg-card sticky z-10 after:bg-border after:absolute after:inset-y-0 after:right-0 after:w-(--hairline)";
    }
    ""
}

fn pinned_style_of(is_pinned: bool) -> String {
    if is_pinned {
        return format!("left:{FIRST_WIDTH}px;width:{WEEK_WIDTH}px");
    }
    format!("width:{WEEK_WIDTH}px")
}

fn first_style() -> String {
    format!("left:0;width:{FIRST_WIDTH}px")
}

fn table_style() -> String {
    let weeks_width = WEEKS * WEEK_WIDTH;
    let total = FIRST_WIDTH + weeks_width + WEEK_WIDTH;
    format!("width:{total}px")
}

fn total_class_of(is_kept: bool) -> &'static str {
    if is_kept {
        return "sticky right-0 z-10";
    }
    "relative"
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn crowded_weeks() -> usize {
    let loads = DEPOTS.iter().flat_map(|depot| depot.loads.iter());
    loads.filter(|load| **load > FULL).count()
}

fn pin_glyph(is_pinned: bool) -> AnyView {
    if is_pinned {
        return view! { <PinOffIcon /> }.into_any();
    }
    view! { <PinIcon /> }.into_any()
}

fn week_head(week: usize, pinned: RwSignal<Option<usize>>) -> impl IntoView {
    let is_pinned = move || pinned.get() == Some(week);
    let toggle = move |_: ev::MouseEvent| {
        let is_pinned = pinned.get_untracked() == Some(week);
        let next = (!is_pinned).then_some(week);
        pinned.set(next);
    };
    view! {
        <th
            scope="col"
            style=move || pinned_style_of(is_pinned())
            class=move || cn(&[HEAD_CELL, pinned_class_of(is_pinned())])
        >
            <button
                type="button"
                aria-pressed=move || is_pinned().to_string()
                aria-label=format!("Pin {} beside the depots", week_label(week))
                class=PIN
                on:click=toggle
            >
                {format!("W{}", week + 1)}
                {move || pin_glyph(is_pinned())}
            </button>
        </th>
    }
}

fn load_cell(load: u32, week: usize, pinned: RwSignal<Option<usize>>) -> impl IntoView {
    let is_pinned = move || pinned.get() == Some(week);
    view! {
        <td
            style=move || pinned_style_of(is_pinned())
            class=move || cn(&[BODY_CELL, pinned_class_of(is_pinned())])
        >
            <span class=load_class_of(load) style=load_style_of(load)>
                {format!("{load}%")}
            </span>
        </td>
    }
}

fn depot_row(
    depot: &'static Depot,
    pinned: RwSignal<Option<usize>>,
    is_scrolled: RwSignal<bool>,
    is_kept: RwSignal<bool>,
) -> impl IntoView {
    let weeks = move || ordered_weeks(pinned.get());
    let total_class = move || {
        let place = total_class_of(is_kept.get());
        cn(&[
            BODY_CELL,
            "bg-card text-center font-medium tabular-nums",
            RIGHT_EDGE,
            place,
        ])
    };
    view! {
        <tr>
            <th
                scope="row"
                data-lifted=move || present_if(is_scrolled.get())
                style=first_style()
                class=cn(&[BODY_CELL, STUCK, LEFT_EDGE, "px-3 text-left font-medium"])
            >
                {depot.name}
            </th>
            <For each=weeks key=|week| *week let:week>
                {load_cell(depot.loads[week], week, pinned)}
            </For>
            <td class=total_class>{format!("{}%", average_of(&depot.loads))}</td>
        </tr>
    }
}

#[component]
pub fn DataGrid02() -> impl IntoView {
    let pinned = RwSignal::new(None::<usize>);
    let is_scrolled = RwSignal::new(false);
    let is_kept = RwSignal::new(true);
    let frame = NodeRef::<Div>::new();
    let weeks = move || ordered_weeks(pinned.get());
    let follow_scroll = move |_: ev::Event| {
        let Some(frame) = frame.get_untracked() else {
            return;
        };
        let is_now = frame.scroll_left() > 0;
        if is_now != is_scrolled.get_untracked() {
            is_scrolled.set(is_now);
        }
    };
    let rows = DEPOTS
        .iter()
        .map(|depot| depot_row(depot, pinned, is_scrolled, is_kept));
    let summary = format!("Illustrative, {} weeks over capacity", crowded_weeks());
    view! {
        <section aria-label="Depot load by week" class=cn(&[GRID_CARD, "max-w-3xl"])>
            <div class=TOOLBAR>
                <h3 class="text-sm font-medium">"Depot load"</h3>
                <p class=HINT>{summary}</p>
                <Label class="ml-auto text-xs font-normal">
                    <Switch
                        checked=is_kept
                        on_checked_change=move |next: bool| is_kept.set(next)
                    />
                    "Keep the average in view"
                </Label>
            </div>
            <div
                node_ref=frame
                class="hairline-t border-border overflow-x-auto overscroll-x-contain"
                tabindex="0"
                role="region"
                aria-label="Weeks, scrolls sideways"
                on:scroll=follow_scroll
            >
                <table
                    class="table-fixed border-separate border-spacing-0"
                    style=table_style()
                >
                    <thead>
                        <tr>
                            <th
                                scope="col"
                                data-lifted=move || present_if(is_scrolled.get())
                                style=first_style()
                                class=cn(&[HEAD_CELL, STUCK, LEFT_EDGE, "px-3 text-left"])
                            >
                                "Depot"
                            </th>
                            <For each=weeks key=|week| *week let:week>
                                {week_head(week, pinned)}
                            </For>
                            <th
                                scope="col"
                                style=format!("width:{WEEK_WIDTH}px")
                                class=move || {
                                    cn(&[HEAD_CELL, RIGHT_EDGE, total_class_of(is_kept.get())])
                                }
                            >
                                "Average"
                            </th>
                        </tr>
                    </thead>
                    <tbody class="[&>tr:last-child>*]:border-b-0">{rows.collect_view()}</tbody>
                </table>
            </div>
        </section>
    }
}

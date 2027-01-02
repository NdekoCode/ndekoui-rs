use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PinIcon, PinOffIcon};

use crate::components::label::Label;
use crate::components::switch::Switch;

use self::parts::cells::{GRID_CARD, HINT, TOOLBAR};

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

fn load_style_of(load: u32) -> Option<String> {
    if load > FULL {
        return None;
    }
    let share = load / 5;
    let style =
        format!("background-color:color-mix(in oklab, var(--primary) {share}%, transparent)");
    Some(style)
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

fn pin_glyph(is_pinned: bool) -> Element {
    if is_pinned {
        return rsx! {
            PinOffIcon {}
        };
    }
    rsx! {
        PinIcon {}
    }
}

fn week_head(week: usize, mut pinned: Signal<Option<usize>>) -> Element {
    let is_pinned = pinned() == Some(week);
    let toggle = move |_| {
        let next = (!is_pinned).then_some(week);
        pinned.set(next);
    };
    rsx! {
        th {
            key: "{week}",
            scope: "col",
            style: pinned_style_of(is_pinned),
            class: cn(&[HEAD_CELL, pinned_class_of(is_pinned)]),
            button {
                r#type: "button",
                aria_pressed: "{is_pinned}",
                aria_label: "Pin {week_label(week)} beside the depots",
                class: PIN,
                onclick: toggle,
                "W{week + 1}"
                {pin_glyph(is_pinned)}
            }
        }
    }
}

fn load_cell(load: u32, week: usize, is_pinned: bool) -> Element {
    rsx! {
        td {
            key: "{week}",
            style: pinned_style_of(is_pinned),
            class: cn(&[BODY_CELL, pinned_class_of(is_pinned)]),
            span { class: load_class_of(load), style: load_style_of(load), "{load}%" }
        }
    }
}

fn depot_row(
    depot: &'static Depot,
    pinned: Option<usize>,
    is_scrolled: bool,
    is_kept: bool,
) -> Element {
    let weeks = ordered_weeks(pinned);
    rsx! {
        tr { key: "{depot.name}",
            th {
                scope: "row",
                "data-lifted": present_if(is_scrolled),
                style: first_style(),
                class: cn(&[BODY_CELL, STUCK, LEFT_EDGE, "px-3 text-left font-medium"]),
                "{depot.name}"
            }
            {weeks.into_iter().map(|week| load_cell(depot.loads[week], week, pinned == Some(week)))}
            td { class: cn(&[BODY_CELL, "bg-card text-center font-medium tabular-nums", RIGHT_EDGE, total_class_of(is_kept)]),
                "{average_of(&depot.loads)}%"
            }
        }
    }
}

#[component]
pub fn DataGrid02() -> Element {
    let pinned = use_signal(|| None::<usize>);
    let mut is_scrolled = use_signal(|| false);
    let mut is_kept = use_signal(|| true);
    let weeks = ordered_weeks(pinned());
    let follow_scroll = move |event: ScrollEvent| {
        let is_now = event.scroll_left() > 0.0;
        if is_now != *is_scrolled.peek() {
            is_scrolled.set(is_now);
        }
    };
    rsx! {
        section { aria_label: "Depot load by week", class: cn(&[GRID_CARD, "max-w-3xl"]),
            div { class: TOOLBAR,
                h3 { class: "text-sm font-medium", "Depot load" }
                p { class: HINT, "Illustrative, {crowded_weeks()} weeks over capacity" }
                Label { class: "ml-auto text-xs font-normal",
                    Switch { checked: is_kept(), on_checked_change: move |next| is_kept.set(next) }
                    "Keep the average in view"
                }
            }
            div {
                class: "hairline-t border-border overflow-x-auto overscroll-x-contain",
                tabindex: "0",
                role: "region",
                aria_label: "Weeks, scrolls sideways",
                onscroll: follow_scroll,
                table {
                    class: "table-fixed border-separate border-spacing-0",
                    style: table_style(),
                    thead {
                        tr {
                            th {
                                scope: "col",
                                "data-lifted": present_if(is_scrolled()),
                                style: first_style(),
                                class: cn(&[HEAD_CELL, STUCK, LEFT_EDGE, "px-3 text-left"]),
                                "Depot"
                            }
                            {weeks.into_iter().map(|week| week_head(week, pinned))}
                            th {
                                scope: "col",
                                style: "width:{WEEK_WIDTH}px",
                                class: cn(&[HEAD_CELL, RIGHT_EDGE, total_class_of(is_kept())]),
                                "Average"
                            }
                        }
                    }
                    tbody { class: "[&>tr:last-child>*]:border-b-0",
                        {DEPOTS.iter().map(|depot| depot_row(depot, pinned(), is_scrolled(), is_kept()))}
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

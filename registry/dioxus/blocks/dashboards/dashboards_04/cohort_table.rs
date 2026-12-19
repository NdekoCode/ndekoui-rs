use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::spring_of;

use super::cohort_model::{
    COHORT_ROWS, Cohort, CohortCell, Selection, WEEK_AVERAGES, cell_key_of, cell_text_of,
    format_count, moved_selection, percent_of, shade_style_of, week_label_of,
};
use super::data::{DisplayMode, WEEK_COUNT};

const STICKY_HEADER: &str = "bg-card dark:bg-[color-mix(in_oklab,var(--foreground)_3%,var(--background))] sticky start-0 z-10";

const CELL: &str = "focus-visible:ring-ring/30 relative flex h-9 w-full min-w-12 cursor-pointer items-center justify-center rounded-md font-medium outline-none focus-visible:ring-[3px]";

const RING: &str = "ring-foreground ring-offset-card pointer-events-none absolute inset-0 rounded-md ring-2 ring-offset-1";

const CAPTION: &str = "Share of each weekly sign-up cohort still subscribed, week by week. Use the arrow keys to move between weeks and cohorts.";

/// Where the script below takes the key of the cell it focuses.
const KEY_SLOT: &str = "__KEY__";

/// Puts the focus on a cell of the table that holds the focus now, once the page has drawn it. A
/// script moves the focus, since Dioxus desktop and mobile run Rust outside the page.
const FOCUS_CELL: &str = r#"
const table = document.activeElement?.closest("table");
requestAnimationFrame(() => {
  table?.querySelector(`[data-cell="${__KEY__}"]`)?.focus();
});
"#;

fn tab_index_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "0";
    }
    "-1"
}

fn cell_label_of(cohort: &Cohort, cell: CohortCell) -> String {
    let week = week_label_of(cell.week);
    let percent = percent_of(cell.rate);
    let customers = format_count(cell.retained);
    format!(
        "{} cohort, {week}: {percent}% still subscribed, {customers} customers",
        cohort.label
    )
}

fn focus_cell(selection: Selection) {
    let key = cell_key_of(selection);
    let key = format!("{key:?}");
    let source = FOCUS_CELL.replace(KEY_SLOT, &key);
    let _ = document::eval(&source);
}

/// The ring around the selected cell, travelling to the next one as a `layoutId` does.
#[component]
fn SelectionRing(marks: TravelGroup, transition: Transition) -> Element {
    let ring = use_travel(marks, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            class: RING,
            "data-ndekoui-travel": ring.mark(),
            onmounted: move |event| ring.on_mounted(event),
        }
    }
}

/// One week of a cohort: a shaded button, or a dashed slot for a week still to come.
#[component]
fn WeekCell(
    cohort: &'static Cohort,
    cohort_index: usize,
    week: usize,
    mode: DisplayMode,
    selection: Selection,
    marks: TravelGroup,
    ring_transition: Transition,
    on_select: EventHandler<Selection>,
    on_key_down: EventHandler<KeyboardEvent>,
) -> Element {
    let Some(cell) = cohort.cells.get(week).copied() else {
        return rsx! {
            td {
                span {
                    "aria-hidden": "true",
                    class: "hairline-border border-foreground/15 block h-9 rounded-md border-dashed",
                }
                span { class: "sr-only", "Not yet" }
            }
        };
    };
    let here = Selection { cohort_index, week };
    let is_selected = selection == here;
    let tab_index = tab_index_of(is_selected);
    let label = cell_label_of(cohort, cell);
    let shade_style = shade_style_of(cell.rate);
    let cell_key = cell_key_of(here);
    let text = cell_text_of(mode, cell.rate, cell.retained);
    rsx! {
        td {
            button {
                r#type: "button",
                "data-cell": "{cell_key}",
                tabindex: tab_index,
                "aria-pressed": "{is_selected}",
                "aria-label": "{label}",
                onclick: move |_| on_select.call(here),
                onkeydown: move |event| on_key_down.call(event),
                style: "{shade_style}",
                class: CELL,
                if is_selected {
                    SelectionRing { marks, transition: ring_transition }
                }
                span { class: "relative", "{text}" }
            }
        }
    }
}

/// One sign-up week: its label, its size and a cell per week since.
#[component]
fn CohortRow(
    cohort: &'static Cohort,
    cohort_index: usize,
    mode: DisplayMode,
    selection: Selection,
    marks: TravelGroup,
    ring_transition: Transition,
    on_select: EventHandler<Selection>,
    on_key_down: EventHandler<KeyboardEvent>,
) -> Element {
    let sticky_row = cn(&[STICKY_HEADER, "pe-2 text-start font-medium"]);
    let size = format_count(cohort.size);
    rsx! {
        tr {
            th { scope: "row", class: sticky_row, "{cohort.label}" }
            td { class: "text-muted-foreground pe-2 text-end", "{size}" }
            for week in 0..WEEK_COUNT {
                WeekCell {
                    key: "{week}",
                    cohort,
                    cohort_index,
                    week,
                    mode,
                    selection,
                    marks,
                    ring_transition,
                    on_select,
                    on_key_down,
                }
            }
        }
    }
}

/// The retention grid: one row per sign-up week, one cell per week since. The arrow keys move the
/// selection, staying on weeks that already happened.
#[component]
pub fn CohortTable(
    mode: DisplayMode,
    selection: Selection,
    on_select: EventHandler<Selection>,
) -> Element {
    let marks = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let ring_transition = spring_of(should_reduce_motion());
    let key_down = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let Some(next) = moved_selection(selection, &key) else {
            return;
        };
        event.prevent_default();
        if next == selection {
            return;
        }
        on_select.call(next);
        focus_cell(next);
    };
    let sticky_column = cn(&[STICKY_HEADER, "h-8 pe-2 text-start font-normal"]);
    let sticky_footer = cn(&[STICKY_HEADER, "h-9 pe-2 text-start font-normal"]);
    rsx! {
        div { class: "-mx-1 overflow-x-auto px-1 pb-1",
            table { class: "w-full min-w-[640px] border-separate border-spacing-1 text-xs tabular-nums",
                caption { class: "sr-only", "{CAPTION}" }
                thead {
                    tr { class: "text-muted-foreground",
                        th { scope: "col", class: sticky_column, "Cohort" }
                        th {
                            scope: "col",
                            class: "h-8 pe-2 text-end font-normal",
                            "Customers"
                        }
                        for week in 0..WEEK_COUNT {
                            th {
                                key: "{week}",
                                scope: "col",
                                class: "h-8 font-normal",
                                "W{week}"
                                span { class: "sr-only",
                                    ", "
                                    {week_label_of(week)}
                                }
                            }
                        }
                    }
                }
                tbody {
                    for (cohort_index, cohort) in COHORT_ROWS.iter().enumerate() {
                        CohortRow {
                            key: "{cohort.id}",
                            cohort,
                            cohort_index,
                            mode,
                            selection,
                            marks,
                            ring_transition,
                            on_select,
                            on_key_down: key_down,
                        }
                    }
                }
                tfoot {
                    tr { class: "text-muted-foreground",
                        th { scope: "row", class: sticky_footer, "Average" }
                        td {}
                        for (index, average) in WEEK_AVERAGES.iter().enumerate() {
                            td { key: "{index}", class: "h-9 text-center",
                                {cell_text_of(mode, average.rate, average.customers)}
                            }
                        }
                    }
                }
            }
        }
    }
}

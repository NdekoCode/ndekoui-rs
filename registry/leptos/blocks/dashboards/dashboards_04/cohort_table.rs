use leptos::ev;
use leptos::html::Table;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

/// Puts the focus on the cell of `selection`, once the page has drawn it.
fn focus_cell(table: NodeRef<Table>, selection: Selection) {
    let Some(table) = table.get_untracked() else {
        return;
    };
    let key = cell_key_of(selection);
    let selector = format!("[data-cell=\"{key}\"]");
    let found = table.query_selector(&selector);
    let Ok(Some(button)) = found else {
        return;
    };
    let Ok(button) = button.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = button.focus();
}

/// The ring around the selected cell, travelling to the next one as a `layoutId` does.
#[component]
fn SelectionRing(marks: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let ring = use_travel(marks, transition);
    view! { <span node_ref=ring.node() aria-hidden="true" class=RING></span> }
}

/// One week of a cohort: a shaded button, or a dashed slot for a week still to come.
#[component]
fn WeekCell(
    cohort: &'static Cohort,
    cohort_index: usize,
    week: usize,
    mode: Signal<DisplayMode>,
    selection: Signal<Selection>,
    marks: TravelGroup,
    ring_transition: Signal<Transition>,
    on_select: Callback<Selection>,
    on_key_down: Callback<ev::KeyboardEvent>,
) -> impl IntoView {
    let Some(cell) = cohort.cells.get(week).copied() else {
        return view! {
            <td>
                <span
                    aria-hidden="true"
                    class="hairline-border border-foreground/15 block h-9 rounded-md border-dashed"
                ></span>
                <span class="sr-only">"Not yet"</span>
            </td>
        }
        .into_any();
    };
    let here = Selection { cohort_index, week };
    let is_selected = Memo::new(move |_| selection.get() == here);
    let tab_index = move || tab_index_of(is_selected.get());
    let pressed = move || is_selected.get().to_string();
    let text = move || cell_text_of(mode.get(), cell.rate, cell.retained);
    let label = cell_label_of(cohort, cell);
    let shade_style = shade_style_of(cell.rate);
    let cell_key = cell_key_of(here);
    let select = move |_: ev::MouseEvent| on_select.run(here);
    let key_down = move |event: ev::KeyboardEvent| on_key_down.run(event);
    view! {
        <td>
            <button
                type="button"
                data-cell=cell_key
                tabindex=tab_index
                aria-pressed=pressed
                aria-label=label
                on:click=select
                on:keydown=key_down
                style=shade_style
                class=CELL
            >
                <Show when=move || is_selected.get()>
                    <SelectionRing marks=marks transition=ring_transition />
                </Show>
                <span class="relative">{text}</span>
            </button>
        </td>
    }
    .into_any()
}

/// The retention grid: one row per sign-up week, one cell per week since. The arrow keys move the
/// selection, staying on weeks that already happened.
#[component]
pub fn CohortTable(
    #[prop(into)] mode: Signal<DisplayMode>,
    #[prop(into)] selection: Signal<Selection>,
    on_select: Callback<Selection>,
) -> impl IntoView {
    let marks = use_travel_group();
    let table_ref = NodeRef::<Table>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let ring_transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let key_down = Callback::new(move |event: ev::KeyboardEvent| {
        let current = selection.get_untracked();
        let key = event.key();
        let Some(next) = moved_selection(current, &key) else {
            return;
        };
        event.prevent_default();
        if next == current {
            return;
        }
        on_select.run(next);
        request_animation_frame(move || focus_cell(table_ref, next));
    });
    let sticky_column = cn(&[STICKY_HEADER, "h-8 pe-2 text-start font-normal"]);
    let sticky_row = cn(&[STICKY_HEADER, "pe-2 text-start font-medium"]);
    let sticky_footer = cn(&[STICKY_HEADER, "h-9 pe-2 text-start font-normal"]);
    let week_headers = (0..WEEK_COUNT).map(|week| {
        let short = format!("W{week}");
        let label = week_label_of(week);
        let spoken = format!(", {label}");
        view! {
            <th scope="col" class="h-8 font-normal">
                {short}
                <span class="sr-only">{spoken}</span>
            </th>
        }
    });
    let week_headers = week_headers.collect_view();
    let indexed = COHORT_ROWS.iter().enumerate();
    let rows = indexed.map(|(cohort_index, cohort)| {
        let cells = (0..WEEK_COUNT).map(|week| {
            view! {
                <WeekCell
                    cohort=cohort
                    cohort_index=cohort_index
                    week=week
                    mode=mode
                    selection=selection
                    marks=marks
                    ring_transition=ring_transition
                    on_select=on_select
                    on_key_down=key_down
                />
            }
        });
        let cells = cells.collect_view();
        let size = format_count(cohort.size);
        view! {
            <tr>
                <th scope="row" class=sticky_row.clone()>
                    {cohort.label}
                </th>
                <td class="text-muted-foreground pe-2 text-end">{size}</td>
                {cells}
            </tr>
        }
    });
    let rows = rows.collect_view();
    let averages = WEEK_AVERAGES.iter().map(|average| {
        let average = *average;
        let text = move || cell_text_of(mode.get(), average.rate, average.customers);
        view! { <td class="h-9 text-center">{text}</td> }
    });
    let averages = averages.collect_view();
    view! {
        <div class="-mx-1 overflow-x-auto px-1 pb-1">
            <table
                node_ref=table_ref
                class="w-full min-w-[640px] border-separate border-spacing-1 text-xs tabular-nums"
            >
                <caption class="sr-only">{CAPTION}</caption>
                <thead>
                    <tr class="text-muted-foreground">
                        <th scope="col" class=sticky_column>
                            "Cohort"
                        </th>
                        <th scope="col" class="h-8 pe-2 text-end font-normal">
                            "Customers"
                        </th>
                        {week_headers}
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
                <tfoot>
                    <tr class="text-muted-foreground">
                        <th scope="row" class=sticky_footer>
                            "Average"
                        </th>
                        <td></td>
                        {averages}
                    </tr>
                </tfoot>
            </table>
        </div>
    }
}

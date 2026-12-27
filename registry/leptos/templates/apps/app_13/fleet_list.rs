use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::segments::{Segment, Segments};

use super::dom::focus_later;
use super::model::{FILTERS, Fleet, VehicleRow};
use super::parts::{BatteryMeter, EmptyList, SearchField, StatusBadge};

const OPEN_ROW: &str = "[aria-label='Vehicles'] [aria-pressed='true']";

const ROW: &str = "focus-visible:ring-ring/25 grid w-full cursor-pointer grid-cols-[1.75rem_minmax(0,1fr)_auto] items-center gap-x-2.5 rounded-lg p-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn row_look_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-primary/[0.08]";
    }
    "hover:bg-foreground/[0.04]"
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowDown" => 1,
        "ArrowUp" => -1,
        _ => 0,
    }
}

fn filter_segments() -> Vec<Segment> {
    let filters = FILTERS.into_iter();
    let segments = filters.map(|filter| Segment::new(filter.label(), filter.label()));
    segments.collect()
}

#[component]
fn VehicleButton(row: VehicleRow, on_select: Callback<u32>) -> impl IntoView {
    let id = row.id;
    view! {
        <button
            type="button"
            aria-pressed=row.is_selected.to_string()
            data-vehicle=id
            on:click=move |_| on_select.run(id)
            class=cn(&[ROW, row_look_of(row.is_selected)])
        >
            <span class="bg-foreground/[0.06] flex size-7 items-center justify-center rounded-full text-xs font-semibold tabular-nums">
                {id}
            </span>
            <span class="flex min-w-0 flex-col leading-tight">
                <span class="truncate text-[13px] font-medium">{row.name}</span>
                <span class="text-muted-foreground truncate text-xs">{row.line}</span>
            </span>
            <span class="flex flex-col items-end gap-1">
                <StatusBadge status=row.status />
                <BatteryMeter battery=row.battery />
            </span>
        </button>
    }
}

#[component]
pub fn FleetList(fleet: RwSignal<Fleet>) -> impl IntoView {
    let rows = Memo::new(move |_| fleet.with(Fleet::vehicle_rows));
    let is_empty = Memo::new(move |_| rows.with(Vec::is_empty));
    let query = Signal::derive(move || fleet.with(|fleet| fleet.query.clone()));
    let filter = Signal::derive(move || fleet.with(|fleet| fleet.filter.label().to_string()));
    let segments = Signal::derive(filter_segments);
    let change_query = Callback::new(move |text: String| {
        fleet.update(|fleet| fleet.query = text);
    });
    let change_filter = Callback::new(move |label: String| {
        fleet.update(|fleet| fleet.show_filter(&label));
    });
    let clear = Callback::new(move |()| fleet.update(Fleet::clear_filters));
    let select = Callback::new(move |id: u32| fleet.update(|fleet| fleet.selected = Some(id)));
    let walk = move |event: ev::KeyboardEvent| {
        let step = step_of(&event.key());
        if step == 0 {
            return;
        }
        event.prevent_default();
        fleet.update(|fleet| fleet.step_selected(step));
        focus_later(OPEN_ROW);
    };
    let buttons = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <VehicleButton row=row on_select=select /> })
            .collect_view()
    };
    view! {
        <div class="flex flex-col gap-2">
            <SearchField label="Search a vehicle" value=query on_change=change_query />
            <Segments
                label="Status"
                value=filter
                segments=segments
                on_value_change=change_filter
                class="w-full"
                item_class="flex-1"
            />
            <Show when=move || is_empty.get()>
                <EmptyList
                    title="No vehicle here"
                    line="Try another name, or look at the whole fleet again."
                    action="Show all vehicles"
                    on_action=clear
                />
            </Show>
            <div role="group" aria-label="Vehicles" on:keydown=walk class="flex flex-col gap-px">
                {buttons}
            </div>
        </div>
    }
}

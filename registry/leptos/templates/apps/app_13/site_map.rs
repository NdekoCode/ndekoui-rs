use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::data::{PLACES, Place, ROADS};
use super::model::{Fleet, Mark, Status};

const MARK: &str =
    "cursor-pointer transition-transform duration-500 ease-linear motion-reduce:transition-none";

const NAME: &str = "fill-muted-foreground text-[4.8px] font-medium @5xl:text-[4.2px]";

fn mark_look_of(status: Status) -> &'static str {
    match status {
        Status::Working => "text-primary-ink",
        Status::Idle => "text-foreground",
        Status::Returning | Status::Charging => "text-muted-foreground",
        Status::Held => "text-warning-foreground",
        Status::Blocked => "text-destructive-ink",
    }
}

fn mark_style_of(mark: &Mark) -> String {
    format!(
        "transform:translate({:.2}px,{:.2}px)",
        mark.place.x, mark.place.y
    )
}

#[component]
fn Building(place: Place) -> impl IntoView {
    let middle_x = place.corner.x + place.width / 2.0;
    let middle_y = place.corner.y + place.height / 2.0;
    view! {
        <g>
            <rect
                x=place.corner.x
                y=place.corner.y
                width=place.width
                height=place.height
                rx="2"
                class="fill-card stroke-border"
                stroke-width="0.4"
            />
            <text
                x=middle_x
                y=middle_y
                text-anchor="middle"
                dominant-baseline="central"
                font-size="4.2"
                class=NAME
            >
                {place.name}
            </text>
        </g>
    }
}

#[component]
fn VehicleMark(mark: Mark, on_select: Callback<u32>) -> impl IntoView {
    let id = mark.id;
    let halo = mark
        .is_selected
        .then(|| view! { <circle r="6.4" class="fill-current opacity-20" /> });
    view! {
        <g
            on:click=move |_| on_select.run(id)
            style=mark_style_of(&mark)
            class=cn(&[MARK, mark_look_of(mark.status)])
        >
            {halo}
            <circle r="4" class="fill-card stroke-current" stroke-width="1.2" />
            <text
                text-anchor="middle"
                dominant-baseline="central"
                font-size="4"
                class="fill-foreground font-semibold tabular-nums"
            >
                {id}
            </text>
        </g>
    }
}

#[component]
pub fn SiteMap(fleet: RwSignal<Fleet>) -> impl IntoView {
    let marks = Memo::new(move |_| fleet.with(Fleet::marks));
    let line = Memo::new(move |_| fleet.with(Fleet::selected_line));
    let select = Callback::new(move |id: u32| fleet.update(|fleet| fleet.selected = Some(id)));
    let buildings = PLACES
        .iter()
        .map(|place| view! { <Building place=*place /> })
        .collect_view();
    let vehicles = move || {
        let shown = marks.get();
        shown
            .into_iter()
            .map(|mark| view! { <VehicleMark mark=mark on_select=select /> })
            .collect_view()
    };
    view! {
        <svg
            viewBox="0 0 160 100"
            preserveAspectRatio="xMidYMid meet"
            role="img"
            aria-label="Site map with every vehicle, the list holds the same information"
            class="size-full select-none"
        >
            <path
                d=ROADS
                fill="none"
                stroke-width="7"
                stroke-linecap="round"
                class="stroke-foreground/[0.08]"
            />
            {buildings}
            <path
                d=move || line.get()
                fill="none"
                stroke-width="1.2"
                stroke-linecap="round"
                stroke-linejoin="round"
                class="stroke-primary"
            />
            {vehicles}
        </svg>
    }
}

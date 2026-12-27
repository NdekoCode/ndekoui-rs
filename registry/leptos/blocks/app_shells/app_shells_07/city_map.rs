use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::data::{PARKS, RIVER, STREETS};
use super::model::{City, Dock};

const MAP: &str = "bg-foreground/[0.03] focus-visible:ring-ring/25 absolute inset-0 touch-none overflow-hidden outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const WORLD: &str =
    "transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn world_look_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "transition-none";
    }
    ""
}

fn hand_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "cursor-grabbing";
    }
    "cursor-grab"
}

fn mark_look_of(dock: &Dock) -> &'static str {
    if dock.bikes == 0 {
        return "text-muted-foreground cursor-pointer";
    }
    "text-primary cursor-pointer"
}

fn mark_place_of(dock: &Dock) -> String {
    format!("transform:translate({}px,{}px)", dock.x, dock.y)
}

#[component]
fn DockMark(dock: Dock, city: RwSignal<City>) -> impl IntoView {
    let is_selected = Memo::new(move |_| city.with(|city| city.selected == Some(dock.id)));
    view! {
        <g
            style=mark_place_of(&dock)
            class=mark_look_of(&dock)
            on:pointerdown=move |event: ev::PointerEvent| event.stop_propagation()
            on:click=move |_| city.update(|city| city.select(dock.id))
        >
            <Show when=move || is_selected.get()>
                <circle r="5.6" class="fill-current opacity-20" />
            </Show>
            <circle r="3.4" class="fill-card stroke-current" stroke-width="1" />
            <text
                text-anchor="middle"
                dominant-baseline="central"
                font-size="3.4"
                class="fill-foreground font-semibold tabular-nums"
            >
                {dock.bikes}
            </text>
        </g>
    }
}

#[component]
pub fn CityMap(city: RwSignal<City>) -> impl IntoView {
    let camera = Memo::new(move |_| city.with(|city| city.camera));
    let is_dragging = Memo::new(move |_| city.with(City::is_dragging));
    let docks = Memo::new(move |_| city.with(City::shown));
    let grab = move |event: ev::PointerEvent| {
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        city.update(|city| city.grab(x, y));
    };
    let drag = move |event: ev::PointerEvent| {
        if !is_dragging.get_untracked() {
            return;
        }
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        city.update(|city| city.drag(x, y));
    };
    let release = move |_: ev::PointerEvent| city.update(City::release);
    let press = move |event: ev::KeyboardEvent| {
        let is_browser_zoom = event.ctrl_key() || event.meta_key();
        if is_browser_zoom {
            return;
        }
        let key = event.key();
        let is_used = city.try_update(|city| city.press_key(&key));
        if is_used == Some(true) {
            event.prevent_default();
        }
    };
    let parks = PARKS
        .into_iter()
        .map(|(x, y, width, height)| {
            view! { <rect x=x y=y width=width height=height rx="3" class="fill-success/15" /> }
        })
        .collect_view();
    let marks = move || {
        let docks = docks.get().into_iter();
        docks
            .map(|dock| view! { <DockMark dock=dock city=city /> })
            .collect_view()
    };
    view! {
        <div
            class=move || cn(&[MAP, hand_of(is_dragging.get())])
            tabindex="0"
            role="application"
            aria-label="City map. Arrow keys move it, plus and minus zoom, zero shows everything."
            on:pointerdown=grab
            on:pointermove=drag
            on:pointerup=release
            on:pointerleave=release
            on:keydown=press
        >
            <svg
                viewBox="0 0 160 100"
                preserveAspectRatio="xMidYMid slice"
                aria-hidden="true"
                class="size-full select-none"
            >
                <g
                    style=move || camera.get().style()
                    class=move || cn(&[WORLD, world_look_of(is_dragging.get())])
                >
                    {parks}
                    <path d=RIVER fill="none" stroke-width="7" class="stroke-info/20" />
                    <path
                        d=STREETS
                        fill="none"
                        stroke-width="1.6"
                        class="stroke-foreground/[0.08]"
                    />
                    {marks}
                </g>
            </svg>
        </div>
    }
}

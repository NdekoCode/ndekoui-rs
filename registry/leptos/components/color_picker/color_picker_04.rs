use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowLeftRightIcon, Trash2Icon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;

use super::parts::surface::CARD;

const MOST_STOPS: usize = 6;

const FEWEST_STOPS: usize = 2;

const TRACK: &str =
    "hairline-ring ring-foreground/15 relative h-7 cursor-copy touch-none rounded-md";

const HANDLE: &str = "absolute top-1/2 size-5 -translate-x-1/2 -translate-y-1/2 cursor-grab touch-none rounded-full border-2 border-white shadow-[0_0_0_1px_rgb(0_0_0/0.3),0_1px_3px_rgb(0_0_0/0.3)] outline-none transition-[scale] duration-150 active:scale-110 active:cursor-grabbing focus-visible:ring-[3px] focus-visible:ring-ring/60 data-active:scale-125 motion-reduce:transition-none";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stop {
    id: u32,
    at: f64,
    color: Color,
}

fn stop_of(id: u32, at: f64, color: Color) -> Stop {
    Stop { id, at, color }
}

fn first_stops() -> Vec<Stop> {
    vec![
        stop_of(1, 0.0, Color::from_rgb(12, 74, 110)),
        stop_of(2, 55.0, Color::from_rgb(217, 119, 6)),
        stop_of(3, 100.0, Color::from_rgb(254, 215, 170)),
    ]
}

fn ordered(stops: &[Stop]) -> Vec<Stop> {
    let mut stops = stops.to_vec();
    stops.sort_by(|first, second| first.at.total_cmp(&second.at));
    stops
}

fn stop_list_of(stops: &[Stop]) -> String {
    let stops = ordered(stops);
    let texts: Vec<String> = stops
        .iter()
        .map(|stop| {
            let css = stop.color.css();
            let at = stop.at.round();
            format!("{css} {at}%")
        })
        .collect();
    texts.join(", ")
}

fn gradient_of(kind: &str, angle: f64, stops: &[Stop]) -> String {
    let list = stop_list_of(stops);
    if kind == "radial" {
        return format!("radial-gradient(circle at center, {list})");
    }
    let angle = angle.round();
    format!("linear-gradient({angle}deg, {list})")
}

fn mixed(first: Color, second: Color, share: f64) -> Color {
    let from = first.rgb();
    let to = second.rgb();
    let channel = |index: usize| {
        let start = f64::from(from[index]);
        let end = f64::from(to[index]);
        (start + (end - start) * share).round() as u8
    };
    Color::from_rgb(channel(0), channel(1), channel(2))
}

fn color_at(stops: &[Stop], at: f64) -> Color {
    let stops = ordered(stops);
    let before = stops.iter().rev().find(|stop| stop.at <= at);
    let after = stops.iter().find(|stop| stop.at >= at);
    match (before, after) {
        (Some(before), Some(after)) => {
            let gap = (after.at - before.at).max(0.01);
            mixed(before.color, after.color, (at - before.at) / gap)
        }
        (Some(only), None) | (None, Some(only)) => only.color,
        (None, None) => Color::from_rgb(0, 0, 0),
    }
}

fn move_stop(stops: &mut [Stop], id: u32, at: f64) {
    let found = stops.iter_mut().find(|stop| stop.id == id);
    if let Some(stop) = found {
        stop.at = at.clamp(0.0, 100.0);
    }
}

fn paint_stop(stops: &mut [Stop], id: u32, color: Color) {
    let found = stops.iter_mut().find(|stop| stop.id == id);
    if let Some(stop) = found {
        stop.color = color;
    }
}

fn reverse(stops: &mut [Stop]) {
    for stop in stops {
        stop.at = 100.0 - stop.at;
    }
}

fn add_stop(stops: &mut Vec<Stop>, at: f64) -> Option<u32> {
    if stops.len() >= MOST_STOPS {
        return None;
    }
    let highest = stops.iter().map(|stop| stop.id).max();
    let id = highest.unwrap_or(0) + 1;
    let color = color_at(stops, at);
    stops.push(stop_of(id, at, color));
    Some(id)
}

fn remove_stop(stops: &mut Vec<Stop>, id: u32) -> Option<u32> {
    if stops.len() <= FEWEST_STOPS {
        return None;
    }
    stops.retain(|stop| stop.id != id);
    ordered(stops).first().map(|stop| stop.id)
}

fn step_of(key: &str) -> Option<f64> {
    match key {
        "ArrowLeft" | "ArrowDown" => Some(-1.0),
        "ArrowRight" | "ArrowUp" => Some(1.0),
        "PageDown" => Some(-10.0),
        "PageUp" => Some(10.0),
        _ => None,
    }
}

fn handle_style_of(stop: Stop) -> String {
    let at = stop.at;
    let color = stop.color.css();
    format!("left:{at:.2}%;background:{color}")
}

fn kind_segments() -> Vec<Segment> {
    vec![
        Segment::new("linear", "Linear"),
        Segment::new("radial", "Radial"),
    ]
}

#[component]
fn StopHandle(
    id: u32,
    stops: RwSignal<Vec<Stop>>,
    active: RwSignal<u32>,
    on_remove: Callback<()>,
    on_share: Callback<f64, f64>,
) -> impl IntoView {
    let drag = RwSignal::new(None::<(f64, f64)>);
    let stop = Memo::new(move |_| {
        let found = stops.with(|stops| stops.iter().find(|stop| stop.id == id).copied());
        found.unwrap_or(stop_of(id, 0.0, Color::from_rgb(0, 0, 0)))
    });
    let grab = move |event: ev::PointerEvent| {
        event.stop_propagation();
        let target = event.current_target();
        let handle = target.and_then(|target| target.dyn_into::<Element>().ok());
        if let Some(handle) = handle {
            let _ = handle.set_pointer_capture(event.pointer_id());
        }
        active.set(id);
        let pointer = f64::from(event.client_x());
        drag.set(Some((pointer, stop.get_untracked().at)));
    };
    let follow = move |event: ev::PointerEvent| {
        let Some((pointer, at)) = drag.get_untracked() else {
            return;
        };
        let moved = on_share.run(f64::from(event.client_x()) - pointer);
        stops.update(|stops| move_stop(stops, id, at + moved));
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_removal = key == "Delete" || key == "Backspace";
        if is_removal {
            event.prevent_default();
            on_remove.run(());
            return;
        }
        if let Some(step) = step_of(&key) {
            event.prevent_default();
            let at = stop.get_untracked().at;
            stops.update(|stops| move_stop(stops, id, at + step));
        }
    };
    view! {
        <div
            role="slider"
            tabindex="0"
            aria-label=move || format!("Stop {}", stop.get().color.hex())
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow=move || stop.get().at.round().to_string()
            class=HANDLE
            style=move || handle_style_of(stop.get())
            data-active=move || (active.get() == id).then_some("true")
            on:focus=move |_| active.set(id)
            on:pointerdown=grab
            on:pointermove=follow
            on:pointerup=move |_| drag.set(None)
            on:pointercancel=move |_| drag.set(None)
            on:keydown=press_key
        ></div>
    }
}

#[component]
pub fn ColorPicker04() -> impl IntoView {
    let track = NodeRef::<leptos::html::Div>::new();
    let stops = RwSignal::new(first_stops());
    let active = RwSignal::new(2_u32);
    let kind = RwSignal::new("linear".to_string());
    let angle = RwSignal::new(120.0_f64);
    let gradient = Signal::derive(move || {
        let kind = kind.get();
        stops.with(|stops| gradient_of(&kind, angle.get(), stops))
    });
    let bar = move || stops.with(|stops| gradient_of("linear", 90.0, stops));
    let current = Signal::derive(move || {
        let id = active.get();
        let found = stops.with(|stops| stops.iter().find(|stop| stop.id == id).copied());
        found.map_or(Color::from_rgb(0, 0, 0), |stop| stop.color)
    });
    let cannot_remove = Signal::derive(move || stops.with(Vec::len) <= FEWEST_STOPS);
    let is_linear = move || kind.with(|kind| kind == "linear");
    let share_of = Callback::new(move |distance: f64| {
        let Some(track) = track.get_untracked() else {
            return 0.0;
        };
        let width = track.get_bounding_client_rect().width().max(1.0);
        distance / width * 100.0
    });
    let remove = Callback::new(move |_: ()| {
        let id = active.get_untracked();
        let next = stops.try_update(|stops| remove_stop(stops, id)).flatten();
        if let Some(next) = next {
            active.set(next);
        }
    });
    let add = move |event: ev::PointerEvent| {
        let is_primary = event.button() == 0;
        if !is_primary {
            return;
        }
        let at = share_of.run(f64::from(event.offset_x())).clamp(0.0, 100.0);
        let added = stops.try_update(|stops| add_stop(stops, at)).flatten();
        if let Some(id) = added {
            active.set(id);
        }
    };
    let ids = move || {
        let ids = stops.with(|stops| stops.iter().map(|stop| stop.id).collect::<Vec<u32>>());
        ids.into_iter()
    };
    let turn = move |values: Vec<f64>| angle.set(values.first().copied().unwrap_or_default());
    let angles = Signal::derive(move || vec![angle.get()]);
    let paint = move |next: Color| {
        let id = active.get_untracked();
        stops.update(|stops| paint_stop(stops, id, next));
    };
    view! {
        <section
            aria-label="Gradient builder"
            class=cn(
                &[CARD, "grid w-full max-w-2xl gap-5 p-4 sm:grid-cols-[1fr_15rem]"],
            )
        >
            <div class="flex min-w-0 flex-col gap-4">
                <div
                    class="hairline-ring ring-foreground/10 min-h-40 flex-1 rounded-lg"
                    style=move || format!("background:{}", gradient.get())
                ></div>
                <div class="px-2.5">
                    <div
                        node_ref=track
                        class=TRACK
                        style=move || format!("background:{}", bar())
                        on:pointerdown=add
                    >
                        <For each=ids key=|id| *id let:id>
                            <StopHandle
                                id=id
                                stops=stops
                                active=active
                                on_remove=remove
                                on_share=share_of
                            />
                        </For>
                    </div>
                </div>
                <p class="text-muted-foreground text-xs">
                    "Press the bar to add a stop, drag or use the arrow keys to move it."
                </p>
                <div class="flex flex-wrap items-center gap-2">
                    <Segments
                        label="Kind of gradient"
                        value=kind
                        segments=kind_segments()
                        on_value_change=move |next: String| kind.set(next)
                    />
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| stops.update(|stops| reverse(stops))
                    >
                        <ArrowLeftRightIcon />
                        "Reverse"
                    </Button>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=cannot_remove
                        on_click=move |_: ev::MouseEvent| remove.run(())
                    >
                        <Trash2Icon />
                        "Remove stop"
                    </Button>
                </div>
                <Show when=is_linear>
                    <div class="flex items-center gap-3 text-xs">
                        <span class="text-muted-foreground">"Angle"</span>
                        <Slider
                            class="flex-1"
                            value=angles
                            max=360.0
                            large_step=15.0
                            thumb_labels=vec!["Angle".to_string()]
                            on_value_change=turn
                        />
                        <span class="w-14 text-right tabular-nums">
                            {move || angle.get().round()} " deg"
                        </span>
                    </div>
                </Show>
            </div>
            <div class="flex min-w-0 flex-col gap-4">
                <ColorPicker value=current on_value_change=paint />
                <div class="bg-foreground/[0.03] mt-auto flex items-start gap-2 rounded-md p-2">
                    <code class="line-clamp-3 min-w-0 flex-1 font-mono text-xs break-words">
                        {move || gradient.get()}
                    </code>
                    <CopyButton text=gradient label="Copy the gradient" />
                </div>
            </div>
        </section>
    }
}

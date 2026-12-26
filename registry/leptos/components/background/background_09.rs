use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use leptos::web_sys::Element;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::demo_band::DemoBand;
use super::parts::hue::{DEFAULT_HUE, use_hue_cycle};
use super::parts::loops::{animate, use_loops};
use crate::components::ui::button::Button;

const DEFAULT_CELL: f64 = 44.0;

const MIN_CELL: f64 = 16.0;

const DEFAULT_DURATION_S: f64 = 9.0;

const MAJOR_EVERY: f64 = 4.0;

const HOST_CLASS: &str =
    "pointer-events-none absolute inset-0 overflow-hidden transition-colors duration-500";

const EYE: &str = "perspective:240px;perspective-origin:50% 38%";

const FLOOR: &str = "height:460px;transform:rotateX(90deg)";

const MINOR_LINE: &str = "var(--border)";

const MAJOR_LINE: &str = "color-mix(in oklab, currentColor 55%, transparent)";

fn line_of(direction: &str, colour: &str) -> String {
    format!("linear-gradient({direction}, {colour} 1px, transparent 1px)")
}

fn lines_image() -> String {
    let lines = [
        line_of("to right", MAJOR_LINE),
        line_of("to bottom", MAJOR_LINE),
        line_of("to right", MINOR_LINE),
        line_of("to bottom", MINOR_LINE),
    ];
    lines.join(", ")
}

fn lines_of(cell: f64) -> String {
    let major = cell * MAJOR_EVERY;
    let major_tile = format!("{major}px {major}px");
    let minor_tile = format!("{cell}px {cell}px");
    let tiles = [
        major_tile.clone(),
        major_tile,
        minor_tile.clone(),
        minor_tile,
    ];
    let sizes = tiles.join(", ");
    let image = lines_image();
    format!(
        "top:-{major}px;background-image:{image};background-size:{sizes};background-position:0 100%"
    )
}

fn run_of(lines: &Element, cell: f64, duration_seconds: f64) -> Option<JsValue> {
    let travel = cell * MAJOR_EVERY;
    let duration = duration_seconds * 1000.0;
    let frames = format!(
        "[{{\"transform\":\"translateY(0px)\"}},{{\"transform\":\"translateY({travel}px)\"}}]"
    );
    let options = format!("{{\"duration\":{duration},\"easing\":\"linear\"}}");
    animate(lines, &frames, &options, true)
}

#[component]
pub fn Background09() -> impl IntoView {
    let cycle = use_hue_cycle();
    let hue = Signal::derive(move || cycle.hue().to_string());
    view! {
        <DemoBand
            title="A floor that runs to the horizon"
            background=move || view! { <PerspectiveGrid hue=hue /> }
        >
            <Button on_click=move |_| cycle.next_hue()>"Change hue"</Button>
        </DemoBand>
    }
}

#[component]
fn PerspectiveGrid(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))] hue: Signal<String>,
    #[prop(into, default = Signal::stored(DEFAULT_CELL))] size: Signal<f64>,
    #[prop(into, default = Signal::stored(DEFAULT_DURATION_S))] duration: Signal<f64>,
) -> impl IntoView {
    let host = NodeRef::<Div>::new();
    let lines = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let cell = Signal::derive(move || MIN_CELL.max(size.get()));
    let loops = use_loops(host);
    Effect::new(move |_| {
        let reduce = should_reduce_motion.get();
        let cell = cell.get();
        let seconds = duration.get();
        let Some(element) = lines.get() else {
            return;
        };
        if reduce {
            loops.replace(Vec::new());
            return;
        }
        let run = run_of(&element, cell, seconds);
        let runs = run.into_iter().collect();
        loops.replace(runs);
    });
    let host_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[HOST_CLASS, &caller_class])
    };
    let host_style = move || format!("{EYE};color:{}", hue.get());
    let lines_style = move || lines_of(cell.get());
    view! {
        <div node_ref=host aria-hidden="true" style=host_style class=host_class>
            <div
                style=FLOOR
                class="absolute -inset-x-3/4 bottom-0 origin-bottom [mask-image:linear-gradient(to_top,black_12%,transparent_92%)]"
            >
                <div node_ref=lines style=lines_style class="absolute inset-x-0 bottom-0" />
            </div>
        </div>
    }
}

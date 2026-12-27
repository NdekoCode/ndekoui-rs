use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, use_drag,
};

pub const MIN_WIDTH: f64 = 88.0;

pub const MAX_WIDTH: f64 = 360.0;

const KEY_STEP: f64 = 16.0;

const EDGE: &str = "before:bg-border hover:before:bg-foreground/30 focus-visible:before:bg-primary data-resizing:before:bg-primary absolute inset-y-0 -right-2 z-10 flex w-4 cursor-col-resize touch-none justify-center outline-none select-none before:absolute before:inset-y-2 before:w-(--hairline) before:transition-colors before:duration-150 focus-visible:before:w-0.5";

const STILL: DragLimits = DragLimits::Sides(BoxSides {
    left: Some(0.0),
    right: Some(0.0),
    top: None,
    bottom: None,
});

fn resized_of(start: f64, offset: f64) -> f64 {
    let wanted = start + offset;
    wanted.round().clamp(MIN_WIDTH, MAX_WIDTH)
}

fn key_offset_of(key: &str) -> Option<f64> {
    match key {
        "ArrowLeft" => Some(-KEY_STEP),
        "ArrowRight" => Some(KEY_STEP),
        _ => None,
    }
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

#[component]
pub fn ResizeEdge(
    width: f64,
    #[props(into)] label: String,
    on_resize: EventHandler<f64>,
    on_fit: EventHandler<()>,
) -> Element {
    let mut latest = use_hook(|| CopyValue::new(width));
    latest.set(width);
    let mut start = use_hook(|| CopyValue::new(width));
    let on_start = use_callback(move |_: PanInfo| start.set(latest()));
    let on_drag = use_callback(move |info: PanInfo| {
        on_resize.call(resized_of(start(), info.offset.x));
    });
    let drag = use_drag(DragOptions {
        limits: STILL,
        elastic: DragElastic::Off,
        has_momentum: false,
        on_start: Some(on_start),
        on_drag: Some(on_drag),
        ..DragOptions::new(Some(DragDirection::X))
    });
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key == "Enter" {
            on_fit.call(());
            return;
        }
        let Some(offset) = key_offset_of(&key) else {
            return;
        };
        event.prevent_default();
        on_resize.call(resized_of(width, offset));
    };
    rsx! {
        div {
            role: "separator",
            tabindex: "0",
            aria_label: label,
            aria_orientation: "vertical",
            aria_valuenow: "{width}",
            aria_valuemin: "{MIN_WIDTH}",
            aria_valuemax: "{MAX_WIDTH}",
            "data-resizing": present_if(drag.is_dragging()),
            "data-ndekoui-drag": drag.mark(),
            onmounted: move |event| drag.on_mounted(event),
            ondoubleclick: move |_| on_fit.call(()),
            onkeydown: press_key,
            class: EDGE,
        }
    }
}

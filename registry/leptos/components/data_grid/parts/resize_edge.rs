use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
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
    #[prop(into)] width: Signal<f64>,
    #[prop(into)] label: String,
    #[prop(into)] on_resize: Callback<f64>,
    #[prop(into)] on_fit: Callback<()>,
) -> impl IntoView {
    let start = StoredValue::new(0.0);
    let on_start = move |_: PanInfo| start.set_value(width.get_untracked());
    let on_drag = move |info: PanInfo| {
        on_resize.run(resized_of(start.get_value(), info.offset.x));
    };
    let drag = use_drag(DragOptions {
        limits: STILL,
        elastic: DragElastic::Off,
        has_momentum: false,
        on_start: Some(Callback::new(on_start)),
        on_drag: Some(Callback::new(on_drag)),
        ..DragOptions::new(Some(DragDirection::X))
    });
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Enter" {
            on_fit.run(());
            return;
        }
        let Some(offset) = key_offset_of(&key) else {
            return;
        };
        event.prevent_default();
        on_resize.run(resized_of(width.get_untracked(), offset));
    };
    view! {
        <div
            role="separator"
            tabindex="0"
            aria-label=label
            aria-orientation="vertical"
            aria-valuenow=move || width.get().to_string()
            aria-valuemin=MIN_WIDTH.to_string()
            aria-valuemax=MAX_WIDTH.to_string()
            data-resizing=move || present_if(drag.is_dragging())
            node_ref=drag.node()
            on:dblclick=move |_| on_fit.run(())
            on:keydown=press_key
            class=EDGE
        ></div>
    }
}

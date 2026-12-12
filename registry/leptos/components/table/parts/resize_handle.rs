use leptos::prelude::*;
use ndekoui_leptos::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, use_drag,
};

/// The narrowest a column gets, as TanStack Table's `minSize`.
const MIN_COLUMN_SIZE: f64 = 20.0;

const RESIZE_HANDLE: &str = "absolute top-0 -right-2 z-10 flex h-full w-4 cursor-col-resize touch-none select-none justify-center before:absolute before:inset-y-0 before:w-(--hairline) before:translate-x-px before:bg-border before:transition-colors before:duration-150 hover:before:bg-foreground/30 data-resizing:before:bg-primary";

/// The handle stays where it is while the pointer pulls on it.
const STILL: DragLimits = DragLimits::Sides(BoxSides {
    left: Some(0.0),
    right: Some(0.0),
    top: None,
    bottom: None,
});

fn resizing_attribute_of(is_resizing: bool) -> Option<&'static str> {
    if is_resizing {
        return Some("");
    }
    None
}

/// The width a column takes once its edge moved by `offset`, to the
/// hundredth of a pixel and never narrower than its minimum.
fn resized_of(start_size: f64, offset: f64) -> f64 {
    let size = start_size + offset;
    let rounded = (size * 100.0).round() / 100.0;
    rounded.max(MIN_COLUMN_SIZE)
}

/// The edge of a column head: dragging it resizes the column as the pointer
/// moves, and a double click gives the column back `default_size`.
#[component]
pub fn ResizeHandle(size: RwSignal<f64>, default_size: f64) -> impl IntoView {
    let start_size = StoredValue::new(default_size);
    let on_start = move |_: PanInfo| start_size.set_value(size.get_untracked());
    let on_drag = move |info: PanInfo| {
        let resized = resized_of(start_size.get_value(), info.offset.x);
        size.set(resized);
    };
    let drag = use_drag(DragOptions {
        limits: STILL,
        elastic: DragElastic::Off,
        has_momentum: false,
        on_start: Some(Callback::new(on_start)),
        on_drag: Some(Callback::new(on_drag)),
        ..DragOptions::new(Some(DragDirection::X))
    });
    let reset = move |_| size.set(default_size);
    view! {
        <div
            aria-hidden="true"
            data-resizing=move || resizing_attribute_of(drag.is_dragging())
            on:dblclick=reset
            class=RESIZE_HANDLE
            node_ref=drag.node()
        ></div>
    }
}

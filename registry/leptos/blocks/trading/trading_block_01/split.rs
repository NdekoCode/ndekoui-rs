use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;

const KEY_STEP: f64 = 16.0;

const COLUMN_HANDLE: &str = "group/handle focus-visible:ring-ring/25 hidden w-3 shrink-0 cursor-col-resize touch-none items-center justify-center rounded-full outline-none focus-visible:ring-[3px] @4xl:flex";

const ROW_HANDLE: &str = "group/handle focus-visible:ring-ring/25 hidden h-3 w-full shrink-0 cursor-row-resize touch-none items-center justify-center rounded-full outline-none focus-visible:ring-[3px] @4xl:flex";

const LINE: &str = "bg-foreground/15 group-hover/handle:bg-foreground/35 group-active/handle:bg-primary rounded-full transition-colors duration-150";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
    Bottom,
}

impl Edge {
    fn is_column(self) -> bool {
        self != Self::Bottom
    }

    fn orientation(self) -> &'static str {
        if self.is_column() {
            return "vertical";
        }
        "horizontal"
    }

    fn handle_class(self) -> &'static str {
        if self.is_column() {
            return COLUMN_HANDLE;
        }
        ROW_HANDLE
    }

    fn line_class(self) -> String {
        if self.is_column() {
            return cn(&[LINE, "h-8 w-1"]);
        }
        cn(&[LINE, "h-1 w-8"])
    }

    fn growth_of(self, moved: f64) -> f64 {
        match self {
            Self::Left => moved,
            Self::Right | Self::Bottom => -moved,
        }
    }

    fn key_move_of(self, key: &str) -> Option<f64> {
        let moved = match (self.is_column(), key) {
            (true, "ArrowLeft") | (false, "ArrowUp") => -KEY_STEP,
            (true, "ArrowRight") | (false, "ArrowDown") => KEY_STEP,
            _ => return None,
        };
        Some(self.growth_of(moved))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub first: f64,
    pub least: f64,
    pub most: f64,
}

impl Room {
    fn bounded(&self, size: f64) -> f64 {
        size.clamp(self.least, self.most).round()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Drag {
    from: f64,
    size: f64,
}

fn capture_pointer(event: &ev::PointerEvent) {
    let handle = event
        .current_target()
        .and_then(|target| target.dyn_into::<HtmlElement>().ok());
    if let Some(handle) = handle {
        let _ = handle.set_pointer_capture(event.pointer_id());
    }
}

fn place_of(event: &ev::PointerEvent, edge: Edge) -> f64 {
    if edge.is_column() {
        return f64::from(event.client_x());
    }
    f64::from(event.client_y())
}

#[component]
pub fn ResizeHandle(
    #[prop(into)] label: String,
    edge: Edge,
    room: Room,
    size: RwSignal<f64>,
) -> impl IntoView {
    let drag = StoredValue::new(None::<Drag>);
    let start_drag = move |event: ev::PointerEvent| {
        capture_pointer(&event);
        let start = Drag {
            from: place_of(&event, edge),
            size: size.get_untracked(),
        };
        drag.set_value(Some(start));
    };
    let follow = move |event: ev::PointerEvent| {
        let Some(start) = drag.get_value() else {
            return;
        };
        let moved = place_of(&event, edge) - start.from;
        let next = start.size + edge.growth_of(moved);
        size.set(room.bounded(next));
    };
    let end_drag = move |_: ev::PointerEvent| drag.set_value(None);
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let current = size.get_untracked();
        let next = match key.as_str() {
            "Home" => Some(room.least),
            "End" => Some(room.most),
            _ => edge
                .key_move_of(&key)
                .map(|moved| room.bounded(current + moved)),
        };
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        size.set(next);
    };
    let reset = move |_: ev::MouseEvent| size.set(room.first);
    view! {
        <div
            role="separator"
            tabindex="0"
            aria-label=label
            aria-orientation=edge.orientation()
            aria-valuemin=room.least.to_string()
            aria-valuemax=room.most.to_string()
            aria-valuenow=move || size.get().to_string()
            class=edge.handle_class()
            on:pointerdown=start_drag
            on:pointermove=follow
            on:pointerup=end_drag
            on:pointercancel=end_drag
            on:dblclick=reset
            on:keydown=press_key
        >
            <span class=edge.line_class()></span>
        </div>
    }
}

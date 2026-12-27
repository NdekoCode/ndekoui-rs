use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const KEY_STEP: f64 = 16.0;

const COLUMN_HANDLE: &str = "group/handle focus-visible:ring-ring/25 hidden w-3 shrink-0 cursor-col-resize touch-none items-center justify-center rounded-full outline-none focus-visible:ring-[3px] @4xl:flex";

const ROW_HANDLE: &str = "group/handle focus-visible:ring-ring/25 hidden h-3 w-full shrink-0 cursor-row-resize touch-none items-center justify-center rounded-full outline-none focus-visible:ring-[3px] @4xl:flex";

const LINE: &str = "bg-foreground/15 group-hover/handle:bg-foreground/35 group-active/handle:bg-primary rounded-full transition-colors duration-150";

const CAPTURE: &str = r#"
const handle = document.elementFromPoint(__X__, __Y__)?.closest('[role="separator"]');
try {
  handle?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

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

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let x = point.x.to_string();
    let y = point.y.to_string();
    let pointer = event.pointer_id().to_string();
    let script = CAPTURE.replace("__X__", &x);
    let script = script.replace("__Y__", &y);
    let script = script.replace("__POINTER__", &pointer);
    let _ = document::eval(&script);
}

fn place_of(event: &PointerEvent, edge: Edge) -> f64 {
    let point = event.client_coordinates();
    if edge.is_column() {
        return point.x;
    }
    point.y
}

#[component]
pub fn ResizeHandle(
    #[props(into)] label: String,
    edge: Edge,
    room: Room,
    size: f64,
    on_resize: EventHandler<f64>,
) -> Element {
    let mut drag = use_signal(|| None::<Drag>);
    let start_drag = move |event: PointerEvent| {
        capture_pointer(&event);
        let from = place_of(&event, edge);
        drag.set(Some(Drag { from, size }));
    };
    let follow = move |event: PointerEvent| {
        let Some(start) = drag() else {
            return;
        };
        let moved = place_of(&event, edge) - start.from;
        let next = start.size + edge.growth_of(moved);
        on_resize.call(room.bounded(next));
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let next = match key.as_str() {
            "Home" => Some(room.least),
            "End" => Some(room.most),
            _ => edge
                .key_move_of(&key)
                .map(|moved| room.bounded(size + moved)),
        };
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        on_resize.call(next);
    };
    rsx! {
        div {
            role: "separator",
            tabindex: "0",
            "aria-label": "{label}",
            "aria-orientation": edge.orientation(),
            "aria-valuemin": "{room.least}",
            "aria-valuemax": "{room.most}",
            "aria-valuenow": "{size}",
            class: edge.handle_class(),
            onpointerdown: start_drag,
            onpointermove: follow,
            onpointerup: move |_| drag.set(None),
            onpointercancel: move |_| drag.set(None),
            ondoubleclick: move |_| on_resize.call(room.first),
            onkeydown: press_key,
            span { class: edge.line_class() }
        }
    }
}

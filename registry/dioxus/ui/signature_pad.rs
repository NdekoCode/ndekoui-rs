#![allow(dead_code, reason = "a screen uses only some of the parts")]

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{EraserIcon, UndoIcon};
use ndekoui_dioxus::motion::use_measured_size;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const PAD_WIDTH: f64 = 1000.0;

const PAD_HEIGHT: f64 = 400.0;

const VIEW_BOX: &str = "0 0 1000 400";

const NEAREST: f64 = 4.0;

const DEFAULT_WEIGHT: f64 = 2.5;

const FRAME: &str = "bg-card hairline-ring ring-foreground/15 relative w-full overflow-hidden rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-shadow duration-150 focus-within:ring-[3px] focus-within:ring-ring/25 data-invalid:ring-destructive/50 data-disabled:opacity-60";

const SURFACE: &str = "relative aspect-[5/2] w-full cursor-crosshair touch-none outline-none select-none data-disabled:pointer-events-none";

const LINE: &str =
    "pointer-events-none absolute inset-x-[8%] bottom-[24%] h-(--hairline) bg-foreground/20";

const HINT: &str = "text-muted-foreground pointer-events-none absolute inset-x-0 bottom-[30%] px-4 text-center text-[13px] transition-opacity duration-150 data-hidden:opacity-0";

const INK: &str = "pointer-events-none absolute inset-0 size-full";

const TOOLS: &str = "absolute top-1.5 right-1.5 flex gap-1 transition-opacity duration-150 data-hidden:pointer-events-none data-hidden:opacity-0";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokePoint {
    pub x: f64,
    pub y: f64,
}

pub type Stroke = Vec<StrokePoint>;

fn point_in(x: f64, y: f64, width: f64, height: f64) -> StrokePoint {
    let across = x / width * PAD_WIDTH;
    let down = y / height * PAD_HEIGHT;
    StrokePoint {
        x: across.clamp(0.0, PAD_WIDTH),
        y: down.clamp(0.0, PAD_HEIGHT),
    }
}

fn is_far_enough(stroke: &[StrokePoint], next: StrokePoint) -> bool {
    let Some(last) = stroke.last() else {
        return true;
    };
    let across = next.x - last.x;
    let down = next.y - last.y;
    across.hypot(down) >= NEAREST
}

fn middle_of(first: StrokePoint, second: StrokePoint) -> StrokePoint {
    StrokePoint {
        x: (first.x + second.x) / 2.0,
        y: (first.y + second.y) / 2.0,
    }
}

pub fn stroke_path(stroke: &[StrokePoint]) -> String {
    let Some(first) = stroke.first() else {
        return String::new();
    };
    let mut path = format!("M{:.1} {:.1}", first.x, first.y);
    let is_dot = stroke.len() == 1;
    if is_dot {
        path.push_str("l0.1 0");
        return path;
    }
    for pair in stroke.windows(2).skip(1) {
        let bend = pair[0];
        let end = middle_of(bend, pair[1]);
        let curve = format!("Q{:.1} {:.1} {:.1} {:.1}", bend.x, bend.y, end.x, end.y);
        path.push_str(&curve);
    }
    if let Some(last) = stroke.last() {
        let end = format!("L{:.1} {:.1}", last.x, last.y);
        path.push_str(&end);
    }
    path
}

pub fn signature_svg(strokes: &[Stroke], ink: &str) -> String {
    let paths: String = strokes
        .iter()
        .map(|stroke| format!("<path d=\"{}\"/>", stroke_path(stroke)))
        .collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{VIEW_BOX}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"6\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{paths}</svg>"
    )
}

fn undo_label_of(count: usize) -> &'static str {
    if count == 1 {
        return "Undo the only stroke";
    }
    "Undo the last stroke"
}

const CAPTURE: &str = r#"
const point = document.elementFromPoint(__X__, __Y__);
try {
  point?.closest('[data-slot="signature-surface"]')?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let with_x = CAPTURE.replace("__X__", &point.x.to_string());
    let with_y = with_x.replace("__Y__", &point.y.to_string());
    let script = with_y.replace("__POINTER__", &event.pointer_id().to_string());
    let _ = document::eval(&script);
}

#[component]
pub fn SignatureInk(
    strokes: Vec<Stroke>,
    #[props(default = DEFAULT_WEIGHT)] weight: f64,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    rsx! {
        svg {
            "viewBox": VIEW_BOX,
            "aria-hidden": "true",
            class: cn(&["text-foreground", &caller_classes]),
            for (index, stroke) in strokes.iter().enumerate() {
                path {
                    key: "{index}",
                    d: stroke_path(stroke),
                    fill: "none",
                    stroke: "currentColor",
                    "stroke-width": "{weight}",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "vector-effect": "non-scaling-stroke",
                }
            }
        }
    }
}

#[component]
pub fn SignaturePad(
    strokes: Vec<Stroke>,
    on_strokes_change: EventHandler<Vec<Stroke>>,
    #[props(into, default = "Signature".to_string())] label: String,
    #[props(into, default = "Draw your signature above the line".to_string())] hint: String,
    #[props(default = DEFAULT_WEIGHT)] weight: f64,
    #[props(default)] disabled: bool,
    #[props(default)] invalid: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let measured = use_measured_size();
    let mut held = use_signal(Vec::<StrokePoint>::new);
    let mut is_drawing = use_signal(|| false);
    let count = strokes.len();
    let is_empty = strokes.is_empty() && !is_drawing();
    let caller_classes = class.unwrap_or_default();
    let place_of = move |event: &PointerEvent| {
        let size = measured.size()?;
        let offset = event.element_coordinates();
        Some(point_in(offset.x, offset.y, size.width, size.height))
    };
    let press = move |event: PointerEvent| {
        let is_primary = event.trigger_button() == Some(MouseButton::Primary);
        let Some(point) = place_of(&event) else {
            return;
        };
        if !is_primary {
            return;
        }
        capture_pointer(&event);
        held.set(vec![point]);
        is_drawing.set(true);
    };
    let follow = move |event: PointerEvent| {
        if !is_drawing() {
            return;
        }
        let Some(point) = place_of(&event) else {
            return;
        };
        let is_new = is_far_enough(&held.peek(), point);
        if is_new {
            held.write().push(point);
        }
    };
    let drawn = strokes.clone();
    let mut finish = move || {
        if !is_drawing() {
            return;
        }
        is_drawing.set(false);
        let stroke = held.take();
        let mut next = drawn.clone();
        next.push(stroke);
        on_strokes_change.call(next);
    };
    let mut lift = finish.clone();
    let kept = strokes.clone();
    let undo = move || {
        let mut next = kept.clone();
        next.pop();
        on_strokes_change.call(next);
    };
    let undo_with_keys = undo.clone();
    let press_key = move |event: KeyboardEvent| {
        let modifiers = event.modifiers();
        let has_command = modifiers.ctrl() || modifiers.meta();
        let is_undo = has_command && event.key() == Key::Character("z".to_string());
        if is_undo {
            event.prevent_default();
            undo_with_keys();
        }
    };
    let mut shown = strokes.clone();
    if is_drawing() {
        shown.push(held());
    }
    rsx! {
        div {
            "data-slot": "signature-pad",
            role: "group",
            aria_label: label,
            "data-disabled": disabled.then_some("true"),
            "data-invalid": invalid.then_some("true"),
            class: cn(&[FRAME, &caller_classes]),
            onkeydown: press_key,
            div {
                "data-slot": "signature-surface",
                "data-disabled": disabled.then_some("true"),
                class: SURFACE,
                onresize: move |event| measured.measure(event),
                onpointerdown: press,
                onpointermove: follow,
                onpointerup: move |_| finish(),
                onpointercancel: move |_| lift(),
                span { class: LINE }
                span { class: HINT, "data-hidden": (!is_empty).then_some("true"), "{hint}" }
                SignatureInk { strokes: shown, weight, class: INK }
            }
            div { class: TOOLS, "data-hidden": (count == 0).then_some("true"),
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    disabled: disabled || count == 0,
                    aria_label: undo_label_of(count),
                    onclick: move |_| undo(),
                    UndoIcon {}
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    disabled: disabled || count == 0,
                    aria_label: "Clear the signature",
                    onclick: move |_| on_strokes_change.call(Vec::new()),
                    EraserIcon {}
                }
            }
        }
    }
}

#![allow(dead_code, reason = "a screen uses only some of the parts")]

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{EraserIcon, UndoIcon};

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

fn ink_paths(strokes: Vec<Stroke>, weight: f64) -> impl IntoView {
    strokes
        .into_iter()
        .map(move |stroke| {
            view! {
                <path
                    d=stroke_path(&stroke)
                    fill="none"
                    stroke="currentColor"
                    stroke-width=weight.to_string()
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    vector-effect="non-scaling-stroke"
                />
            }
        })
        .collect_view()
}

#[component]
pub fn SignatureInk(
    #[prop(into)] strokes: Signal<Vec<Stroke>>,
    #[prop(default = DEFAULT_WEIGHT)] weight: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["text-foreground", &caller_classes])
    };
    view! {
        <svg viewBox=VIEW_BOX aria-hidden="true" class=classes>
            {move || ink_paths(strokes.get(), weight)}
        </svg>
    }
}

#[component]
pub fn SignaturePad(
    #[prop(into)] strokes: Signal<Vec<Stroke>>,
    #[prop(into)] on_strokes_change: Callback<Vec<Stroke>>,
    #[prop(into, default = "Signature".into())] label: Signal<String>,
    #[prop(into, default = "Draw your signature above the line".into())] hint: Signal<String>,
    #[prop(default = DEFAULT_WEIGHT)] weight: f64,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let surface = NodeRef::<Div>::new();
    let held = RwSignal::new(Vec::<StrokePoint>::new());
    let is_drawing = RwSignal::new(false);
    let count = Signal::derive(move || strokes.with(Vec::len));
    let is_empty = move || count.get() == 0 && !is_drawing.get();
    let is_blocked = Signal::derive(move || disabled.get() || count.get() == 0);
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[FRAME, &caller_classes])
    };
    let place_of = move |event: &ev::PointerEvent| {
        let surface = surface.get_untracked()?;
        let bounds = surface.get_bounding_client_rect();
        let x = f64::from(event.client_x()) - bounds.left();
        let y = f64::from(event.client_y()) - bounds.top();
        Some(point_in(x, y, bounds.width(), bounds.height()))
    };
    let press = move |event: ev::PointerEvent| {
        let is_primary = event.button() == 0;
        let Some(point) = place_of(&event) else {
            return;
        };
        if !is_primary {
            return;
        }
        if let Some(surface) = surface.get_untracked() {
            let _ = surface.set_pointer_capture(event.pointer_id());
        }
        held.set(vec![point]);
        is_drawing.set(true);
    };
    let follow = move |event: ev::PointerEvent| {
        if !is_drawing.get_untracked() {
            return;
        }
        let Some(point) = place_of(&event) else {
            return;
        };
        let is_new = held.with_untracked(|stroke| is_far_enough(stroke, point));
        if is_new {
            held.update(|stroke| stroke.push(point));
        }
    };
    let finish = move || {
        if !is_drawing.get_untracked() {
            return;
        }
        is_drawing.set(false);
        let stroke = held.get_untracked();
        let mut next = strokes.get_untracked();
        next.push(stroke);
        on_strokes_change.run(next);
    };
    let undo = move || {
        let mut next = strokes.get_untracked();
        next.pop();
        on_strokes_change.run(next);
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let has_command = event.ctrl_key() || event.meta_key();
        let is_undo = has_command && event.key() == "z";
        if is_undo {
            event.prevent_default();
            undo();
        }
    };
    let shown = Signal::derive(move || {
        let mut shown = strokes.get();
        if is_drawing.get() {
            shown.push(held.get());
        }
        shown
    });
    view! {
        <div
            data-slot="signature-pad"
            role="group"
            aria-label=label
            data-disabled=move || disabled.get().then_some("true")
            data-invalid=move || invalid.get().then_some("true")
            class=classes
            on:keydown=press_key
        >
            <div
                node_ref=surface
                data-slot="signature-surface"
                data-disabled=move || disabled.get().then_some("true")
                class=SURFACE
                on:pointerdown=press
                on:pointermove=follow
                on:pointerup=move |_| finish()
                on:pointercancel=move |_| finish()
            >
                <span class=LINE></span>
                <span class=HINT data-hidden=move || (!is_empty()).then_some("true")>
                    {move || hint.get()}
                </span>
                <SignatureInk strokes=shown weight=weight class=INK />
            </div>
            <div class=TOOLS data-hidden=move || (count.get() == 0).then_some("true")>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    disabled=is_blocked
                    attr:aria-label=move || undo_label_of(count.get())
                    on_click=move |_: ev::MouseEvent| undo()
                >
                    <UndoIcon />
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    disabled=is_blocked
                    attr:aria-label="Clear the signature"
                    on_click=move |_: ev::MouseEvent| on_strokes_change.run(Vec::new())
                >
                    <EraserIcon />
                </Button>
            </div>
        </div>
    }
}

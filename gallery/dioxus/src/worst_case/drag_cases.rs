//! Drag with momentum under hard gestures: held in place and pulled past
//! it, thrown past a threshold, picked up by a grip and put back, kept
//! inside a box, thrown with nothing to stop it, and pressed on a field.
//! The values are those of ndekoui's blocks that drag: prompt-11's deck,
//! answer-05's swipe and agent-04's next station.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::GripVerticalIcon;
use ndekoui_dioxus::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, Point, Transition,
    use_drag, use_drag_area,
};

use super::{WorstCase, WorstCasePage};

const EXIT_PX: f64 = 320.0;
const TILT_DEGREES: f64 = 4.0;
const DISMISS_OFFSET: f64 = 96.0;
const DISMISS_SPEED: f64 = 500.0;
const SPRING: Transition = Transition::spring(0.3, 0.0);
const HELD: BoxSides = BoxSides {
    top: None,
    left: Some(0.0),
    bottom: None,
    right: Some(0.0),
};
const MOUSE: &str = "mouse";

fn sign_of(value: f64) -> f64 {
    if value < 0.0 {
        return -1.0;
    }
    1.0
}

fn side_of(offset: f64, speed: f64) -> f64 {
    if offset != 0.0 {
        return sign_of(offset);
    }
    sign_of(speed)
}

/// The tilt of a card `x` pixels from where it rests, as prompt-11's
/// `useTransform` gives it.
fn tilt_of(x: f64) -> String {
    let share = x / EXIT_PX;
    let clamped = share.clamp(-1.0, 1.0);
    let degrees = clamped * TILT_DEGREES;
    format!("{degrees}deg")
}

#[component]
fn HeldInPlace() -> Element {
    let card = use_drag(DragOptions {
        limits: DragLimits::Sides(HELD),
        elastic: DragElastic::Uniform(0.18),
        ..DragOptions::new(Some(DragDirection::X))
    });

    rsx! {
        WorstCase { label: "Held in place, pulled past it by its elastic share",
            div {
                "data-ndekoui-drag": card.mark(),
                "data-case": "swipe",
                onmounted: move |event| card.on_mounted(event),
                class: "bg-card flex items-center rounded-xl border text-[13px] font-medium h-14 w-64 px-4",
                "Swipe sideways"
            }
        }
    }
}

#[component]
fn ThrownCard() -> Element {
    let mut leaving_side = use_signal(|| None::<f64>);
    let end_drag = use_callback(move |info: PanInfo| {
        let is_far_enough = info.offset.x.abs() > DISMISS_OFFSET;
        let is_fast_enough = info.velocity.x.abs() > DISMISS_SPEED;
        let should_leave = is_far_enough || is_fast_enough;
        if !should_leave {
            return;
        }
        let side = side_of(info.offset.x, info.velocity.x);
        leaving_side.set(Some(side));
    });
    let card = use_drag(DragOptions {
        limits: DragLimits::Sides(HELD),
        elastic: DragElastic::Uniform(0.8),
        on_end: Some(end_drag),
        ..DragOptions::new(Some(DragDirection::X))
    });
    use_effect(move || {
        let Some(side) = leaving_side() else {
            return;
        };
        let x = side * EXIT_PX;
        let target = Point { x, y: 0.0 };
        card.animate_to(target, SPRING);
    });
    // Dioxus names no `rotate` style, and a `transform` applies after the
    // drag's `translate`, as motion's transform does.
    let offset = card.offset();
    let tilt = tilt_of(offset.x);

    rsx! {
        WorstCase { label: "Thrown past its threshold, it leaves with its speed",
            div { class: "relative h-28 w-72",
                div {
                    "data-ndekoui-drag": card.mark(),
                    "data-case": "dismiss",
                    onmounted: move |event| card.on_mounted(event),
                    transform: "rotate({tilt})",
                    class: "bg-card flex items-center rounded-xl border text-[13px] font-medium absolute inset-0 origin-bottom p-3.5",
                    "Throw this card past the line"
                }
            }
        }
    }
}

#[component]
fn PickedByItsGrip() -> Element {
    let card = use_drag(DragOptions {
        elastic: DragElastic::Uniform(0.18),
        has_momentum: false,
        snaps_to_origin: true,
        listens: false,
        ..DragOptions::new(Some(DragDirection::Both))
    });
    // A mouse takes the card anywhere; a finger only by its grip, which
    // keeps the press for itself.
    let pick_up = move |event: PointerEvent| {
        let pointer_type = event.pointer_type();
        let is_mouse = pointer_type == MOUSE;
        if is_mouse {
            card.start(&event);
        }
    };
    let pick_up_by_grip = move |event: PointerEvent| {
        event.stop_propagation();
        card.start(&event);
    };

    rsx! {
        WorstCase { label: "Picked up by its grip, back to where it rests",
            div {
                "data-ndekoui-drag": card.mark(),
                "data-case": "handle",
                onmounted: move |event| card.on_mounted(event),
                onpointerdown: pick_up,
                class: "bg-card flex h-11 w-64 items-center gap-2 rounded-lg border ps-1 pe-2 text-[13px] font-medium",
                span {
                    "data-drag-grip": "",
                    "aria-hidden": "true",
                    onpointerdown: pick_up_by_grip,
                    class: "text-muted-foreground flex size-7 shrink-0 touch-none items-center justify-center",
                    GripVerticalIcon { class: "size-4" }
                }
                "Next station"
            }
        }
    }
}

#[component]
fn KeptInsideItsBox() -> Element {
    let area = use_drag_area();
    let item = use_drag(DragOptions {
        limits: DragLimits::Inside(area),
        ..DragOptions::new(Some(DragDirection::Y))
    });

    rsx! {
        WorstCase { label: "Kept inside its box, pulled past the bottom",
            div {
                "data-ndekoui-drag-area": area.mark(),
                onmounted: move |event| area.on_mounted(event),
                class: "h-48 w-64 rounded-xl border border-dashed",
                div {
                    "data-ndekoui-drag": item.mark(),
                    "data-case": "inside",
                    onmounted: move |event| item.on_mounted(event),
                    class: "bg-card flex items-center rounded-xl border text-[13px] font-medium h-12 w-full px-4",
                    "Drag down"
                }
            }
        }
    }
}

#[component]
fn ThrownFree() -> Element {
    let item = use_drag(DragOptions::new(Some(DragDirection::Both)));

    rsx! {
        WorstCase { label: "Thrown with nothing to stop it",
            div { class: "relative h-40 w-full overflow-hidden rounded-xl border border-dashed",
                div {
                    "data-ndekoui-drag": item.mark(),
                    "data-case": "free",
                    onmounted: move |event| item.on_mounted(event),
                    class: "bg-card flex items-center rounded-xl border text-[13px] font-medium absolute top-4 left-4 size-16 justify-center",
                    "Fling"
                }
            }
        }
    }
}

#[component]
fn PressOnAField() -> Element {
    let card = use_drag(DragOptions::new(Some(DragDirection::X)));

    rsx! {
        WorstCase { label: "A press on its field types instead of dragging",
            div {
                "data-ndekoui-drag": card.mark(),
                "data-case": "typing",
                onmounted: move |event| card.on_mounted(event),
                class: "bg-card flex items-center rounded-xl border text-[13px] font-medium h-14 w-64 gap-2 px-3",
                input {
                    "aria-label": "Note",
                    value: "Press here",
                    class: "h-8 min-w-0 flex-1 rounded-md border px-2 text-[13px] font-normal",
                }
            }
        }
    }
}

#[component]
pub fn DragCases() -> Element {
    rsx! {
        WorstCasePage { title: "Drag",
            HeldInPlace {}
            ThrownCard {}
            PickedByItsGrip {}
            KeptInsideItsBox {}
            ThrownFree {}
            PressOnAField {}
        }
    }
}

use leptos::ev;
use leptos::prelude::*;
use leptos::svg::Path;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Event, FocusOptions, HtmlElement, Node};
use ndekoui_leptos::cn;

use super::data::{NODES, NodeId, node_id_of, node_of};
use super::layout::{GraphLayout, Orientation, Point, Rect, node_at, wire_path_of};
use super::node_card::{Aim, NodeCard};
use super::pipeline::{refusal_of, signature_of, source_of};
use super::session::{GraphAction, GraphState, Refused, Wire, Wiring};
use super::use_pan_zoom::use_pan_zoom;
use super::wires::{HeldLayer, HeldWire, RefusedWire, WireLayer, type_color_of};
use super::zoom_control::ZoomControl;

#[derive(Clone, Copy)]
struct Wired {
    pointer_id: i32,
    from: NodeId,
    aim: Option<NodeId>,
}

/// What the pointers on the canvas are doing: moving the view, or holding a wire out of a port.
#[derive(Clone, Copy)]
enum Gesture {
    Pan,
    Wire(Wired),
}

/// A wire lands on a node from this far around it.
const AIM_REACH: f64 = 12.0;

const FRAME: &str = "absolute inset-0 cursor-grab overflow-hidden rounded-xl outline-none select-none active:cursor-grabbing group-focus-within/canvas:touch-none";

const PLANE: &str = "absolute top-0 left-0 origin-top-left";

const MAIN_BUTTON: i16 = 0;

/// A held wire only lives while something holds it: a pointer, or the demonstration.
fn held_wiring_of(is_held: bool, wiring: Option<Wiring>) -> Option<Wiring> {
    if is_held {
        return wiring;
    }
    None
}

fn aim_of(held: Option<Wiring>, wires: &[Wire], id: NodeId) -> Aim {
    let Some(held) = held else {
        return Aim::Idle;
    };
    if held.from == id {
        return Aim::Source;
    }
    let refusal = refusal_of(wires, held.from, id);
    let can_take = refusal.is_none();
    let is_under = held.to == Some(id);
    if is_under && can_take {
        return Aim::Aimed;
    }
    if is_under {
        return Aim::Refusing;
    }
    if can_take {
        return Aim::Open;
    }
    Aim::Closed
}

/// The demonstration has no pointer, so its wire is drawn from its port to the node it aims at.
fn demo_wire_of(
    held: Option<Wiring>,
    layout: &GraphLayout,
    orientation: Orientation,
) -> Option<HeldWire> {
    let held = held?;
    let to = held.to?;
    let from = layout.place_of(held.from).output;
    let end = layout.place_of(to).input?;
    let path = wire_path_of(from, end, orientation);
    let port_type = node_of(held.from).output;
    Some(HeldWire { path, port_type })
}

fn refused_wire_of(
    refused: Option<&Refused>,
    layout: &GraphLayout,
    orientation: Orientation,
) -> Option<RefusedWire> {
    let refused = refused?;
    let from = layout.place_of(refused.from).output;
    let target = layout.place_of(refused.to);
    let end = target.input.unwrap_or(target.output);
    let path = wire_path_of(from, end, orientation);
    Some(RefusedWire {
        id: refused.id,
        path,
        end,
    })
}

fn rect_of(layout: &GraphLayout, id: Option<NodeId>) -> Option<Rect> {
    let id = id?;
    let place = layout.place_of(id);
    Some(place.rect)
}

fn input_of(layout: &GraphLayout, id: Option<NodeId>) -> Option<Point> {
    let id = id?;
    let place = layout.place_of(id);
    place.input
}

/// A wire is never over the node it leaves.
fn other_than(from: NodeId, found: Option<NodeId>) -> Option<NodeId> {
    if found == Some(from) {
        return None;
    }
    found
}

fn client_point_of(event: &ev::PointerEvent) -> Point {
    Point {
        x: f64::from(event.client_x()),
        y: f64::from(event.client_y()),
    }
}

fn hidden_of(is_ready: bool) -> &'static str {
    if is_ready {
        return "";
    }
    "invisible"
}

/// The element that listens: the frame.
fn listener_of(event: &Event) -> Option<Element> {
    let target = event.current_target()?;
    target.dyn_into::<Element>().ok()
}

fn capture(event: &ev::PointerEvent) {
    let Some(frame) = listener_of(event) else {
        return;
    };
    let _ = frame.set_pointer_capture(event.pointer_id());
}

fn release(event: &Event, pointer_id: i32) {
    let Some(frame) = listener_of(event) else {
        return;
    };
    let has_capture = frame.has_pointer_capture(pointer_id);
    if has_capture {
        let _ = frame.release_pointer_capture(pointer_id);
    }
}

fn holds_focus(frame: &HtmlElement) -> bool {
    let Some(active) = document().active_element() else {
        return false;
    };
    let node: &Node = &active;
    frame.contains(Some(node))
}

/// The canvas owns the wheel and the touch gestures while it holds the focus. Some browsers do not
/// give the focus to what is pressed, so the frame takes it first.
fn engage(frame: &HtmlElement) {
    if holds_focus(frame) {
        return;
    }
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = frame.focus_with_options(&options);
}

fn closest_of(target: &Element, selector: &str) -> Option<Element> {
    let found = target.closest(selector).ok();
    found.flatten()
}

/// The canvas of the pipeline: its wires, its nodes, a held or refused wire, and the zoom. A
/// pointer pans the view or draws a wire out of a port. `is_laid_out` stays false until the
/// editor knows how wide it is, and so which way the pipeline reads; `subject` is what Fit brings
/// into view, for its accessible name. `running_id` is the node a run is on, which the view
/// follows.
#[component]
pub fn Canvas(
    #[prop(into)] is_laid_out: Signal<bool>,
    label: String,
    subject: &'static str,
    hint_id: String,
    #[prop(into)] layout: Signal<GraphLayout>,
    #[prop(into)] orientation: Signal<Orientation>,
    state: Signal<GraphState>,
    #[prop(into)] running_id: Signal<Option<NodeId>>,
    #[prop(into)] is_demonstrating: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<GraphAction>,
    on_run: Callback<()>,
) -> impl IntoView {
    let pan_zoom = use_pan_zoom();
    let view = pan_zoom.view;
    let frame = pan_zoom.frame;
    let is_measured = pan_zoom.is_measured;
    let is_ready = Signal::derive(move || is_measured.get() && is_laid_out.get());
    let is_pointer_wiring = RwSignal::new(false);
    let gesture = StoredValue::new(None::<Gesture>);
    let live = NodeRef::<Path>::new();
    let is_locked = Signal::derive(move || running_id.get().is_some());
    let wires = Memo::new(move |_| state.with(|state| state.wires.clone()));
    let params = Memo::new(move |_| state.with(|state| state.params.clone()));
    let wiring = Memo::new(move |_| state.with(|state| state.wiring));
    let refused = Memo::new(move |_| state.with(|state| state.refused.clone()));
    let held = Memo::new(move |_| {
        let is_holding = is_demonstrating.get() || is_pointer_wiring.get();
        held_wiring_of(is_holding, wiring.get())
    });
    let demo_wiring = Memo::new(move |_| {
        let is_demo = !is_pointer_wiring.get();
        held_wiring_of(is_demo, held.get())
    });
    let demo_wire = Memo::new(move |_| {
        let demo = demo_wiring.get();
        let current = orientation.get();
        layout.with(|layout| demo_wire_of(demo, layout, current))
    });
    let refused_wire = Memo::new(move |_| {
        let current = orientation.get();
        refused.with(|refused| {
            let refused = refused.as_ref();
            layout.with(|layout| refused_wire_of(refused, layout, current))
        })
    });
    let followed_id = Memo::new(move |_| {
        let demo_to = demo_wiring.get().and_then(|wiring| wiring.to);
        let refused_to = refused.with(|refused| refused.as_ref().map(|refused| refused.to));
        let running = running_id.get();
        let after_run = running.or(demo_to);
        after_run.or(refused_to)
    });
    let pinned_rect = Memo::new(move |_| {
        let id = followed_id.get();
        layout.with(|layout| rect_of(layout, id))
    });
    let bounds = Memo::new(move |_| layout.with(|layout| layout.bounds));

    // React sets the scene, then settles once the frame is ready and each time the pipeline turns.
    // The bounds only change when it turns, so one effect does both, in that order.
    Effect::new(move |_| {
        orientation.track();
        view.set_scene(bounds.get());
        if is_ready.get() {
            view.settle();
        }
    });
    Effect::new(move |_| view.pin(pinned_rect.get()));

    // The wire ends on the pointer, or on the port of the node it is over.
    let draw_live = move |active: Wired, client: Point| {
        let point = view.to_plane(client);
        let current = orientation.get_untracked();
        let found = layout.with_untracked(|layout| node_at(layout, point, AIM_REACH));
        let aim = other_than(active.from, found);
        let from = layout.with_untracked(|layout| layout.place_of(active.from).output);
        let input = layout.with_untracked(|layout| input_of(layout, aim));
        let end = input.unwrap_or(point);
        let path = wire_path_of(from, end, current);
        if let Some(element) = live.get_untracked() {
            let _ = element.set_attribute("d", &path);
        }
        let is_same_aim = aim == active.aim;
        if is_same_aim {
            return;
        }
        let aimed = Wired { aim, ..active };
        gesture.set_value(Some(Gesture::Wire(aimed)));
        on_action.run(GraphAction::WireAimed { to: aim });
    };
    let clear_live = move || {
        if let Some(element) = live.get_untracked() {
            let _ = element.remove_attribute("d");
        }
    };
    let start_wire = move |event: &ev::PointerEvent, from: NodeId| {
        capture(event);
        let active = Wired {
            pointer_id: event.pointer_id(),
            from,
            aim: None,
        };
        gesture.set_value(Some(Gesture::Wire(active)));
        if let Some(element) = live.get_untracked() {
            let color = type_color_of(node_of(from).output);
            let stroke = format!("stroke:{color}");
            let _ = element.set_attribute("style", &stroke);
        }
        is_pointer_wiring.set(true);
        on_action.run(GraphAction::WireStarted { from });
        draw_live(active, client_point_of(event));
    };
    let start_pan = move |event: &ev::PointerEvent| {
        capture(event);
        gesture.set_value(Some(Gesture::Pan));
        view.grab(event.pointer_id(), client_point_of(event));
    };
    let start_gesture = move |event: ev::PointerEvent| {
        let Some(frame) = frame.get_untracked() else {
            return;
        };
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let Some(target) = target else {
            return;
        };
        let target_node: &Node = &target;
        let is_main_button = event.button() == MAIN_BUTTON;
        let is_on_canvas = frame.contains(Some(target_node));
        if !is_main_button || !is_on_canvas {
            return;
        }
        let control = closest_of(&target, "[data-canvas-control]");
        if control.is_some() {
            return;
        }
        engage(&frame);
        if let Some(active) = gesture.get_value() {
            if matches!(active, Gesture::Pan) {
                start_pan(&event);
            }
            return;
        }
        let port = closest_of(&target, "[data-port]");
        let key = port.and_then(|port| port.get_attribute("data-port"));
        let from = key.as_deref().and_then(node_id_of);
        let is_free = !is_locked.get_untracked();
        let wire_from = from.filter(|_| is_free);
        if let Some(from) = wire_from {
            start_wire(&event, from);
            return;
        }
        start_pan(&event);
    };
    let move_gesture = move |event: ev::PointerEvent| {
        let Some(active) = gesture.get_value() else {
            return;
        };
        let Gesture::Wire(wired) = active else {
            view.drag(event.pointer_id(), client_point_of(&event));
            return;
        };
        if event.pointer_id() == wired.pointer_id {
            draw_live(wired, client_point_of(&event));
        }
    };
    let end_wire = move |action: GraphAction| {
        clear_live();
        is_pointer_wiring.set(false);
        on_action.run(action);
    };
    let finish_gesture = move |event: &ev::PointerEvent, wire_action: GraphAction| {
        let Some(active) = gesture.get_value() else {
            return;
        };
        let Gesture::Wire(wired) = active else {
            view.release(event.pointer_id());
            if !view.is_held() {
                gesture.set_value(None);
            }
            return;
        };
        if event.pointer_id() != wired.pointer_id {
            return;
        }
        gesture.set_value(None);
        end_wire(wire_action);
    };
    let end_gesture =
        move |event: ev::PointerEvent| finish_gesture(&event, GraphAction::WireDropped);
    let cancel_gesture =
        move |event: ev::PointerEvent| finish_gesture(&event, GraphAction::WireCancelled);
    let cancel_on_escape = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        if !is_escape {
            return;
        }
        let Some(Gesture::Wire(wired)) = gesture.get_value() else {
            return;
        };
        release(&event, wired.pointer_id);
        gesture.set_value(None);
        end_wire(GraphAction::WireCancelled);
    };
    // A node that takes the focus from the keyboard is brought into view. A pressed one is already
    // under the pointer.
    let reveal_node = Callback::new(move |id: NodeId| {
        let is_pointer_down = gesture.with_value(Option::is_some);
        if is_pointer_down {
            return;
        }
        let rect = layout.with_untracked(|layout| layout.place_of(id).rect);
        view.reveal(rect);
    });

    let plane_class = move || {
        let hidden = hidden_of(is_ready.get());
        cn(&[PLANE, hidden])
    };
    let cards = NODES.iter().map(|node| {
        let id = node.id;
        let place = Memo::new(move |_| layout.with(|layout| layout.place_of(id)));
        let run = Memo::new(move |_| state.with(|state| state.run_of(id).clone()));
        let source_id = Memo::new(move |_| wires.with(|wires| source_of(wires, id)));
        let signature =
            Memo::new(move |_| state.with(|state| signature_of(&state.wires, &state.params, id)));
        let aim = Memo::new(move |_| {
            let current = held.get();
            wires.with(|wires| aim_of(current, wires, id))
        });
        let is_output_held = Memo::new(move |_| {
            let is_held_from = held.get().is_some_and(|held| held.from == id);
            let is_pressed = pressed.get() == Some(node.out_press);
            is_held_from || is_pressed
        });
        let is_retry_pressed = Memo::new(move |_| pressed.get() == Some("retry"));
        view! {
            <NodeCard
                node=node
                place=place
                run=run
                params=params
                wires=wires
                source_id=source_id
                signature=signature
                aim=aim
                is_output_held=is_output_held
                is_locked=is_locked
                is_retry_pressed=is_retry_pressed
                on_action=on_action
                on_run=on_run
                on_reveal=reveal_node
            />
        }
    });
    let cards = cards.collect_view();
    // Keyed on the refusal: each one says its reason again.
    let refusal_note = move || {
        let wire = refused_wire.get()?;
        let reason = refused.with(|refused| {
            let refused = refused.as_ref()?;
            Some(refused.reason.clone())
        })?;
        Some(view! { <RefusalNote at=wire.end reason=reason /> })
    };

    view! {
        <div
            node_ref=frame
            role="group"
            aria-label=label
            aria-describedby=hint_id
            tabindex="-1"
            on:pointerdown=start_gesture
            on:pointermove=move_gesture
            on:pointerup=end_gesture
            on:pointercancel=cancel_gesture
            on:lostpointercapture=cancel_gesture
            on:keydown=cancel_on_escape
            class=FRAME
        >
            <div node_ref=pan_zoom.plane class=plane_class>
                <WireLayer layout=layout />
                {cards}
                <HeldLayer demo=demo_wire refused=refused_wire live=live />
                {refusal_note}
            </div>
        </div>
        <ZoomControl view=view subject=subject />
    }
}

/// Why the wire was refused, said where it was let go. It is drawn inside the canvas, hanging from
/// a point without width, so it never leaves the block nor widens the page.
#[component]
fn RefusalNote(at: Point, reason: String) -> impl IntoView {
    let raised = at.y - 14.0;
    let note_style = format!("transform:translate({}px, {raised}px)", at.x);
    view! {
        <div style=note_style class="absolute top-0 left-0 z-10 w-0">
            <p class="surface-raised text-destructive-ink w-max max-w-56 -translate-x-1/2 -translate-y-full rounded-lg px-2 py-1 text-xs leading-snug font-medium text-balance transition-opacity duration-150 starting:opacity-0">
                {reason}
            </p>
        </div>
    }
}

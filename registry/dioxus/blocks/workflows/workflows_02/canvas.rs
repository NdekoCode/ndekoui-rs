use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::data::{NODES, NodeId, node_id_of, node_of};
use super::layout::{GraphLayout, Orientation, Point, Rect, node_at, wire_path_of};
use super::node_card::{Aim, NodeCard};
use super::pipeline::{refusal_of, signature_of, source_of};
use super::session::{GraphAction, GraphState, Refused, Wire, Wiring};
use super::use_pan_zoom::{VIEW_SCRIPT, use_pan_zoom};
use super::wires::{HeldLayer, HeldWire, RefusedWire, WireLayer};
use super::zoom_control::ZoomControl;

/// A wire held out of a port by a pointer, and the node it is over.
#[derive(Clone, Copy)]
struct Wired {
    from: NodeId,
    aim: Option<NodeId>,
}

/// A wire lands on a node from this far around it.
const AIM_REACH: f64 = 12.0;

const FRAME: &str = "absolute inset-0 cursor-grab overflow-hidden rounded-xl outline-none select-none active:cursor-grabbing group-focus-within/canvas:touch-none";

const PLANE: &str = "absolute top-0 left-0 origin-top-left";

const WIRE_STARTED: &str = "wireStarted";

const WIRE_MOVED: &str = "wireMoved";

const WIRE_DROPPED: &str = "wireDropped";

/// What the script reports: what happened, the key of a port, and a point of the plane or the
/// zoom.
type Report = (String, String, f64, f64);

/// Where `GESTURE_SCRIPT` takes the selector of the frame.
const FRAME_SLOT: &str = "__FRAME__";

/// What the pointers do on the canvas, in the page, after `VIEW_SCRIPT`: one pans or pinches the
/// view, one pressed on a port draws a wire, whose points of the plane go to Rust. Escape lets
/// a wire go. A focused node comes into view unless a pointer is down. It ends on `close`.
const GESTURE_SCRIPT: &str = r#"
const frame = document.querySelector(__FRAME__);
const plane = frame?.firstElementChild;
if (frame && plane) {
  const report = (kind, key, x, y) => dioxus.send([kind, key, x, y]);
  const view = createCanvasView(frame, plane, (percent) => report("percent", "", percent, 0));
  const stopWatching = watchFrame(frame, view, () => report("measured", "", 0, 0));
  let gesture = null;
  let isLocked = false;

  function clientPointOf(event) {
    return { x: event.clientX, y: event.clientY };
  }

  function reportWire(kind, key, event) {
    const point = view.toPlane(clientPointOf(event));
    report(kind, key, point.x, point.y);
  }

  // The canvas owns the wheel and the touch gestures while it holds the focus. Some browsers do
  // not give the focus to what is pressed, so the frame takes it first.
  function engage() {
    if (!frame.contains(document.activeElement)) {
      frame.focus({ preventScroll: true });
    }
  }

  function startWire(event, from) {
    frame.setPointerCapture(event.pointerId);
    gesture = { kind: "wire", pointerId: event.pointerId };
    reportWire("wireStarted", from, event);
  }

  function startPan(event) {
    frame.setPointerCapture(event.pointerId);
    gesture = { kind: "pan" };
    view.grab(event.pointerId, clientPointOf(event));
  }

  function startGesture(event) {
    const target = event.target;
    const isMainButton = event.button === 0;
    const isElement = target instanceof Element;
    if (!isMainButton || !isElement) {
      return;
    }
    if (target.closest("[data-canvas-control]")) {
      return;
    }
    engage();
    if (gesture) {
      if (gesture.kind === "pan") {
        startPan(event);
      }
      return;
    }
    const port = target.closest("[data-port]");
    const from = port?.dataset.port;
    if (from && !isLocked) {
      startWire(event, from);
      return;
    }
    startPan(event);
  }

  function moveGesture(event) {
    if (!gesture) {
      return;
    }
    if (gesture.kind === "pan") {
      view.drag(event.pointerId, clientPointOf(event));
      return;
    }
    if (event.pointerId === gesture.pointerId) {
      reportWire("wireMoved", "", event);
    }
  }

  function finishGesture(event, kind) {
    if (!gesture) {
      return;
    }
    if (gesture.kind === "pan") {
      view.release(event.pointerId);
      if (!view.isHeld()) {
        gesture = null;
      }
      return;
    }
    if (event.pointerId !== gesture.pointerId) {
      return;
    }
    gesture = null;
    report(kind, "", 0, 0);
  }

  const endGesture = (event) => finishGesture(event, "wireDropped");
  const cancelGesture = (event) => finishGesture(event, "wireCancelled");

  function cancelOnEscape(event) {
    const isWiring = gesture?.kind === "wire";
    if (event.key !== "Escape" || !isWiring) {
      return;
    }
    if (frame.hasPointerCapture(gesture.pointerId)) {
      frame.releasePointerCapture(gesture.pointerId);
    }
    gesture = null;
    report("wireCancelled", "", 0, 0);
  }

  const listeners = [
    ["pointerdown", startGesture],
    ["pointermove", moveGesture],
    ["pointerup", endGesture],
    ["pointercancel", cancelGesture],
    ["lostpointercapture", cancelGesture],
    ["keydown", cancelOnEscape],
  ];
  for (const [type, listener] of listeners) {
    frame.addEventListener(type, listener);
  }
  while (true) {
    const command = await dioxus.recv();
    const [kind, value] = command;
    if (kind === "close") {
      break;
    }
    if (kind === "locked") {
      isLocked = value === 1;
      continue;
    }
    if (kind === "reveal") {
      if (gesture === null) {
        view.reveal(boxOf(command));
      }
      continue;
    }
    commandView(view, command);
  }
  for (const [type, listener] of listeners) {
    frame.removeEventListener(type, listener);
  }
  stopWatching();
}
"#;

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

/// The wire a pointer holds: it ends on the pointer, or on the port of the node it is over.
fn live_of(
    layout: &GraphLayout,
    orientation: Orientation,
    from: NodeId,
    point: Point,
) -> (HeldWire, Option<NodeId>) {
    let found = node_at(layout, point, AIM_REACH);
    let aim = other_than(from, found);
    let start = layout.place_of(from).output;
    let input = input_of(layout, aim);
    let end = input.unwrap_or(point);
    let path = wire_path_of(start, end, orientation);
    let port_type = node_of(from).output;
    let held = HeldWire { path, port_type };
    (held, aim)
}

fn wire_end_of(kind: &str) -> GraphAction {
    if kind == WIRE_DROPPED {
        return GraphAction::WireDropped;
    }
    GraphAction::WireCancelled
}

fn hidden_of(is_ready: bool) -> &'static str {
    if is_ready {
        return "";
    }
    "invisible"
}

fn canvas_script_of(frame_selector: &str) -> String {
    let quoted = format!("{frame_selector:?}");
    let gestures = GESTURE_SCRIPT.replace(FRAME_SLOT, &quoted);
    format!("{VIEW_SCRIPT}{gestures}")
}

/// Hands each report of the script to `take`, until the script ends.
async fn follow_reports(mut script: Eval, take: Callback<Report>) {
    loop {
        let received = script.recv::<Report>().await;
        let Ok(report) = received else {
            return;
        };
        take.call(report);
    }
}

/// The canvas of the pipeline: its wires, its nodes, a held or refused wire, and the zoom. A
/// pointer pans the view or draws a wire out of a port. `is_laid_out` stays false until the
/// editor knows how wide it is, and so which way the pipeline reads; `subject` is what Fit brings
/// into view, for its accessible name. `running_id` is the node a run is on, which the view
/// follows.
#[component]
pub fn Canvas(
    is_laid_out: bool,
    label: String,
    subject: &'static str,
    hint_id: String,
    layout: GraphLayout,
    orientation: Orientation,
    state: GraphState,
    running_id: Option<NodeId>,
    is_demonstrating: bool,
    pressed: Option<&'static str>,
    on_action: EventHandler<GraphAction>,
    on_run: EventHandler<()>,
) -> Element {
    let view = use_pan_zoom();
    let mut is_pointer_wiring = use_signal(|| false);
    let mut live = use_signal(|| None::<HeldWire>);
    let mut wired = use_hook(|| CopyValue::new(None::<Wired>));
    let is_ready = view.is_measured() && is_laid_out;
    let is_locked = running_id.is_some();
    let is_holding = is_demonstrating || is_pointer_wiring();
    let held = held_wiring_of(is_holding, state.wiring);
    let is_demo = !is_pointer_wiring();
    let demo_wiring = held_wiring_of(is_demo, held);
    let demo_wire = demo_wire_of(demo_wiring, &layout, orientation);
    let refused_wire = refused_wire_of(state.refused.as_ref(), &layout, orientation);
    let demo_to = demo_wiring.and_then(|wiring| wiring.to);
    let refused_to = state.refused.as_ref().map(|refused| refused.to);
    let after_run = running_id.or(demo_to);
    let followed_id = after_run.or(refused_to);
    let pinned_rect = rect_of(&layout, followed_id);
    let bounds = layout.bounds;
    let frame_selector = format!("[aria-describedby={hint_id:?}]");
    let report_layout = layout.clone();

    let take = use_callback(move |report: Report| {
        let (kind, key, x, y) = report;
        let is_views = view.take_report(&kind, x);
        if is_views {
            return;
        }
        if kind == WIRE_STARTED {
            let Some(from) = node_id_of(&key) else {
                return;
            };
            is_pointer_wiring.set(true);
            on_action.call(GraphAction::WireStarted { from });
            wired.set(Some(Wired { from, aim: None }));
        }
        let is_holding = kind == WIRE_STARTED || kind == WIRE_MOVED;
        if !is_holding {
            wired.set(None);
            live.set(None);
            is_pointer_wiring.set(false);
            on_action.call(wire_end_of(&kind));
            return;
        }
        let Some(active) = *wired.peek() else {
            return;
        };
        let point = Point { x, y };
        let (held_wire, aim) = live_of(&report_layout, orientation, active.from, point);
        live.set(Some(held_wire));
        if aim == active.aim {
            return;
        }
        wired.set(Some(Wired { aim, ..active }));
        on_action.call(GraphAction::WireAimed { to: aim });
    });

    // Effects run after mount, and never on the server. The script starts first, so the commands
    // of the effects below reach it.
    use_effect(move || {
        let source = canvas_script_of(&frame_selector);
        let running = view.start(&source);
        spawn(follow_reports(running, take));
    });
    // React sets the scene, then settles once the frame is ready and each time the pipeline turns.
    // The bounds only change when it turns, so one effect does both, in that order.
    use_effect(use_reactive(
        (&bounds, &is_ready, &orientation),
        move |(bounds, is_ready, _)| {
            view.set_scene(bounds);
            if is_ready {
                view.settle();
            }
        },
    ));
    use_effect(use_reactive((&pinned_rect,), move |(pinned_rect,)| {
        view.pin(pinned_rect);
    }));
    use_effect(use_reactive((&is_locked,), move |(is_locked,)| {
        view.lock(is_locked);
    }));

    let hidden = hidden_of(is_ready);
    let plane_class = cn(&[PLANE, hidden]);
    let held_from = held.map(|held| held.from);
    let is_retry_pressed = pressed == Some("retry");
    let cards = NODES.iter().map(|node| {
        let id = node.id;
        let place = layout.place_of(id);
        let rect = place.rect;
        let is_from_here = held_from == Some(id);
        let is_pressed = pressed == Some(node.out_press);
        let is_output_held = is_from_here || is_pressed;
        rsx! {
            NodeCard {
                key: "{node.key}",
                id,
                place,
                run: state.run_of(id).clone(),
                params: state.params.clone(),
                wires: state.wires.clone(),
                source_id: source_of(&state.wires, id),
                signature: signature_of(&state.wires, &state.params, id),
                aim: aim_of(held, &state.wires, id),
                is_output_held,
                is_locked,
                is_retry_pressed,
                on_action,
                on_run,
                // A node that takes the focus from the keyboard is brought into view. A pressed
                // one is already under the pointer, which the script knows.
                on_reveal: move |_: NodeId| view.reveal(rect),
            }
        }
    });
    let refusal = state.refused.as_ref().zip(refused_wire.as_ref());

    rsx! {
        div {
            role: "group",
            "aria-label": label,
            "aria-describedby": hint_id,
            tabindex: "-1",
            class: FRAME,
            div { class: plane_class,
                WireLayer { layout: layout.clone() }
                {cards}
                HeldLayer {
                    demo: demo_wire,
                    refused: refused_wire.clone(),
                    live,
                }
                // Keyed on the refusal: each one says its reason again.
                if let Some((refused, wire)) = refusal {
                    RefusalNote {
                        key: "{refused.id}",
                        at: wire.end,
                        reason: refused.reason.clone(),
                    }
                }
            }
        }
        ZoomControl { view, subject }
    }
}

/// Why the wire was refused, said where it was let go. It is drawn inside the canvas, hanging from
/// a point without width, so it never leaves the block nor widens the page.
#[component]
fn RefusalNote(at: Point, reason: String) -> Element {
    let raised = at.y - 14.0;
    let note_style = format!("transform:translate({}px, {raised}px)", at.x);
    rsx! {
        div { style: "{note_style}", class: "absolute top-0 left-0 z-10 w-0",
            p { class: "surface-raised text-destructive-ink w-max max-w-56 -translate-x-1/2 -translate-y-full rounded-lg px-2 py-1 text-xs leading-snug font-medium text-balance transition-opacity duration-150 starting:opacity-0",
                "{reason}"
            }
        }
    }
}

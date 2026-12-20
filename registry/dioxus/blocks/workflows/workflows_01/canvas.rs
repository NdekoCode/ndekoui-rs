use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::data::{OUTPUT_IDS, OutputId, output_of};
use super::graph::{Graph, Problem, can_connect, neighbour_of, problems_of_step, step_of};
use super::layout::{
    CanvasLayout, Cell, Orientation, Point, Rect, dragged_cell_of, grid_of, move_of_key,
    nudged_cell_of, step_at, wire_path_of,
};
use super::session::{BuilderAction, Wiring};
use super::step_card::{Aim, StepCard};
use super::use_pan_zoom::{VIEW_SCRIPT, use_pan_zoom};
use super::wires::{HeldLayer, WireLayer};
use super::zoom_control::ZoomControl;

/// A wire held out of a port by a pointer, and the step it would land on.
#[derive(Clone, Copy)]
struct Wired {
    from: &'static str,
    output: OutputId,
    aim: Option<&'static str>,
}

/// A step a pointer moves along the grid: the cell it started on, and the cell it is on.
#[derive(Clone, Copy)]
struct Lifted {
    id: &'static str,
    origin: Cell,
    cell: Cell,
}

/// A wire lands on a step from this far around its card.
const AIM_REACH: f64 = 14.0;

const FRAME: &str = "absolute inset-0 cursor-grab overflow-hidden rounded-xl outline-none select-none active:cursor-grabbing group-focus-within/canvas:touch-none";

const GRID_LINES: &str = "pointer-events-none absolute inset-0 transition-opacity duration-200 [--line:color-mix(in_oklab,var(--foreground)_8%,transparent)] bg-[linear-gradient(to_right,var(--line)_1px,transparent_1px),linear-gradient(to_bottom,var(--line)_1px,transparent_1px)]";

const PLANE: &str = "absolute top-0 left-0 origin-top-left";

const WIRE_STARTED: &str = "wireStarted";

const WIRE_MOVED: &str = "wireMoved";

const WIRE_DROPPED: &str = "wireDropped";

const WIRE_CANCELLED: &str = "wireCancelled";

const LIFTED: &str = "lifted";

const STEP_MOVED: &str = "stepMoved";

const PUT: &str = "put";

const OPEN: &str = "open";

/// What the script reports: what happened, a step or a port, and a point of the plane, a shift
/// along the plane or a flag.
type Report = (String, String, f64, f64);

/// Where `GESTURE_SCRIPT` takes the selector of the frame.
const FRAME_SLOT: &str = "__FRAME__";

/// What the pointers do on the canvas, in the page, after `VIEW_SCRIPT`. A press has not yet
/// chosen between a click, a move and a pan: a mouse that moves a few pixels lifts the step, a
/// finger held still lifts it and a finger that moves first pans. A second finger turns either
/// into a pinch. A press on a port draws a wire, whose points of the plane go to Rust, and Escape
/// lets it go. A click on a step opens it, unless it ends a move. A focused step comes into view
/// unless a pointer is down. While a step moves, the grid follows the view. It ends on `close`.
const GESTURE_SCRIPT: &str = r#"
const MOUSE_SLOP = 4;
const TOUCH_SLOP = 8;
const HOLD_MS = 220;
const frame = document.querySelector(__FRAME__);
const grid = frame?.firstElementChild;
const plane = frame?.lastElementChild;
if (frame && grid && plane) {
  const report = (kind, key, x, y) => dioxus.send([kind, key, x, y]);
  const view = createCanvasView(frame, plane, (percent) => report("percent", "", percent, 0));
  const stopWatching = watchFrame(frame, view, () => report("measured", "", 0, 0));
  let gesture = null;
  let hold = undefined;
  let didDrag = false;
  let stopGrid = null;

  function clientPointOf(event) {
    return { x: event.clientX, y: event.clientY };
  }

  function slopOf(isTouch) {
    if (isTouch) {
      return TOUCH_SLOP;
    }
    return MOUSE_SLOP;
  }

  // The canvas owns the wheel and the touch gestures while it holds the focus. Some browsers do
  // not give the focus to a pressed button, so the frame takes it first.
  function engage() {
    if (!frame.contains(document.activeElement)) {
      frame.focus({ preventScroll: true });
    }
  }

  function startWire(event, from, output) {
    frame.setPointerCapture(event.pointerId);
    gesture = { kind: "wire", pointerId: event.pointerId };
    const point = view.toPlane(clientPointOf(event));
    report("wireStarted", `${from}:${output}`, point.x, point.y);
  }

  function lift(press) {
    clearTimeout(hold);
    frame.setPointerCapture(press.pointerId);
    gesture = { ...press, kind: "move" };
    didDrag = true;
    report("lifted", press.stepId, 0, 0);
  }

  function liftIfStillPressed(pointerId) {
    const active = gesture;
    const isPress = active?.kind === "press";
    const isSamePress = isPress && active.pointerId === pointerId;
    if (isSamePress) {
      lift(active);
    }
  }

  function startPress(event, stepId) {
    const isTouch = event.pointerType === "touch";
    const pointerId = event.pointerId;
    gesture = {
      kind: "press",
      pointerId,
      stepId,
      startX: event.clientX,
      startY: event.clientY,
      isTouch,
    };
    if (isTouch) {
      hold = setTimeout(() => liftIfStillPressed(pointerId), HOLD_MS);
    }
  }

  function startPan(event) {
    clearTimeout(hold);
    frame.setPointerCapture(event.pointerId);
    gesture = { kind: "pan" };
    view.grab(event.pointerId, clientPointOf(event));
  }

  // A second finger turns a pan into a pinch, even when the first one came down on a step.
  function joinGesture(event, active) {
    const isTouchPress = active.kind === "press" && active.isTouch;
    if (isTouchPress) {
      view.grab(active.pointerId, { x: active.startX, y: active.startY });
      frame.setPointerCapture(active.pointerId);
      startPan(event);
      return;
    }
    if (active.kind === "pan") {
      startPan(event);
    }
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
      joinGesture(event, gesture);
      return;
    }
    didDrag = false;
    const card = target.closest("[data-step]");
    const stepId = card?.dataset.step;
    const port = target.closest("[data-port]");
    const output = port?.dataset.port;
    if (stepId && output) {
      startWire(event, stepId, output);
      return;
    }
    if (stepId) {
      startPress(event, stepId);
      return;
    }
    startPan(event);
  }

  function movePress(event, press) {
    const dx = event.clientX - press.startX;
    const dy = event.clientY - press.startY;
    const distance = Math.hypot(dx, dy);
    if (distance < slopOf(press.isTouch)) {
      return;
    }
    if (press.isTouch) {
      startPan(event);
      return;
    }
    lift(press);
  }

  // Rust turns the shift along the plane into a cell of the grid.
  function moveStep(event, move) {
    const zoom = view.zoom();
    const shiftX = event.clientX - move.startX;
    const shiftY = event.clientY - move.startY;
    const dx = shiftX / zoom;
    const dy = shiftY / zoom;
    report("stepMoved", move.stepId, dx, dy);
  }

  function moveGesture(event) {
    const active = gesture;
    if (!active) {
      return;
    }
    if (active.kind === "pan") {
      view.drag(event.pointerId, clientPointOf(event));
      return;
    }
    if (event.pointerId !== active.pointerId) {
      return;
    }
    if (active.kind === "wire") {
      const point = view.toPlane(clientPointOf(event));
      report("wireMoved", "", point.x, point.y);
      return;
    }
    if (active.kind === "press") {
      movePress(event, active);
      return;
    }
    moveStep(event, active);
  }

  function finishGesture(event, wireKind) {
    const active = gesture;
    if (!active) {
      return;
    }
    if (active.kind === "pan") {
      view.release(event.pointerId);
      if (!view.isHeld()) {
        gesture = null;
      }
      return;
    }
    if (event.pointerId !== active.pointerId) {
      return;
    }
    clearTimeout(hold);
    gesture = null;
    if (active.kind === "wire") {
      report(wireKind, "", 0, 0);
      return;
    }
    if (active.kind === "move") {
      report("put", "", 0, 0);
    }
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

  // The click that ends a move belongs to the move. A click made with a key never does.
  function openStep(event) {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const button = target.closest("[data-step-button]");
    if (!button) {
      return;
    }
    const isFromKeyboard = event.detail === 0;
    const endsMove = didDrag && !isFromKeyboard;
    didDrag = false;
    if (endsMove) {
      return;
    }
    const keyboard = Number(isFromKeyboard);
    report("open", button.dataset.stepButton, keyboard, 0);
  }

  function syncGrid(cell) {
    const zoom = view.zoom();
    const origin = view.origin();
    const width = cell.x * zoom;
    const height = cell.y * zoom;
    grid.style.backgroundSize = `${width}px ${height}px`;
    grid.style.backgroundPosition = `${origin.x}px ${origin.y}px`;
  }

  function followGrid([, isMoving, x, y]) {
    stopGrid?.();
    stopGrid = null;
    if (isMoving !== 1) {
      return;
    }
    const sync = () => syncGrid({ x, y });
    sync();
    stopGrid = view.subscribe(sync);
  }

  const listeners = [
    ["pointerdown", startGesture],
    ["pointermove", moveGesture],
    ["pointerup", endGesture],
    ["pointercancel", cancelGesture],
    ["lostpointercapture", cancelGesture],
    ["keydown", cancelOnEscape],
    ["click", openStep],
  ];
  for (const [type, listener] of listeners) {
    frame.addEventListener(type, listener);
  }
  while (true) {
    const command = await dioxus.recv();
    const [kind] = command;
    if (kind === "close") {
      break;
    }
    if (kind === "grid") {
      followGrid(command);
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
  clearTimeout(hold);
  stopGrid?.();
  stopWatching();
}
"#;

/// Moves the focus to a step that is already on the canvas.
const FOCUS_STEP: &str = r#"
const selector = await dioxus.recv();
document.querySelector(selector)?.focus();
"#;

fn grid_tone_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "opacity-100";
    }
    "opacity-0"
}

/// A held wire only lives while something holds it: a pointer, or the demonstration.
fn held_wiring_of(is_held: bool, wiring: Option<Wiring>) -> Option<Wiring> {
    if is_held {
        return wiring;
    }
    None
}

fn aim_of(held: Option<Wiring>, graph: &Graph, id: &str) -> Aim {
    let Some(held) = held else {
        return Aim::Idle;
    };
    if held.from == id {
        return Aim::Source;
    }
    if held.to == Some(id) {
        return Aim::Aimed;
    }
    if can_connect(graph, held.from, id) {
        return Aim::Open;
    }
    Aim::Closed
}

fn is_pressed_port(pressed: &str, id: &str, output: OutputId) -> bool {
    let port = format!("port-{id}-{}", output.key());
    pressed == port
}

/// The output a wire leaves: the one being held, or the one the demonstration is pressing.
fn held_output_of(id: &str, held: Option<Wiring>, pressed: Option<&str>) -> Option<OutputId> {
    let is_from_here = held.is_some_and(|wiring| wiring.from == id);
    if is_from_here {
        return held.map(|wiring| wiring.output);
    }
    let pressed = pressed?;
    let mut outputs = OUTPUT_IDS.into_iter();
    outputs.find(|output| is_pressed_port(pressed, id, *output))
}

/// The demonstration has no pointer, so its wire is drawn from its port to the step it aims at.
fn demo_path_of(
    held: Option<Wiring>,
    layout: &CanvasLayout,
    orientation: Orientation,
) -> Option<String> {
    let held = held?;
    let to = held.to?;
    let source = layout.place_of(held.from)?;
    let from = source.output_of(held.output)?;
    let target = layout.place_of(to)?;
    let end = target.input?;
    let path = wire_path_of(from, end, orientation);
    Some(path)
}

fn rect_of(layout: &CanvasLayout, id: Option<&str>) -> Option<Rect> {
    let id = id?;
    let place = layout.place_of(id)?;
    Some(place.rect)
}

fn input_of(layout: &CanvasLayout, id: Option<&str>) -> Option<Point> {
    let id = id?;
    let place = layout.place_of(id)?;
    place.input
}

fn held_id_of(is_held: bool, id: Option<&'static str>) -> Option<&'static str> {
    if is_held {
        return id;
    }
    None
}

/// The step a wire would land on: only one it may reach.
fn aim_at(layout: &CanvasLayout, graph: &Graph, point: Point, from: &str) -> Option<&'static str> {
    let id = step_at(layout, point, AIM_REACH)?;
    if !can_connect(graph, from, id) {
        return None;
    }
    Some(id)
}

/// The wire a pointer holds: it ends on the pointer, or on the port of the step it would land on.
fn live_of(
    layout: &CanvasLayout,
    graph: &Graph,
    orientation: Orientation,
    active: Wired,
    point: Point,
) -> Option<(String, Option<&'static str>)> {
    let source = layout.place_of(active.from)?;
    let from = source.output_of(active.output)?;
    let aim = aim_at(layout, graph, point, active.from);
    let input = input_of(layout, aim);
    let end = input.unwrap_or(point);
    let path = wire_path_of(from, end, orientation);
    Some((path, aim))
}

/// A wire held out of a port of a step, as the script names it: `step:output`.
fn wired_of(graph: &Graph, key: &str) -> Option<Wired> {
    let (step_key, output_key) = key.split_once(':')?;
    let step = step_of(&graph.steps, Some(step_key))?;
    let output = output_of(output_key)?;
    let wired = Wired {
        from: step.id,
        output,
        aim: None,
    };
    Some(wired)
}

fn lifted_of(graph: &Graph, key: &str) -> Option<Lifted> {
    let step = step_of(&graph.steps, Some(key))?;
    let origin = Cell {
        level: step.level,
        lane: step.lane,
    };
    let lifted = Lifted {
        id: step.id,
        origin,
        cell: origin,
    };
    Some(lifted)
}

fn wire_end_of(kind: &str) -> BuilderAction {
    if kind == WIRE_DROPPED {
        return BuilderAction::WireDropped;
    }
    BuilderAction::WireCancelled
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

fn focus_step(frame_selector: &str, id: &str) {
    let selector = format!("{frame_selector} [data-step-button=\"{id}\"]");
    let script = document::eval(FOCUS_STEP);
    let _ = script.send(selector);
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

/// The canvas of the workflow: its grid, its wires, its steps, a held wire, and the zoom. A
/// pointer pans the view, moves a step along the grid or draws a wire out of a port; the keys move
/// between the steps, move one along the grid or remove it. `is_laid_out` stays false until the
/// builder knows how wide it is, and so which way the flow reads; `subject` is what Fit brings
/// into view, for its accessible name; `covered` is the share of the frame a sheet covers from
/// the bottom. `on_open` hears which step opens, and whether a key opened it.
#[component]
pub fn Canvas(
    is_laid_out: bool,
    label: String,
    subject: &'static str,
    hint_id: String,
    inspector_id: String,
    graph: Graph,
    problems: Vec<Problem>,
    layout: CanvasLayout,
    orientation: Orientation,
    selected_id: Option<&'static str>,
    is_inspector_open: bool,
    covered: f64,
    wiring: Option<Wiring>,
    is_demonstrating: bool,
    pressed: Option<&'static str>,
    on_action: EventHandler<BuilderAction>,
    on_open: EventHandler<(&'static str, bool)>,
    on_remove: EventHandler<&'static str>,
) -> Element {
    let view = use_pan_zoom();
    let mut moving_id = use_signal(|| None::<&'static str>);
    let mut is_pointer_wiring = use_signal(|| false);
    let mut live = use_signal(|| None::<String>);
    let mut wired = use_hook(|| CopyValue::new(None::<Wired>));
    let mut lifted = use_hook(|| CopyValue::new(None::<Lifted>));
    let mut pinned_for = use_hook(|| CopyValue::new(None::<(Option<Rect>, Graph)>));
    let mut settled_for = use_hook(|| CopyValue::new(None::<(bool, Orientation, f64)>));
    let is_ready = view.is_measured() && is_laid_out;
    let current_moving_id = moving_id();
    let is_moving = current_moving_id.is_some();
    let is_holding = is_demonstrating || is_pointer_wiring();
    let held = held_wiring_of(is_holding, wiring);
    let is_demo = !is_pointer_wiring();
    let demo_wiring = held_wiring_of(is_demo, held);
    let demo_path = demo_path_of(demo_wiring, &layout, orientation);
    let is_pinned = is_inspector_open && !is_moving;
    let pinned_id = held_id_of(is_pinned, selected_id);
    let pinned_rect = rect_of(&layout, pinned_id);
    let bounds = layout.bounds;
    let frame_selector = format!("[aria-describedby={hint_id:?}]");
    let report_layout = layout.clone();
    let report_graph = graph.clone();
    let key_graph = graph.clone();
    let key_frame = frame_selector.clone();

    let take = use_callback(move |report: Report| {
        let (kind, key, x, y) = report;
        let is_views = view.take_report(&kind, x);
        if is_views {
            return;
        }
        if kind == WIRE_STARTED {
            let Some(started) = wired_of(&report_graph, &key) else {
                return;
            };
            is_pointer_wiring.set(true);
            on_action.call(BuilderAction::WireStarted {
                from: started.from,
                output: started.output,
            });
            wired.set(Some(started));
        }
        let is_wire_moving = kind == WIRE_MOVED;
        let is_wire_held = kind == WIRE_STARTED || is_wire_moving;
        if is_wire_held {
            let Some(active) = *wired.peek() else {
                return;
            };
            let point = Point { x, y };
            let drawn = live_of(&report_layout, &report_graph, orientation, active, point);
            let Some((path, aim)) = drawn else {
                return;
            };
            live.set(Some(path));
            if aim == active.aim {
                return;
            }
            wired.set(Some(Wired { aim, ..active }));
            on_action.call(BuilderAction::WireAimed { to: aim });
            return;
        }
        let is_wire_end = kind == WIRE_DROPPED || kind == WIRE_CANCELLED;
        if is_wire_end {
            wired.set(None);
            live.set(None);
            is_pointer_wiring.set(false);
            on_action.call(wire_end_of(&kind));
            return;
        }
        if kind == LIFTED {
            let Some(started) = lifted_of(&report_graph, &key) else {
                return;
            };
            lifted.set(Some(started));
            moving_id.set(Some(started.id));
            return;
        }
        if kind == STEP_MOVED {
            let Some(active) = *lifted.peek() else {
                return;
            };
            let cell = dragged_cell_of(orientation, active.origin, x, y);
            if cell == active.cell {
                return;
            }
            lifted.set(Some(Lifted { cell, ..active }));
            on_action.call(BuilderAction::Moved {
                id: active.id,
                cell,
            });
            return;
        }
        if kind == PUT {
            lifted.set(None);
            moving_id.set(None);
            return;
        }
        if kind != OPEN {
            return;
        }
        let Some(step) = step_of(&report_graph.steps, Some(key.as_str())) else {
            return;
        };
        let is_from_keyboard = x > 0.0;
        on_open.call((step.id, is_from_keyboard));
    });

    // Escape reaches the script, which lets a held wire go.
    let step_keys = use_callback(move |(event, id): (KeyboardEvent, &'static str)| {
        let key = event.key();
        let is_removal = key == Key::Delete || key == Key::Backspace;
        if is_removal {
            event.prevent_default();
            on_remove.call(id);
            return;
        }
        let Some(step) = step_of(&key_graph.steps, Some(id)) else {
            return;
        };
        let key_name = key.to_string();
        if event.modifiers().alt() {
            let origin = Cell {
                level: step.level,
                lane: step.lane,
            };
            let Some(cell) = nudged_cell_of(orientation, origin, &key_name) else {
                return;
            };
            event.prevent_default();
            on_action.call(BuilderAction::Moved { id, cell });
            return;
        }
        let Some(step_move) = move_of_key(orientation, &key_name) else {
            return;
        };
        event.prevent_default();
        let Some(next_id) = neighbour_of(&key_graph, id, step_move) else {
            return;
        };
        on_action.call(BuilderAction::Selected { id: Some(next_id) });
        focus_step(&key_frame, next_id);
    });

    // Effects run after mount, and never on the server. The script starts first, so the commands
    // of the effects below reach it.
    use_effect(move || {
        let source = canvas_script_of(&frame_selector);
        let running = view.start(&source);
        spawn(follow_reports(running, take));
    });
    // React sets the scene each time the layout or the sheet changes, pins the selected step each
    // time the steps or the wires change, and settles once the frame is ready and each time the
    // flow turns or the sheet moves, in that order. One effect does the three in that order, and
    // remembers what it last pinned and settled for.
    use_effect(use_reactive(
        (
            &bounds,
            &covered,
            &is_ready,
            &orientation,
            &pinned_rect,
            &graph,
        ),
        move |(bounds, covered, is_ready, orientation, pinned_rect, flow)| {
            view.set_scene(bounds, covered);
            let pinned = Some((pinned_rect, flow));
            let is_same_pin = *pinned_for.peek() == pinned;
            pinned_for.set(pinned);
            if !is_same_pin {
                view.pin(pinned_rect);
            }
            let settled = Some((is_ready, orientation, covered));
            let is_settled = *settled_for.peek() == settled;
            settled_for.set(settled);
            if is_settled {
                return;
            }
            if is_ready {
                view.settle();
            }
        },
    ));
    use_effect(use_reactive(
        (&is_moving, &orientation),
        move |(is_moving, orientation)| {
            let cell = grid_of(orientation);
            view.follow_grid(is_moving, cell);
        },
    ));

    let grid_class = cn(&[GRID_LINES, grid_tone_of(is_moving)]);
    let hidden = hidden_of(is_ready);
    let plane_class = cn(&[PLANE, hidden]);
    let cards = graph.steps.iter().filter_map(|step| {
        let id = step.id;
        let place = layout.place_of(id)?;
        let rect = place.rect;
        let is_selected = selected_id == Some(id);
        let is_open = is_selected && is_inspector_open;
        let is_lifted = current_moving_id == Some(id);
        let card = rsx! {
            StepCard {
                key: "{id}",
                step: step.clone(),
                place: place.clone(),
                graph: graph.clone(),
                problems: problems_of_step(&problems, id),
                aim: aim_of(held, &graph, id),
                is_selected,
                is_open,
                is_lifted,
                held_output: held_output_of(id, held, pressed),
                inspector_id: inspector_id.clone(),
                // A step that takes the focus from the keyboard is brought into view. A pressed
                // one is already under the pointer, which the script knows.
                on_reveal: move |_: ()| view.reveal(rect),
                on_keys: move |event: KeyboardEvent| step_keys.call((event, id)),
                on_action,
                on_remove,
            }
        };
        Some(card)
    });

    rsx! {
        div {
            role: "group",
            "aria-label": label,
            "aria-describedby": hint_id,
            "data-canvas-frame": "true",
            tabindex: "-1",
            class: FRAME,
            div { "aria-hidden": "true", class: grid_class }
            div { class: plane_class,
                WireLayer { layout: layout.clone(), selected_id }
                {cards}
                HeldLayer { demo_path, live }
            }
        }
        ZoomControl { view, subject }
    }
}

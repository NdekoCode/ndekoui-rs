use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::svg::Path;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Event, FocusOptions, HtmlElement, Node};
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::{Timer, start_timeout};

use super::data::{OUTPUT_IDS, OutputId, Step, output_of};
use super::graph::{Graph, Problem, can_connect, neighbour_of, problems_of_step, step_of};
use super::layout::{
    CanvasLayout, Cell, Orientation, Point, Rect, StepPlace, dragged_cell_of, grid_of, move_of_key,
    nudged_cell_of, step_at, wire_path_of,
};
use super::session::{BuilderAction, Wiring};
use super::step_card::{Aim, StepCard};
use super::use_pan_zoom::{CanvasView, use_pan_zoom};
use super::wires::{HeldLayer, WireLayer};
use super::zoom_control::ZoomControl;

/// A press that has not yet chosen between a click, a move and a pan.
#[derive(Clone, Copy)]
struct Press {
    pointer_id: i32,
    step_id: &'static str,
    origin: Cell,
    start_x: f64,
    start_y: f64,
    is_touch: bool,
}

/// A step a pointer moves along the grid, and the cell it is on.
#[derive(Clone, Copy)]
struct Moving {
    pointer_id: i32,
    step_id: &'static str,
    origin: Cell,
    start_x: f64,
    start_y: f64,
    cell: Cell,
}

/// A wire held out of a port by a pointer, and the step it would land on.
#[derive(Clone, Copy)]
struct Wired {
    pointer_id: i32,
    from: &'static str,
    output: OutputId,
    aim: Option<&'static str>,
}

/// What the pointers on the canvas are doing.
#[derive(Clone, Copy)]
enum Gesture {
    Pan,
    Press(Press),
    Move(Moving),
    Wire(Wired),
}

const MOUSE_SLOP: f64 = 4.0;

const TOUCH_SLOP: f64 = 8.0;

/// A finger held still this long on a step lifts it. A finger that moves first pans the canvas.
const HOLD_MS: u64 = 220;

/// A wire lands on a step from this far around its card.
const AIM_REACH: f64 = 14.0;

const FRAME: &str = "absolute inset-0 cursor-grab overflow-hidden rounded-xl outline-none select-none active:cursor-grabbing group-focus-within/canvas:touch-none";

const GRID_LINES: &str = "pointer-events-none absolute inset-0 transition-opacity duration-200 [--line:color-mix(in_oklab,var(--foreground)_8%,transparent)] bg-[linear-gradient(to_right,var(--line)_1px,transparent_1px),linear-gradient(to_bottom,var(--line)_1px,transparent_1px)]";

const PLANE: &str = "absolute top-0 left-0 origin-top-left";

const MAIN_BUTTON: i16 = 0;

fn slop_of(is_touch: bool) -> f64 {
    if is_touch {
        return TOUCH_SLOP;
    }
    MOUSE_SLOP
}

fn grid_tone_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "opacity-100";
    }
    "opacity-0"
}

fn hidden_of(is_ready: bool) -> &'static str {
    if is_ready {
        return "";
    }
    "invisible"
}

/// A held wire only lives while something holds it: a pointer, or the demonstration.
fn held_wiring_of(is_held: bool, wiring: Option<Wiring>) -> Option<Wiring> {
    if is_held {
        return wiring;
    }
    None
}

fn aim_of(held: Option<Wiring>, graph: &Graph, step_id: &'static str) -> Aim {
    let Some(held) = held else {
        return Aim::Idle;
    };
    if held.from == step_id {
        return Aim::Source;
    }
    if held.to == Some(step_id) {
        return Aim::Aimed;
    }
    if can_connect(graph, held.from, step_id) {
        return Aim::Open;
    }
    Aim::Closed
}

fn is_port_press(pressed: Option<&'static str>, step_id: &str, output: OutputId) -> bool {
    let press = format!("port-{step_id}-{}", output.key());
    pressed == Some(press.as_str())
}

/// The output a wire leaves: the one being held, or the one the demonstration is pressing.
fn held_output_of(
    step_id: &'static str,
    held: Option<Wiring>,
    pressed: Option<&'static str>,
) -> Option<OutputId> {
    let held_here = held.filter(|held| held.from == step_id);
    if let Some(held) = held_here {
        return Some(held.output);
    }
    let mut outputs = OUTPUT_IDS.into_iter();
    outputs.find(|candidate| is_port_press(pressed, step_id, *candidate))
}

fn output_point_of(layout: &CanvasLayout, id: &str, output: OutputId) -> Option<Point> {
    let place = layout.place_of(id)?;
    place.output_of(output)
}

/// The demonstration has no pointer, so its wire is drawn from its port to the step it aims at.
fn demo_path_of(
    held: Option<Wiring>,
    layout: &CanvasLayout,
    orientation: Orientation,
) -> Option<String> {
    let held = held?;
    let to = held.to?;
    let from = output_point_of(layout, held.from, held.output)?;
    let target = layout.place_of(to)?;
    let end = target.input?;
    let path = wire_path_of(from, end, orientation);
    Some(path)
}

fn owned_step_of(graph: &Graph, id: Option<&str>) -> Option<Step> {
    let step = step_of(&graph.steps, id)?;
    Some(step.clone())
}

fn owned_place_of(layout: &CanvasLayout, id: &str) -> Option<StepPlace> {
    let place = layout.place_of(id)?;
    Some(place.clone())
}

fn rect_of(layout: &CanvasLayout, id: Option<&str>) -> Option<Rect> {
    let place = layout.place_of(id?)?;
    Some(place.rect)
}

fn input_of(layout: &CanvasLayout, id: Option<&str>) -> Option<Point> {
    let place = layout.place_of(id?)?;
    place.input
}

fn held_id_of(is_held: bool, id: Option<&'static str>) -> Option<&'static str> {
    if is_held {
        return id;
    }
    None
}

/// What a card keeps while its step goes: the one it found, else the last, else the first.
fn kept_of<T: Clone>(found: Option<T>, last: Option<&T>, first: &T) -> T {
    if let Some(found) = found {
        return found;
    }
    let kept = last.unwrap_or(first);
    kept.clone()
}

fn pointer_id_of(gesture: Gesture) -> Option<i32> {
    match gesture {
        Gesture::Pan => None,
        Gesture::Press(press) => Some(press.pointer_id),
        Gesture::Move(moving) => Some(moving.pointer_id),
        Gesture::Wire(wired) => Some(wired.pointer_id),
    }
}

fn touch_press_of(gesture: Gesture) -> Option<Press> {
    let Gesture::Press(press) = gesture else {
        return None;
    };
    if !press.is_touch {
        return None;
    }
    Some(press)
}

fn is_removal_key(key: &str) -> bool {
    let is_delete = key == "Delete";
    let is_backspace = key == "Backspace";
    is_delete || is_backspace
}

fn client_point_of(event: &ev::PointerEvent) -> Point {
    Point {
        x: f64::from(event.client_x()),
        y: f64::from(event.client_y()),
    }
}

/// The element that listens: the frame.
fn listener_of(event: &Event) -> Option<Element> {
    let target = event.current_target()?;
    target.dyn_into::<Element>().ok()
}

fn capture_pointer(event: &Event, pointer_id: i32) {
    let Some(frame) = listener_of(event) else {
        return;
    };
    let _ = frame.set_pointer_capture(pointer_id);
}

fn target_of(event: &Event) -> Option<Element> {
    let target = event.target()?;
    target.dyn_into::<Element>().ok()
}

fn closest_of(target: &Element, selector: &str) -> Option<Element> {
    let found = target.closest(selector).ok();
    found.flatten()
}

fn attribute_of(element: Option<Element>, name: &str) -> Option<String> {
    let element = element?;
    element.get_attribute(name)
}

fn holds_focus(frame: &HtmlElement) -> bool {
    let Some(active) = document().active_element() else {
        return false;
    };
    let node: &Node = &active;
    frame.contains(Some(node))
}

/// The canvas owns the wheel and the touch gestures while it holds the focus. Some browsers do not
/// give the focus to a pressed button, so the frame takes it first.
fn engage(frame: &HtmlElement) {
    if holds_focus(frame) {
        return;
    }
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = frame.focus_with_options(&options);
}

fn focus_step(frame: NodeRef<Div>, id: &str) {
    let Some(frame) = frame.get_untracked() else {
        return;
    };
    let selector = format!("[data-step-button=\"{id}\"]");
    let Ok(Some(button)) = frame.query_selector(&selector) else {
        return;
    };
    let Ok(button) = button.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = button.focus();
}

fn sync_grid(grid: NodeRef<Div>, view: CanvasView, cell: Point) {
    let Some(element) = grid.get_untracked() else {
        return;
    };
    let zoom = view.zoom();
    let origin = view.origin();
    let size = format!("{}px {}px", cell.x * zoom, cell.y * zoom);
    let position = format!("{}px {}px", origin.x, origin.y);
    let style = HtmlElement::style(&element);
    let _ = style.set_property("background-size", &size);
    let _ = style.set_property("background-position", &position);
}

/// The canvas of the workflow: its wires, its steps and the zoom. A pointer pans the view, moves a
/// step along the grid, or draws a wire out of a port; the keys follow the connections and move
/// or remove a step. `is_laid_out` stays false until the builder knows how wide it is, and so
/// which way the flow reads; `subject` is what Fit brings into view, for its accessible name;
/// `covered` is the share of the frame a sheet covers from the bottom.
#[component]
pub fn Canvas(
    #[prop(into)] is_laid_out: Signal<bool>,
    label: String,
    subject: &'static str,
    hint_id: String,
    inspector_id: String,
    #[prop(into)] graph: Signal<Graph>,
    #[prop(into)] problems: Signal<Vec<Problem>>,
    #[prop(into)] layout: Signal<CanvasLayout>,
    #[prop(into)] orientation: Signal<Orientation>,
    #[prop(into)] selected_id: Signal<Option<&'static str>>,
    #[prop(into)] is_inspector_open: Signal<bool>,
    #[prop(into)] covered: Signal<f64>,
    #[prop(into)] wiring: Signal<Option<Wiring>>,
    #[prop(into)] is_demonstrating: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<BuilderAction>,
    on_open: Callback<(&'static str, bool)>,
    on_remove: Callback<&'static str>,
) -> impl IntoView {
    let pan_zoom = use_pan_zoom();
    let view = pan_zoom.view;
    let frame = pan_zoom.frame;
    let is_measured = pan_zoom.is_measured;
    let is_ready = Signal::derive(move || is_measured.get() && is_laid_out.get());
    let moving_id = RwSignal::new(None::<&'static str>);
    let is_pointer_wiring = RwSignal::new(false);
    let gesture = StoredValue::new(None::<Gesture>);
    let hold = StoredValue::new(None::<Timer>);
    let did_drag = StoredValue::new(false);
    let live = NodeRef::<Path>::new();
    let grid = NodeRef::<Div>::new();
    let inspector_id = StoredValue::new(inspector_id);
    let is_moving = Memo::new(move |_| moving_id.get().is_some());
    let held = Memo::new(move |_| {
        let is_holding = is_demonstrating.get() || is_pointer_wiring.get();
        held_wiring_of(is_holding, wiring.get())
    });
    let demo_wiring = Memo::new(move |_| {
        let is_demo = !is_pointer_wiring.get();
        held_wiring_of(is_demo, held.get())
    });
    let demo_path = Memo::new(move |_| {
        let demo = demo_wiring.get();
        let current = orientation.get();
        layout.with(|layout| demo_path_of(demo, layout, current))
    });
    let pinned_rect = Memo::new(move |_| {
        let is_pinned = is_inspector_open.get() && !is_moving.get();
        let pinned_id = held_id_of(is_pinned, selected_id.get());
        layout.with(|layout| rect_of(layout, pinned_id))
    });
    let bounds = Memo::new(move |_| layout.with(|layout| layout.bounds));

    Effect::new(move |_| view.set_scene(bounds.get(), covered.get()));
    // React pins again each time the layout is worked out anew.
    Effect::new(move |_| {
        layout.track();
        view.pin(pinned_rect.get());
    });
    // The scene goes first, so a settle never reads the share of an old sheet.
    Effect::new(move |_| {
        orientation.track();
        let share = covered.get();
        if !is_ready.get() {
            return;
        }
        view.set_scene(bounds.get_untracked(), share);
        view.settle();
    });
    on_cleanup(move || {
        let Some(Some(timer)) = hold.try_get_value() else {
            return;
        };
        timer.clear();
    });
    Effect::new(move |_| {
        if !is_moving.get() {
            return;
        }
        let cell = grid_of(orientation.get());
        view.subscribe();
        sync_grid(grid, view, cell);
    });

    let clear_hold = move || {
        let Some(timer) = hold.get_value() else {
            return;
        };
        timer.clear();
    };
    let aim_at = move |point: Point, from: &'static str| {
        let id = layout.with_untracked(|layout| step_at(layout, point, AIM_REACH))?;
        let can_land = graph.with_untracked(|graph| can_connect(graph, from, id));
        if !can_land {
            return None;
        }
        Some(id)
    };
    // The wire ends on the pointer, or on the port of the step it would land on.
    let draw_live = move |active: Wired, point: Point| {
        let start =
            layout.with_untracked(|layout| output_point_of(layout, active.from, active.output));
        let Some(start) = start else {
            return;
        };
        let aim = aim_at(point, active.from);
        let input = layout.with_untracked(|layout| input_of(layout, aim));
        let end = input.unwrap_or(point);
        let path = wire_path_of(start, end, orientation.get_untracked());
        if let Some(element) = live.get_untracked() {
            let _ = element.set_attribute("d", &path);
        }
        if aim == active.aim {
            return;
        }
        let aimed = Wired { aim, ..active };
        gesture.set_value(Some(Gesture::Wire(aimed)));
        on_action.run(BuilderAction::WireAimed { to: aim });
    };
    let clear_live = move || {
        if let Some(element) = live.get_untracked() {
            let _ = element.remove_attribute("d");
        }
    };
    let start_wire = move |event: &ev::PointerEvent, from: &'static str, output: OutputId| {
        let pointer_id = event.pointer_id();
        capture_pointer(event, pointer_id);
        let active = Wired {
            pointer_id,
            from,
            output,
            aim: None,
        };
        gesture.set_value(Some(Gesture::Wire(active)));
        is_pointer_wiring.set(true);
        on_action.run(BuilderAction::WireStarted { from, output });
        let client = client_point_of(event);
        draw_live(active, view.to_plane(client));
    };
    let lift = move |press: Press| {
        clear_hold();
        if let Some(element) = frame.get_untracked() {
            let _ = element.set_pointer_capture(press.pointer_id);
        }
        let moving = Moving {
            pointer_id: press.pointer_id,
            step_id: press.step_id,
            origin: press.origin,
            start_x: press.start_x,
            start_y: press.start_y,
            cell: press.origin,
        };
        gesture.set_value(Some(Gesture::Move(moving)));
        did_drag.set_value(true);
        moving_id.set(Some(press.step_id));
    };
    let lift_if_still_pressed = move |pointer_id: i32| {
        let Some(Some(Gesture::Press(press))) = gesture.try_get_value() else {
            return;
        };
        if press.pointer_id == pointer_id {
            lift(press);
        }
    };
    let start_press = move |event: &ev::PointerEvent, step: &Step| {
        let is_touch = event.pointer_type() == "touch";
        let pointer_id = event.pointer_id();
        let client = client_point_of(event);
        let press = Press {
            pointer_id,
            step_id: step.id,
            origin: Cell {
                level: step.level,
                lane: step.lane,
            },
            start_x: client.x,
            start_y: client.y,
            is_touch,
        };
        gesture.set_value(Some(Gesture::Press(press)));
        if is_touch {
            let timer = start_timeout(move || lift_if_still_pressed(pointer_id), HOLD_MS);
            hold.set_value(Some(timer));
        }
    };
    let start_pan = move |event: &ev::PointerEvent| {
        clear_hold();
        let pointer_id = event.pointer_id();
        capture_pointer(event, pointer_id);
        gesture.set_value(Some(Gesture::Pan));
        view.grab(pointer_id, client_point_of(event));
    };
    // A second finger turns a pan into a pinch, even when the first one came down on a step.
    let join_gesture = move |event: &ev::PointerEvent, active: Gesture| {
        if let Some(press) = touch_press_of(active) {
            let start = Point {
                x: press.start_x,
                y: press.start_y,
            };
            view.grab(press.pointer_id, start);
            capture_pointer(event, press.pointer_id);
            start_pan(event);
            return;
        }
        if matches!(active, Gesture::Pan) {
            start_pan(event);
        }
    };
    let start_gesture = move |event: ev::PointerEvent| {
        let Some(frame_element) = frame.get_untracked() else {
            return;
        };
        let Some(target) = target_of(&event) else {
            return;
        };
        let target_node: &Node = &target;
        let is_main_button = event.button() == MAIN_BUTTON;
        let is_on_canvas = frame_element.contains(Some(target_node));
        if !is_main_button || !is_on_canvas {
            return;
        }
        let control = closest_of(&target, "[data-canvas-control]");
        if control.is_some() {
            return;
        }
        engage(&frame_element);
        if let Some(active) = gesture.get_value() {
            join_gesture(&event, active);
            return;
        }
        did_drag.set_value(false);
        let card = closest_of(&target, "[data-step]");
        let card_id = attribute_of(card, "data-step");
        let step = graph.with_untracked(|graph| owned_step_of(graph, card_id.as_deref()));
        let port = closest_of(&target, "[data-port]");
        let port_key = attribute_of(port, "data-port");
        let output = port_key.as_deref().and_then(output_of);
        let Some(step) = step else {
            start_pan(&event);
            return;
        };
        if let Some(output) = output {
            start_wire(&event, step.id, output);
            return;
        }
        start_press(&event, &step);
    };
    let move_press = move |event: &ev::PointerEvent, press: Press| {
        let client = client_point_of(event);
        let dx = client.x - press.start_x;
        let dy = client.y - press.start_y;
        let distance = dx.hypot(dy);
        if distance < slop_of(press.is_touch) {
            return;
        }
        if press.is_touch {
            start_pan(event);
            return;
        }
        lift(press);
    };
    let move_step = move |event: &ev::PointerEvent, moving: Moving| {
        let zoom = view.zoom();
        let client = client_point_of(event);
        let dx = (client.x - moving.start_x) / zoom;
        let dy = (client.y - moving.start_y) / zoom;
        let cell = dragged_cell_of(orientation.get_untracked(), moving.origin, dx, dy);
        if cell == moving.cell {
            return;
        }
        let moved = Moving { cell, ..moving };
        gesture.set_value(Some(Gesture::Move(moved)));
        on_action.run(BuilderAction::Moved {
            id: moving.step_id,
            cell,
        });
    };
    let move_gesture = move |event: ev::PointerEvent| {
        let Some(active) = gesture.get_value() else {
            return;
        };
        let Some(pointer_id) = pointer_id_of(active) else {
            view.drag(event.pointer_id(), client_point_of(&event));
            return;
        };
        if event.pointer_id() != pointer_id {
            return;
        }
        match active {
            Gesture::Wire(wired) => {
                let client = client_point_of(&event);
                draw_live(wired, view.to_plane(client));
            }
            Gesture::Press(press) => move_press(&event, press),
            Gesture::Move(moving) => move_step(&event, moving),
            Gesture::Pan => {}
        }
    };
    let end_wire = move |action: BuilderAction| {
        clear_live();
        is_pointer_wiring.set(false);
        on_action.run(action);
    };
    let finish_gesture = move |event: &ev::PointerEvent, wire_action: BuilderAction| {
        let Some(active) = gesture.get_value() else {
            return;
        };
        let Some(pointer_id) = pointer_id_of(active) else {
            view.release(event.pointer_id());
            if !view.is_held() {
                gesture.set_value(None);
            }
            return;
        };
        if event.pointer_id() != pointer_id {
            return;
        }
        clear_hold();
        gesture.set_value(None);
        let is_wire = matches!(active, Gesture::Wire(_));
        if is_wire {
            end_wire(wire_action);
            return;
        }
        let is_move = matches!(active, Gesture::Move(_));
        if is_move {
            moving_id.set(None);
        }
    };
    let end_gesture =
        move |event: ev::PointerEvent| finish_gesture(&event, BuilderAction::WireDropped);
    let cancel_gesture =
        move |event: ev::PointerEvent| finish_gesture(&event, BuilderAction::WireCancelled);
    let cancel_wire = move || {
        let Some(Gesture::Wire(wired)) = gesture.get_value() else {
            return;
        };
        if let Some(element) = frame.get_untracked() {
            let has_capture = element.has_pointer_capture(wired.pointer_id);
            if has_capture {
                let _ = element.release_pointer_capture(wired.pointer_id);
            }
        }
        gesture.set_value(None);
        end_wire(BuilderAction::WireCancelled);
    };
    let handle_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            cancel_wire();
            return;
        }
        let Some(target) = target_of(&event) else {
            return;
        };
        let button = closest_of(&target, "[data-step-button]");
        let button_id = attribute_of(button, "data-step-button");
        let step = graph.with_untracked(|graph| owned_step_of(graph, button_id.as_deref()));
        let Some(step) = step else {
            return;
        };
        if is_removal_key(&key) {
            event.prevent_default();
            on_remove.run(step.id);
            return;
        }
        let current = orientation.get_untracked();
        if event.alt_key() {
            let origin = Cell {
                level: step.level,
                lane: step.lane,
            };
            let Some(cell) = nudged_cell_of(current, origin, &key) else {
                return;
            };
            event.prevent_default();
            on_action.run(BuilderAction::Moved { id: step.id, cell });
            return;
        }
        let Some(step_move) = move_of_key(current, &key) else {
            return;
        };
        event.prevent_default();
        let next_id = graph.with_untracked(|graph| neighbour_of(graph, step.id, step_move));
        let Some(next_id) = next_id else {
            return;
        };
        on_action.run(BuilderAction::Selected { id: Some(next_id) });
        focus_step(frame, next_id);
    };
    // The click that ends a move belongs to the move. A click made with a key never does.
    let open_step = Callback::new(move |(id, is_from_keyboard): (&'static str, bool)| {
        let ends_move = did_drag.get_value() && !is_from_keyboard;
        did_drag.set_value(false);
        if ends_move {
            return;
        }
        on_open.run((id, is_from_keyboard));
    });
    // A step that takes the focus from the keyboard is brought into view. A pressed one is
    // already under the pointer.
    let reveal_step = Callback::new(move |id: &'static str| {
        let rect = layout.with_untracked(|layout| rect_of(layout, Some(id)));
        let is_pointer_down = gesture.with_value(Option::is_some);
        let Some(rect) = rect else {
            return;
        };
        if is_pointer_down {
            return;
        }
        view.reveal(rect);
    });

    let grid_class = move || cn(&[GRID_LINES, grid_tone_of(is_moving.get())]);
    let plane_class = move || cn(&[PLANE, hidden_of(is_ready.get())]);
    let steps = move || graph.with(|graph| graph.steps.clone());
    let card_of = move |first: Step| {
        let id = first.id;
        let first_place = layout.with_untracked(|layout| owned_place_of(layout, id))?;
        let step = Memo::new(move |last: Option<&Step>| {
            let found = graph.with(|graph| owned_step_of(graph, Some(id)));
            kept_of(found, last, &first)
        });
        let place = Memo::new(move |last: Option<&StepPlace>| {
            let found = layout.with(|layout| owned_place_of(layout, id));
            kept_of(found, last, &first_place)
        });
        let own_problems =
            Memo::new(move |_| problems.with(|problems| problems_of_step(problems, id)));
        let aim = Memo::new(move |_| {
            let current = held.get();
            graph.with(|graph| aim_of(current, graph, id))
        });
        let is_selected = Memo::new(move |_| selected_id.get() == Some(id));
        let is_open = Memo::new(move |_| is_selected.get() && is_inspector_open.get());
        let is_lifted = Memo::new(move |_| moving_id.get() == Some(id));
        let held_output = Memo::new(move |_| held_output_of(id, held.get(), pressed.get()));
        let card = view! {
            <StepCard
                step=step
                place=place
                graph=graph
                problems=own_problems
                aim=aim
                is_selected=is_selected
                is_open=is_open
                is_lifted=is_lifted
                held_output=held_output
                inspector_id=inspector_id.get_value()
                on_open=open_step
                on_reveal=reveal_step
                on_action=on_action
                on_remove=on_remove
            />
        };
        Some(card)
    };

    view! {
        <div
            node_ref=frame
            role="group"
            aria-label=label
            aria-describedby=hint_id
            data-canvas-frame="true"
            tabindex="-1"
            on:pointerdown=start_gesture
            on:pointermove=move_gesture
            on:pointerup=end_gesture
            on:pointercancel=cancel_gesture
            on:lostpointercapture=cancel_gesture
            on:keydown=handle_keys
            class=FRAME
        >
            <div node_ref=grid aria-hidden="true" class=grid_class></div>
            <div node_ref=pan_zoom.plane class=plane_class>
                <WireLayer layout=layout selected_id=selected_id />
                <For each=steps key=|step| step.id let:step>
                    {card_of(step)}
                </For>
                <HeldLayer demo_path=demo_path live=live />
            </div>
        </div>
        <ZoomControl view=view subject=subject />
    }
}

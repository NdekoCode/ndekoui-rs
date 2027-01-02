use gpui::{Bounds, KeyDownEvent, Role, ScrollEvent as WheelEvent, canvas, fill, point, size};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::motion::{Transition, use_moving_value};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::FADE;

use super::data::{OUTPUT_IDS, OutputId};
use super::graph::{Graph, Problem, can_connect, neighbour_of, problems_of_step, step_of};
use super::layout::{
    CanvasLayout, Cell, Hold, Orientation, Point, Rect, dragged_cell_of, grid_of, hold_at,
    move_of_key, nudged_cell_of, step_at, wire_bend_of,
};
use super::session::{BuilderAction, Wiring};
use super::step_card::{Aim, StepCard};
use super::use_pan_zoom::{View, is_zoom_wheel, use_pan_zoom, use_shown_view};
use super::wires::{demo_wire, live_wire, wire_layer};
use super::zoom_control::ZoomControl;

const GRID_FADE: Transition = FADE;

/// What the pointer does since it was pressed on the canvas. Places are from the corner of the
/// frame.
#[derive(Clone, Copy)]
enum Gesture {
    Pan {
        last: Point,
    },
    Press {
        id: &'static str,
        start: Point,
    },
    Move {
        id: &'static str,
        start: Point,
        origin: Cell,
        cell: Cell,
    },
    Wire {
        from: &'static str,
        output: OutputId,
        aim: Option<&'static str>,
    },
}

/// How far the pointer goes before a press on a step lifts it.
const LIFT_AFTER: f64 = 4.0;

const AIM_REACH: f64 = 14.0;

fn frame_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .cursor_grab()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .select_none()
        .active(|look| look.cursor_grabbing())
}

fn plane_look() -> Look {
    Look::new().absolute().top_0().left_0().origin(0.0, 0.0)
}

fn point_of(event: &PointerEvent) -> Point {
    let place = event.element_coordinates();
    Point {
        x: place.x,
        y: place.y,
    }
}

/// The lines a lifted step falls on.
fn grid_lines(view: View, cell: Point, shown: f64) -> impl IntoElement {
    let color = theme().foreground.opacity(0.08 * shown as f32);
    let across = cell.x * view.zoom;
    let down = cell.y * view.zoom;
    let line = px(1.0);
    let painted = canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let width = f64::from(bounds.size.width);
            let height = f64::from(bounds.size.height);
            let mut x = view.x.rem_euclid(across);
            while x < width {
                let origin = bounds.origin + point(px(x as f32), px(0.0));
                let area = Bounds::new(origin, size(line, bounds.size.height));
                window.paint_quad(fill(area, color));
                x += across;
            }
            let mut y = view.y.rem_euclid(down);
            while y < height {
                let origin = bounds.origin + point(px(0.0), px(y as f32));
                let area = Bounds::new(origin, size(bounds.size.width, line));
                window.paint_quad(fill(area, color));
                y += down;
            }
        },
    );
    painted.absolute().inset_0().size_full()
}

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

fn held_output_of(id: &str, held: Option<Wiring>, pressed: Option<&str>) -> Option<OutputId> {
    let is_from_here = held.is_some_and(|wiring| wiring.from == id);
    if is_from_here {
        return held.map(|wiring| wiring.output);
    }
    let pressed = pressed?;
    let mut outputs = OUTPUT_IDS.into_iter();
    outputs.find(|output| is_pressed_port(pressed, id, *output))
}

type Bend = [Point; 4];

fn demo_bend_of(
    held: Option<Wiring>,
    layout: &CanvasLayout,
    orientation: Orientation,
) -> Option<Bend> {
    let held = held?;
    let to = held.to?;
    let source = layout.place_of(held.from)?;
    let from = source.output_of(held.output)?;
    let target = layout.place_of(to)?;
    let end = target.input?;
    Some(wire_bend_of(from, end, orientation))
}

/// The wire from a port to the pointer, or to the input of the step it aims at.
fn live_bend_of(
    layout: &CanvasLayout,
    orientation: Orientation,
    port: (&str, OutputId),
    aim: Option<&str>,
    pointer: Point,
) -> Option<Bend> {
    let (from_id, output) = port;
    let source = layout.place_of(from_id)?;
    let from = source.output_of(output)?;
    let end = input_of(layout, aim).unwrap_or(pointer);
    Some(wire_bend_of(from, end, orientation))
}

fn step_selector_of(id: &str) -> String {
    format!("[data-step-button=\"{id}\"]")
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

fn aim_at(layout: &CanvasLayout, graph: &Graph, point: Point, from: &str) -> Option<&'static str> {
    let id = step_at(layout, point, AIM_REACH)?;
    if !can_connect(graph, from, id) {
        return None;
    }
    Some(id)
}

fn hidden_of(is_ready: bool) -> Look {
    if is_ready {
        return Look::new();
    }
    Look::new().invisible()
}

pub struct Canvas {
    key: Key,
    is_laid_out: bool,
    label: String,
    subject: &'static str,
    hint_id: String,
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
}

roots!(Canvas);

#[allow(dead_code)]
impl Canvas {
    #[track_caller]
    pub fn new(
        graph: Graph,
        problems: Vec<Problem>,
        layout: CanvasLayout,
        orientation: Orientation,
    ) -> Self {
        Self {
            key: Key::here(),
            is_laid_out: false,
            label: String::new(),
            subject: "",
            hint_id: String::new(),
            graph,
            problems,
            layout,
            orientation,
            selected_id: None,
            is_inspector_open: false,
            covered: 0.0,
            wiring: None,
            is_demonstrating: false,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_open: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn is_laid_out(mut self, is_laid_out: bool) -> Self {
        self.is_laid_out = is_laid_out;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn subject(mut self, subject: &'static str) -> Self {
        self.subject = subject;
        self
    }

    pub fn hint_id(mut self, hint_id: impl Into<String>) -> Self {
        self.hint_id = hint_id.into();
        self
    }

    pub fn selected_id(mut self, selected_id: &'static str) -> Self {
        self.selected_id = Some(selected_id);
        self
    }

    pub fn is_inspector_open(mut self, is_inspector_open: bool) -> Self {
        self.is_inspector_open = is_inspector_open;
        self
    }

    pub fn covered(mut self, covered: f64) -> Self {
        self.covered = covered;
        self
    }

    pub fn wiring(mut self, wiring: Wiring) -> Self {
        self.wiring = Some(wiring);
        self
    }

    pub fn is_demonstrating(mut self, is_demonstrating: bool) -> Self {
        self.is_demonstrating = is_demonstrating;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(BuilderAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_open(mut self, on_open: impl Fn((&'static str, bool)) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(&'static str) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderRoots for Canvas {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            is_laid_out,
            label,
            subject,
            hint_id,
            graph,
            problems,
            layout,
            orientation,
            selected_id,
            is_inspector_open,
            covered,
            wiring,
            is_demonstrating,
            pressed,
            on_action,
            on_open,
            on_remove,
            ..
        } = self;

        let view = use_pan_zoom(window, cx);
        let moving_id = use_signal(window, cx, || None::<&'static str>);
        let is_pointer_wiring = use_signal(window, cx, || false);
        let live = use_signal(window, cx, || None::<Bend>);
        let gesture = use_hook(window, cx, || CopyValue::new(None::<Gesture>));
        let did_drag = use_hook(window, cx, || CopyValue::new(false));
        let pinned_for = use_hook(window, cx, || CopyValue::new(None::<(Option<Rect>, Graph)>));
        let is_ready = view.is_measured() && is_laid_out;
        let current_moving_id = moving_id();
        let is_moving = current_moving_id.is_some();
        let is_holding = is_demonstrating || is_pointer_wiring();
        let held = held_wiring_of(is_holding, wiring);
        let is_demo = !is_pointer_wiring();
        let demo_wiring = held_wiring_of(is_demo, held);
        let demo_bend = demo_bend_of(demo_wiring, &layout, orientation);
        let is_pinned = is_inspector_open && !is_moving;
        let pinned_id = held_id_of(is_pinned, selected_id);
        let pinned_rect = rect_of(&layout, pinned_id);
        let bounds = layout.bounds;
        let frame_id = format!("{hint_id}-frame");
        let key_graph = graph.clone();

        let aim_wire = {
            let layout = layout.clone();
            let graph = graph.clone();
            let on_action = on_action.clone();
            move |from: &'static str, output: OutputId, aim: Option<&'static str>, at: Point| {
                let pointer = view.to_plane(at);
                let next = aim_at(&layout, &graph, pointer, from);
                live.set(live_bend_of(
                    &layout,
                    orientation,
                    (from, output),
                    next,
                    pointer,
                ));
                gesture.set(Some(Gesture::Wire {
                    from,
                    output,
                    aim: next,
                }));
                if next != aim {
                    on_action.call(BuilderAction::WireAimed { to: next });
                }
            }
        };
        let start_gesture = {
            let layout = layout.clone();
            let on_action = on_action.clone();
            let aim_wire = aim_wire.clone();
            move |event: PointerEvent| {
                let at = point_of(&event);
                did_drag.set(false);
                match hold_at(&layout, view.to_plane(at)) {
                    Some(Hold::Port(from, output)) => {
                        did_drag.set(true);
                        is_pointer_wiring.set(true);
                        on_action.call(BuilderAction::WireStarted { from, output });
                        aim_wire(from, output, None, at);
                    }
                    Some(Hold::Step(id)) => gesture.set(Some(Gesture::Press { id, start: at })),
                    None => gesture.set(Some(Gesture::Pan { last: at })),
                }
            }
        };
        let lift = {
            let graph = graph.clone();
            move |id: &'static str, start: Point| {
                let Some(step) = step_of(&graph.steps, Some(id)) else {
                    return;
                };
                let origin = Cell {
                    level: step.level,
                    lane: step.lane,
                };
                did_drag.set(true);
                moving_id.set(Some(id));
                gesture.set(Some(Gesture::Move {
                    id,
                    start,
                    origin,
                    cell: origin,
                }));
            }
        };
        let follow_gesture = {
            let on_action = on_action.clone();
            move |event: PointerEvent| {
                let at = point_of(&event);
                match gesture.get() {
                    None => {}
                    Some(Gesture::Pan { last }) => {
                        view.pan_by(at.x - last.x, at.y - last.y);
                        gesture.set(Some(Gesture::Pan { last: at }));
                    }
                    Some(Gesture::Press { id, start }) => {
                        let distance = (at.x - start.x).hypot(at.y - start.y);
                        if distance >= LIFT_AFTER {
                            lift(id, start);
                        }
                    }
                    Some(Gesture::Move {
                        id,
                        start,
                        origin,
                        cell,
                    }) => {
                        let across = (at.x - start.x) / view.zoom();
                        let down = (at.y - start.y) / view.zoom();
                        let next = dragged_cell_of(orientation, origin, across, down);
                        if next == cell {
                            return;
                        }
                        gesture.set(Some(Gesture::Move {
                            id,
                            start,
                            origin,
                            cell: next,
                        }));
                        on_action.call(BuilderAction::Moved { id, cell: next });
                    }
                    Some(Gesture::Wire { from, output, aim }) => aim_wire(from, output, aim, at),
                }
            }
        };
        let end_wire = {
            let on_action = on_action.clone();
            move |action: BuilderAction| {
                live.set(None);
                is_pointer_wiring.set(false);
                on_action.call(action);
            }
        };
        let end_gesture = {
            let end_wire = end_wire.clone();
            move |_: PointerEvent| {
                let ended = gesture.get();
                gesture.set(None);
                moving_id.set(None);
                if matches!(ended, Some(Gesture::Wire { .. })) {
                    end_wire(BuilderAction::WireDropped);
                }
            }
        };
        let cancel_on_escape = move |event: KeyDownEvent| {
            let is_wiring = matches!(gesture.get(), Some(Gesture::Wire { .. }));
            let is_escape = html::key_of(&event) == WebKey::Escape;
            if is_wiring && is_escape {
                gesture.set(None);
                end_wire(BuilderAction::WireCancelled);
            }
        };
        let take_wheel = {
            let frame_id = frame_id.clone();
            move |event: WheelEvent| {
                let is_engaged = page::has_focus_inside(&frame_id);
                if is_engaged || is_zoom_wheel(&event) {
                    stop_propagation();
                    view.take_wheel(&event);
                }
            }
        };
        // The click that ends a move belongs to the move. One made with a key never does.
        let open_step = move |id: &'static str, is_from_keyboard: bool| {
            let ends_move = did_drag.get() && !is_from_keyboard;
            did_drag.set(false);
            if !ends_move {
                on_open.call((id, is_from_keyboard));
            }
        };

        let step_keys = use_callback(window, cx, {
            let on_action = on_action.clone();
            let on_remove = on_remove.clone();
            let orientation = orientation.clone();
            move |(event, id): (KeyDownEvent, &'static str)| {
                let key = html::key_of(&event);
                let is_removal = key == WebKey::Delete || key == WebKey::Backspace;
                if is_removal {
                    prevent_default();
                    on_remove.call(id);
                    return;
                }
                let Some(step) = step_of(&key_graph.steps, Some(id)) else {
                    return;
                };
                let key_name = key.to_string();
                if event.keystroke.modifiers.alt {
                    let origin = Cell {
                        level: step.level,
                        lane: step.lane,
                    };
                    let Some(cell) = nudged_cell_of(orientation, origin, &key_name) else {
                        return;
                    };
                    prevent_default();
                    on_action.call(BuilderAction::Moved { id, cell });
                    return;
                }
                let Some(step_move) = move_of_key(orientation, &key_name) else {
                    return;
                };
                prevent_default();
                let Some(next_id) = neighbour_of(&key_graph, id, step_move) else {
                    return;
                };
                on_action.call(BuilderAction::Selected { id: Some(next_id) });
                page::focus_on(&step_selector_of(next_id));
            }
        });

        let pinned = (pinned_rect, graph.clone());
        use_reactive_effect(window, cx, (bounds, covered, pinned), {
            move |(bounds, covered, pinned)| {
                view.set_scene(bounds, covered);
                let is_same_pin = pinned_for.peek().as_ref() == Some(&pinned);
                if !is_same_pin {
                    view.pin(pinned.0);
                }
                pinned_for.set(Some(pinned));
            }
        });
        let place = (is_ready, orientation, covered, view.frame_size());
        use_reactive_effect(window, cx, place, move |(is_ready, ..)| {
            if is_ready {
                view.settle();
            }
        });

        let shown_view = use_shown_view(window, cx, view);
        let grid_share = f64::from(u8::from(is_moving));
        let grid_share = use_moving_value(window, cx, grid_share, &GRID_FADE, 0.0);
        let is_grid_shown = grid_share > 0.0;
        let grid = is_grid_shown.then(|| grid_lines(shown_view, grid_of(orientation), grid_share));
        let plane_place = Look::new()
            .translate(px(shown_view.x as f32), px(shown_view.y as f32))
            .scale(shown_view.zoom as f32);
        let hidden = hidden_of(is_ready);
        let own_plane_look = cn([plane_look(), plane_place, hidden]);
        let cards = graph.steps.iter().filter_map(|step| {
            let id = step.id;
            let place = layout.place_of(id)?;
            let rect = place.rect;
            let is_selected = selected_id == Some(id);
            let is_open = is_selected && is_inspector_open;
            let is_lifted = current_moving_id == Some(id);
            let card = StepCard::new(
                step.clone(),
                place.clone(),
                graph.clone(),
                problems_of_step(&problems, id),
                aim_of(held, &graph, id),
            )
            .key(id)
            .is_selected(is_selected)
            .is_open(is_open)
            .is_lifted(is_lifted)
            .when_some(held_output_of(id, held, pressed), |parent, held_output| {
                parent.held_output(held_output)
            })
            .on_open({
                let open_step = open_step.clone();
                move |is_from_keyboard| open_step(id, is_from_keyboard)
            })
            .on_reveal(move |()| {
                if gesture.peek().is_none() {
                    view.reveal(rect);
                }
            })
            .on_keys({
                let step_keys = step_keys.clone();
                move |event: KeyDownEvent| step_keys.call((event, id))
            })
            .on_action({
                let on_action = on_action.clone();
                move |event| on_action.call(event)
            })
            .on_remove({
                let on_remove = on_remove.clone();
                move |event| on_remove.call(event)
            })
            .into_any_element();
            Some(card)
        });

        let wires = wire_layer(&layout, orientation, selected_id);
        let plane = div()
            .look(own_plane_look)
            .children(wires)
            .children(cards)
            .children(demo_bend.map(demo_wire))
            .children(live().map(live_wire));
        let frame = html::tag()
            .id(frame_id)
            .look(frame_look())
            .role(Role::Group)
            .aria_label(label)
            .data("canvas-frame", true)
            .tabindex(-1)
            .captures_pointer(true)
            .on_pointer_down(start_gesture)
            .on_pointer_move(follow_gesture)
            .on_pointer_up(end_gesture)
            .on_key_down(cancel_on_escape)
            .on_wheel(take_wheel)
            .children(grid)
            .child(plane)
            .child(view.frame().probe());

        Roots::new()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .on_pinch(move |event, _, cx| {
                        cx.stop_propagation();
                        view.take_pinch(event);
                    })
                    .child(frame),
            )
            .child(ZoomControl::new(view).subject(subject))
    }
}

use gpui::{KeyDownEvent, Role, ScrollEvent as WheelEvent};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use super::data::{NODES, NodeId, node_of};
use super::layout::{GraphLayout, Orientation, Point, Rect, node_at, port_at, wire_bend_of};
use super::node_card::{Aim, NodeCard};
use super::pipeline::{refusal_of, signature_of, source_of};
use super::session::{GraphAction, GraphState, Refused, Wire, Wiring};
use super::use_pan_zoom::{is_zoom_wheel, use_pan_zoom, use_shown_view};
use super::wires::{HeldLayer, HeldWire, RefusedWire, wire_layer};
use super::zoom_control::ZoomControl;

/// What the pointer does since it was pressed on the canvas. Places are from the corner of the
/// frame.
#[derive(Clone, Copy)]
enum Gesture {
    Pan { last: Point },
    Wire { from: NodeId, aim: Option<NodeId> },
}

/// The widest a refusal is written.
const NOTE_WIDTH: f64 = 224.0;

const AIM_REACH: f64 = 12.0;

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

fn demo_wire_of(
    held: Option<Wiring>,
    layout: &GraphLayout,
    orientation: Orientation,
) -> Option<HeldWire> {
    let held = held?;
    let to = held.to?;
    let from = layout.place_of(held.from).output;
    let end = layout.place_of(to).input?;
    let bend = wire_bend_of(from, end, orientation);
    let port_type = node_of(held.from).output;
    Some(HeldWire { bend, port_type })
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
    let bend = wire_bend_of(from, end, orientation);
    Some(RefusedWire {
        id: refused.id,
        bend,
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

fn other_than(from: NodeId, found: Option<NodeId>) -> Option<NodeId> {
    if found == Some(from) {
        return None;
    }
    found
}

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
    let bend = wire_bend_of(start, end, orientation);
    let port_type = node_of(from).output;
    let held = HeldWire { bend, port_type };
    (held, aim)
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
    layout: GraphLayout,
    orientation: Orientation,
    state: GraphState,
    running_id: Option<NodeId>,
    is_demonstrating: bool,
    pressed: Option<&'static str>,
    on_action: EventHandler<GraphAction>,
    on_run: EventHandler<()>,
}

roots!(Canvas);

#[allow(dead_code)]
impl Canvas {
    #[track_caller]
    pub fn new(layout: GraphLayout, orientation: Orientation, state: GraphState) -> Self {
        Self {
            key: Key::here(),
            is_laid_out: false,
            label: String::new(),
            subject: "",
            hint_id: String::new(),
            layout,
            orientation,
            state,
            running_id: None,
            is_demonstrating: false,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_run: Callback::new(|_| {}),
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

    pub fn running_id(mut self, running_id: NodeId) -> Self {
        self.running_id = Some(running_id);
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

    pub fn on_action(mut self, on_action: impl Fn(GraphAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_run(mut self, on_run: impl Fn(()) + 'static) -> Self {
        self.on_run = Callback::new(on_run);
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
            layout,
            orientation,
            state,
            running_id,
            is_demonstrating,
            pressed,
            on_action,
            on_run,
            ..
        } = self;

        let view = use_pan_zoom(window, cx);
        let is_pointer_wiring = use_signal(window, cx, || false);
        let live = use_signal(window, cx, || None::<HeldWire>);
        let gesture = use_hook(window, cx, || CopyValue::new(None::<Gesture>));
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
        let frame_id = format!("{hint_id}-frame");

        let aim_wire = {
            let layout = layout.clone();
            let on_action = on_action.clone();
            move |from: NodeId, aim: Option<NodeId>, at: Point| {
                let pointer = view.to_plane(at);
                let (held_wire, next) = live_of(&layout, orientation, from, pointer);
                live.set(Some(held_wire));
                gesture.set(Some(Gesture::Wire { from, aim: next }));
                if next != aim {
                    on_action.call(GraphAction::WireAimed { to: next });
                }
            }
        };
        let start_gesture = {
            let layout = layout.clone();
            let on_action = on_action.clone();
            let aim_wire = aim_wire.clone();
            move |event: PointerEvent| {
                let at = point_of(&event);
                let port = port_at(&layout, view.to_plane(at)).filter(|_| !is_locked);
                let Some(from) = port else {
                    gesture.set(Some(Gesture::Pan { last: at }));
                    return;
                };
                is_pointer_wiring.set(true);
                on_action.call(GraphAction::WireStarted { from });
                aim_wire(from, None, at);
            }
        };
        let follow_gesture = move |event: PointerEvent| {
            let at = point_of(&event);
            match gesture.get() {
                None => {}
                Some(Gesture::Pan { last }) => {
                    view.pan_by(at.x - last.x, at.y - last.y);
                    gesture.set(Some(Gesture::Pan { last: at }));
                }
                Some(Gesture::Wire { from, aim }) => aim_wire(from, aim, at),
            }
        };
        let end_wire = {
            let on_action = on_action.clone();
            move |action: GraphAction| {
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
                if matches!(ended, Some(Gesture::Wire { .. })) {
                    end_wire(GraphAction::WireDropped);
                }
            }
        };
        let cancel_on_escape = move |event: KeyDownEvent| {
            let is_wiring = matches!(gesture.get(), Some(Gesture::Wire { .. }));
            let is_escape = html::key_of(&event) == WebKey::Escape;
            if is_wiring && is_escape {
                gesture.set(None);
                end_wire(GraphAction::WireCancelled);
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

        let place = (bounds, is_ready, orientation, view.frame_size());
        use_reactive_effect(window, cx, place, move |(bounds, is_ready, ..)| {
            view.set_scene(bounds);
            if is_ready {
                view.settle();
            }
        });
        use_reactive_effect(window, cx, pinned_rect, move |pinned_rect| {
            view.pin(pinned_rect);
        });

        let shown_view = use_shown_view(window, cx, view);
        let plane_place = Look::new()
            .translate(px(shown_view.x as f32), px(shown_view.y as f32))
            .scale(shown_view.zoom as f32);
        let hidden = hidden_of(is_ready);
        let own_plane_look = cn([plane_look(), plane_place, hidden]);
        let held_from = held.map(|held| held.from);
        let is_retry_pressed = pressed == Some("retry");
        let cards = NODES.iter().map(|node| {
            let id = node.id;
            let place = layout.place_of(id);
            let rect = place.rect;
            let is_from_here = held_from == Some(id);
            let is_pressed = pressed == Some(node.out_press);
            let is_output_held = is_from_here || is_pressed;
            NodeCard::new(
                id,
                place,
                state.run_of(id).clone(),
                state.params.clone(),
                state.wires.clone(),
                aim_of(held, &state.wires, id),
            )
            .key(node.key)
            .when_some(source_of(&state.wires, id), |parent, source_id| {
                parent.source_id(source_id)
            })
            .signature(signature_of(&state.wires, &state.params, id))
            .is_output_held(is_output_held)
            .is_locked(is_locked)
            .is_retry_pressed(is_retry_pressed)
            .on_action({
                let on_action = on_action.clone();
                move |event| on_action.call(event)
            })
            .on_run({
                let on_run = on_run.clone();
                move |event| on_run.call(event)
            })
            .on_reveal(move |_: NodeId| {
                if gesture.peek().is_none() {
                    view.reveal(rect);
                }
            })
            .into_any_element()
        });
        let refusal = state.refused.as_ref().zip(refused_wire.as_ref());

        let note = refusal.map(|(refused, wire)| {
            RefusalNote::new(wire.end)
                .key(refused.id.to_string())
                .reason(refused.reason.clone())
        });
        let plane = div()
            .look(own_plane_look)
            .children(wire_layer(&layout, orientation))
            .children(cards)
            .child(HeldLayer::new(demo_wire, refused_wire.clone(), live()))
            .children(note);
        let frame = html::tag()
            .id(frame_id)
            .look(frame_look())
            .role(Role::Group)
            .aria_label(label)
            .tabindex(-1)
            .captures_pointer(true)
            .on_pointer_down(start_gesture)
            .on_pointer_move(follow_gesture)
            .on_pointer_up(end_gesture)
            .on_key_down(cancel_on_escape)
            .on_wheel(take_wheel)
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

struct RefusalNote {
    key: Key,
    at: Point,
    reason: String,
}

component!(RefusalNote);

impl RefusalNote {
    #[track_caller]
    pub fn new(at: Point) -> Self {
        Self {
            key: Key::here(),
            at,
            reason: String::new(),
        }
    }

    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = reason.into();
        self
    }
}

impl RenderOnce for RefusalNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { at, reason, .. } = self;

        let raised = at.y - 14.0;
        let left = at.x - NOTE_WIDTH / 2.0;
        let note_style = Look::new().translate(px(left as f32), px(raised as f32));
        div()
            .look(cn([
                note_style,
                Look::new()
                    .absolute()
                    .top_0()
                    .left_0()
                    .z(10)
                    .flex()
                    .w(px(NOTE_WIDTH as f32))
                    .justify_center(),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .surface_raised()
                            .text_color(theme().destructive_ink)
                            .w_fit()
                            .max_w_56()
                            .translate_y(relative(-1.0))
                            .rounded(theme().radius_lg)
                            .px_2()
                            .py_1()
                            .text_xs()
                            .line_height(relative(1.375))
                            .font_weight(FontWeight::MEDIUM)
                            .balance()
                            .transition(Moves::OPACITY, 150, Curve::Default)
                            .starting(|look| look.opacity(0.0)),
                    )
                    .child(reason),
            )
    }
}

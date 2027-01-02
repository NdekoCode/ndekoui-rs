use gpui::KeyDownEvent;
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::prelude::*;

use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverTrigger};

use super::data::CALENDARS;
use super::dom::{focus_later, is_main_press, is_mouse, place_of};
use super::event_details::EventDetails;
use super::model::{Event, Grip, Placed, SNAP, time_span_of, y_of};
use super::store::{Store, act};

fn block_look() -> Look {
    Look::new()
        .group("event")
        .absolute()
        .p_px()
        .transition(Moves::OPACITY, 150, Curve::Default)
        .z(0)
        .when_data("held", |look| look.z(20).opacity(0.8))
        .starting(|look| look.opacity(0.0))
}

fn face_look() -> Look {
    Look::new()
        .absolute()
        .inset_px()
        .flex()
        .cursor_pointer()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_md)
        .using(|look, vars| look.bg(mix(vars.color("event"), theme().background, 0.18)))
        .px_1p5()
        .py_1()
        .text_left()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .select_none()
        .hover(|look| {
            look.using(|look, vars| look.bg(mix(vars.color("event"), theme().background, 0.26)))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("popup-open", |look| {
            look.using(|look, vars| look.bg(mix(vars.color("event"), theme().background, 0.3)))
        })
}

fn resize_look() -> Look {
    Look::new()
        .absolute()
        .left_2()
        .right_2()
        .bottom_0()
        .z(10)
        .h_2()
        .cursor_ns_resize()
}

const SHORT: u16 = 30;

pub fn place_style_of(placed: &Placed) -> Look {
    let event = &placed.event;
    let top = y_of(event.start);
    let height = y_of(event.end) - top;
    let width = 100.0 / placed.columns as f64;
    let left = width * placed.column as f64;
    let color = CALENDARS[event.calendar].color;
    Look::new()
        .var("event", css_color(color))
        .top(px(top as f32))
        .h(px(height as f32))
        .left(relative(left as f32 / 100.0))
        .w(relative(width as f32 / 100.0))
}

fn press_key(store: Store, id: u32, event: &KeyDownEvent) {
    if !event.keystroke.modifiers.alt {
        return;
    }
    let step = i32::from(SNAP);
    let (minutes, days) = match html::key_of(&event) {
        WebKey::ArrowUp => (-step, 0),
        WebKey::ArrowDown => (step, 0),
        WebKey::ArrowLeft => (0, -1),
        WebKey::ArrowRight => (0, 1),
        _ => return,
    };
    prevent_default();
    stop_propagation();
    act(store, |agenda| agenda.nudge(id, minutes, days));
    focus_later(format!("[data-event=\"{id}\"] button"));
}

pub struct EventFace {
    key: Key,
    event: Event,
}

roots!(EventFace);

#[allow(dead_code)]
impl EventFace {
    #[track_caller]
    pub fn new(event: Event) -> Self {
        Self {
            key: Key::here(),
            event,
        }
    }
}

impl RenderRoots for EventFace {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { event, .. } = self;

        let is_long = event.end - event.start > SHORT;
        Roots::new()
            .child(
                div()
                    .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                    .child(event.title.clone()),
            )
            .when(is_long, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .truncate()
                                .tabular(),
                        )
                        .child(time_span_of(&event)),
                )
            })
    }
}

pub struct EventBlock {
    key: Key,
    store: Store,
    placed: Placed,
}

component!(EventBlock);

#[allow(dead_code)]
impl EventBlock {
    #[track_caller]
    pub fn new(store: Store, placed: Placed) -> Self {
        Self {
            key: Key::here(),
            store,
            placed,
        }
    }
}

impl RenderOnce for EventBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, placed, .. } = self;

        let event = placed.event.clone();
        let id = event.id;
        let is_open = store.read().open == Some(id);
        let is_held = store.read().is_dragged(id);
        let label = format!("{}, {}", event.title, time_span_of(&event));
        let press = {
            let id = id.clone();
            let store = store.clone();
            move |event: PointerEvent, grip: Grip| {
                stop_propagation();
                let can_drag = is_main_press(&event) && is_mouse(&event);
                if can_drag {
                    let (x, y) = place_of(&event);
                    act(store, |agenda| agenda.press_event(id, grip, x, y));
                }
            }
        };
        let change = {
            let id = id.clone();
            let store = store.clone();
            move |(is_open, _): (bool, OpenChangeReason)| {
                act(store, |agenda| agenda.set_open(id, is_open));
            }
        };
        html::tag()
            .look(cn([block_look(), place_style_of(&placed)]))
            .data(format!("event={id}"), true)
            .data("held", is_held)
            .on_pointer_down({
                let press = press.clone();
                move |event| press(event, Grip::Move)
            })
            .on_key_down({
                let store = store.clone();
                move |event| press_key(store, id, &event)
            })
            .child(
                Popover::new()
                    .open(is_open)
                    .on_open_change(change)
                    .child(
                        PopoverTrigger::new()
                            .look(face_look())
                            .aria_label(label)
                            .children(EventFace::new(event.clone()).roots(window, cx)),
                    )
                    .child(EventDetails::new(store, event)),
            )
            .child(
                html::tag()
                    .look(resize_look())
                    .data("aria-hidden", true)
                    .on_pointer_down(move |event| press(event, Grip::Resize)),
            )
    }
}

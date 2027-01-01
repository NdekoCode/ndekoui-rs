use gpui::prelude::*;
use gpui::{
    App, Bounds, HitboxBehavior, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, TouchDragEvent, TouchPhase, Window, canvas, px,
};

use crate::callback::Callback;
use crate::look::env;
use crate::state::{CopyValue, Signal, use_hook, use_signal};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerStep {
    Press,
    /// The pointer moves while it is held, inside the box or out of it.
    Drag,
    /// The pointer moves over the box without being held.
    Hover,
    Release,
    Leave,
}

/// Where the pointer is, and the box it is measured from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerSpot {
    pub position: Point<Pixels>,
    pub bounds: Bounds<Pixels>,
    pub modifiers: Modifiers,
}

impl PointerSpot {
    /// From the left edge of the box, in pixels.
    pub fn x(self) -> f64 {
        let offset = self.position.x - self.bounds.origin.x;
        f64::from(offset)
    }

    /// From the top edge of the box, in pixels.
    pub fn y(self) -> f64 {
        let offset = self.position.y - self.bounds.origin.y;
        f64::from(offset)
    }

    pub fn width(self) -> f64 {
        f64::from(self.bounds.size.width)
    }

    pub fn height(self) -> f64 {
        f64::from(self.bounds.size.height)
    }

    /// From 0 at the left edge to 1 at the right one.
    pub fn share_x(self) -> f64 {
        share_of(self.x(), self.width())
    }

    /// From 0 at the top edge to 1 at the bottom one.
    pub fn share_y(self) -> f64 {
        share_of(self.y(), self.height())
    }
}

fn share_of(offset: f64, length: f64) -> f64 {
    if length <= 0.0 {
        return 0.0;
    }
    let share = offset / length;
    share.clamp(0.0, 1.0)
}

/// Follows the pointer over a box, and out of it once pressed.
#[derive(Clone, Copy)]
pub struct PointerArea {
    is_held: Signal<bool>,
    is_over: CopyValue<bool>,
}

#[track_caller]
pub fn use_pointer_area(window: &mut Window, cx: &mut App) -> PointerArea {
    let is_held = use_signal(window, cx, || false);
    let is_over = use_hook(window, cx, || CopyValue::new(false));
    PointerArea { is_held, is_over }
}

impl PointerArea {
    pub fn is_held(self) -> bool {
        self.is_held.get()
    }

    /// Goes in the box to follow, as one of its children. It draws nothing.
    pub fn layer(self, on_step: impl Fn(PointerStep, PointerSpot) + 'static) -> impl IntoElement {
        let on_step = Callback::new(move |(step, spot)| on_step(step, spot));
        canvas(
            |bounds, window, _| {
                let drawn = env::map().upright(bounds);
                let hitbox = window.insert_hitbox(drawn, HitboxBehavior::Normal);
                (drawn, hitbox)
            },
            move |_, (bounds, hitbox), window, _| {
                let press = on_step.clone();
                let pressed_box = hitbox.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
                    let is_left = event.button == MouseButton::Left;
                    let is_here = pressed_box.is_hovered(window);
                    let is_press = phase.bubble() && is_left && is_here;
                    if !is_press {
                        return;
                    }
                    self.is_held.set(true);
                    let spot = spot_of(event.position, bounds, event.modifiers);
                    press.call((PointerStep::Press, spot));
                });
                let follow = on_step.clone();
                let followed_box = hitbox.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
                    if !phase.bubble() {
                        return;
                    }
                    let is_over = followed_box.is_hovered(window);
                    let is_pressed = event.pressed_button == Some(MouseButton::Left);
                    let spot = spot_of(event.position, bounds, event.modifiers);
                    self.follow(spot, is_over, is_pressed, &follow);
                });
                let release = on_step.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, _| {
                    let is_left = event.button == MouseButton::Left;
                    let is_release = phase.bubble() && is_left;
                    if !is_release {
                        return;
                    }
                    let spot = spot_of(event.position, bounds, event.modifiers);
                    self.release(spot, &release);
                });
                window.on_mouse_event(move |event: &TouchDragEvent, phase, window, _| {
                    if !phase.bubble() {
                        return;
                    }
                    let spot = spot_of(event.position, bounds, Modifiers::default());
                    let is_start = event.phase == TouchPhase::Started;
                    if is_start {
                        let is_taken = window.default_prevented();
                        let is_ours = !is_taken && hitbox.is_hovered(window);
                        if is_ours {
                            window.prevent_default();
                            self.is_held.set(true);
                            on_step.call((PointerStep::Press, spot));
                        }
                        return;
                    }
                    let is_held = *self.is_held.peek();
                    if !is_held {
                        return;
                    }
                    let is_moving = event.phase == TouchPhase::Moved;
                    if is_moving {
                        window.prevent_default();
                        on_step.call((PointerStep::Drag, spot));
                        return;
                    }
                    self.release(spot, &on_step);
                });
            },
        )
        .absolute()
        .inset(px(0.0))
    }

    fn follow(
        self,
        spot: PointerSpot,
        is_over: bool,
        is_pressed: bool,
        on_step: &Callback<(PointerStep, PointerSpot)>,
    ) {
        let is_held = *self.is_held.peek();
        if is_held && !is_pressed {
            self.release(spot, on_step);
        }
        let was_over = self.is_over.get();
        self.is_over.set(is_over);
        if is_held && is_pressed {
            on_step.call((PointerStep::Drag, spot));
            return;
        }
        if is_over {
            on_step.call((PointerStep::Hover, spot));
            return;
        }
        if was_over {
            on_step.call((PointerStep::Leave, spot));
        }
    }

    fn release(self, spot: PointerSpot, on_step: &Callback<(PointerStep, PointerSpot)>) {
        let is_held = *self.is_held.peek();
        if !is_held {
            return;
        }
        self.is_held.set(false);
        on_step.call((PointerStep::Release, spot));
        let is_out = !self.is_over.get();
        if is_out {
            on_step.call((PointerStep::Leave, spot));
        }
    }
}

fn spot_of(position: Point<Pixels>, bounds: Bounds<Pixels>, modifiers: Modifiers) -> PointerSpot {
    PointerSpot {
        position,
        bounds,
        modifiers,
    }
}

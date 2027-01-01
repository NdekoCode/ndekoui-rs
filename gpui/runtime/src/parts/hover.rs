//! What the pieces that open under the pointer share: when they open and close, and how a trigger
//! tells that the pointer is on it.

use std::rc::Rc;

use gpui::{
    Bounds, HitboxBehavior, MouseDownEvent, MouseExitEvent, MouseMoveEvent, Pixels, Point, canvas,
    point,
};
use ndekoui_core::popup::OpenChangeReason;

use crate::layer::{Anchor, Layer};
use crate::prelude::*;
use crate::time::wait_ms;

/// What opens and closes a popup when the pointer comes and goes.
#[derive(Clone, Copy, PartialEq)]
pub struct HoverIntent {
    pub layer: Layer,
    timer: CopyValue<Option<Task>>,
    is_hovered: CopyValue<bool>,
    close_delay: CopyValue<u32>,
    /// Whether the popup stays while the pointer is on it.
    pub keeps_on_popup: CopyValue<bool>,
}

impl HoverIntent {
    pub fn new(default_open: bool) -> Self {
        Self {
            layer: Layer::new(default_open),
            timer: CopyValue::new(None),
            is_hovered: CopyValue::new(false),
            close_delay: CopyValue::new(0),
            keeps_on_popup: CopyValue::new(true),
        }
    }

    pub fn stop_timer(&self) {
        let Ok(mut held) = self.timer.try_write() else {
            return;
        };
        let timer = held.take();
        drop(held);
        if let Some(timer) = timer {
            timer.cancel();
        }
    }

    fn after(&self, delay_ms: u32, work: impl FnOnce() + 'static) {
        self.stop_timer();
        if delay_ms == 0 {
            work();
            return;
        }
        let waiting = self.timer;
        let timer = spawn(async move {
            wait_ms(delay_ms.into()).await;
            waiting.set(None);
            work();
        });
        self.timer.set(Some(timer));
    }

    pub fn open_after(&self, delay_ms: u32, close_delay_ms: u32, anchor: Anchor) {
        let intent = *self;
        self.after(delay_ms, move || {
            intent.is_hovered.set(true);
            intent.close_delay.set(close_delay_ms);
            intent.layer.hang_from(anchor);
            intent.layer.change(true, OpenChangeReason::TriggerHover);
        });
    }

    pub fn open_with_focus(&self, anchor: Anchor) {
        self.stop_timer();
        self.is_hovered.set(false);
        self.layer.hang_from(anchor);
        self.layer.change(true, OpenChangeReason::TriggerFocus);
    }

    pub fn close(&self, reason: OpenChangeReason) {
        self.stop_timer();
        self.layer.change(false, reason);
    }

    /// The pointer leaves the trigger: a popup that waits to open does not open.
    pub fn leave_trigger(&self) {
        if !self.layer.is_open() {
            self.stop_timer();
        }
    }

    fn holds(&self, position: Point<Pixels>) -> bool {
        let anchor = self.layer.anchor_bounds();
        let is_on_anchor = anchor.contains(&position);
        if is_on_anchor || !self.keeps_on_popup.get() {
            return is_on_anchor;
        }
        let popup = self.layer.popup_bounds();
        let is_on_popup = popup.contains(&position);
        is_on_popup || between(anchor, popup).contains(&position)
    }

    fn follow_pointer(&self, position: Point<Pixels>) {
        if self.holds(position) {
            self.stop_timer();
            return;
        }
        let is_waiting = self.timer.peek().is_some();
        if is_waiting {
            return;
        }
        let intent = *self;
        self.after(self.close_delay.get(), move || {
            intent.layer.change(false, OpenChangeReason::TriggerHover);
        });
    }
}

/// The gap that the pointer crosses on its way from the trigger to the popup.
fn between(anchor: Bounds<Pixels>, popup: Bounds<Pixels>) -> Bounds<Pixels> {
    let whole = anchor.union(&popup);
    let is_below = popup.top() >= anchor.bottom();
    let is_above = popup.bottom() <= anchor.top();
    if is_below {
        let start = point(whole.left(), anchor.bottom());
        let end = point(whole.right(), popup.top());
        return Bounds::from_corners(start, end);
    }
    if is_above {
        let start = point(whole.left(), popup.bottom());
        let end = point(whole.right(), anchor.top());
        return Bounds::from_corners(start, end);
    }
    whole
}

/// Goes in an open popup, as one of its children, and closes it when the pointer is neither on
/// the trigger, nor on the popup, nor on its way between them.
pub fn pointer_watch(intent: HoverIntent) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            let is_watching = intent.is_hovered.get() && intent.layer.is_open();
            if !is_watching {
                return;
            }
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
                if phase.capture() {
                    intent.follow_pointer(event.position);
                }
            });
            window.on_mouse_event(move |event: &MouseExitEvent, phase, _, _| {
                if phase.capture() {
                    intent.follow_pointer(event.position);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

pub struct TriggerProbe {
    pub anchor: Anchor,
    pub on_hover: Rc<dyn Fn(bool)>,
    pub on_press: Rc<dyn Fn()>,
}

/// Goes in a trigger, as one of its children: it follows the box of the trigger and tells when
/// the pointer comes, leaves and presses. The trigger can be any element.
#[track_caller]
pub fn use_trigger_probe(
    window: &mut Window,
    cx: &mut App,
    probe: TriggerProbe,
) -> impl IntoElement + use<> {
    let was_over = use_hook(window, cx, || CopyValue::new(false));
    let anchor = probe.anchor;
    let on_hover = probe.on_hover;
    let on_press = probe.on_press;
    canvas(
        move |bounds, window, _| {
            let is_same = *anchor.peek() == bounds;
            if !is_same {
                anchor.set(bounds);
            }
            window.insert_hitbox(bounds, HitboxBehavior::Normal)
        },
        move |_, hitbox, window, _| {
            let pressed = hitbox.clone();
            window.on_mouse_event(move |_: &MouseDownEvent, phase, window, _| {
                let is_here = phase.capture() && pressed.is_hovered(window);
                if is_here {
                    on_press();
                }
            });
            window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, _| {
                if !phase.capture() {
                    return;
                }
                let is_over = hitbox.is_hovered(window);
                let is_same = was_over.get() == is_over;
                if is_same {
                    return;
                }
                was_over.set(is_over);
                on_hover(is_over);
            });
        },
    )
    .absolute()
    .inset(px(0.0))
}

use gpui::{App, Window};
use ndekoui_core::motion::{SpringFollow, SpringOptions};

use crate::state::{CopyValue, Signal, use_hook};
use crate::time::now_ms;

/// A number that an event aims, and that a spring brings there.
#[derive(Clone, Copy, PartialEq)]
pub struct SpringValue {
    value: Signal<f64>,
    options: CopyValue<SpringOptions>,
    follow: CopyValue<SpringFollow>,
}

impl SpringValue {
    pub fn get(&self) -> f64 {
        self.value.get()
    }

    pub fn aim(&self, target: f64) {
        self.follow.with_mut(|follow| follow.aim(target, now_ms()));
        self.wake();
    }

    pub fn jump(&self, value: f64) {
        let options = *self.options.peek();
        self.follow.set(SpringFollow::new(value, options));
        self.value.set(value);
    }

    /// Asks for the draw that moves the spring.
    fn wake(self) {
        let shown = *self.value.peek();
        self.value.set(shown);
    }

    fn advance(self, window: &Window) {
        let is_moving = self.follow.peek().is_moving();
        if !is_moving {
            return;
        }
        window.request_animation_frame();
        let moved = self.follow.with_mut(|follow| follow.tick(now_ms()));
        self.value.set(moved);
    }
}

#[track_caller]
pub fn use_spring_value(
    window: &mut Window,
    cx: &mut App,
    value: f64,
    options: SpringOptions,
) -> SpringValue {
    let spring = use_hook(window, cx, || SpringValue {
        value: Signal::new(value),
        options: CopyValue::new(options),
        follow: CopyValue::new(SpringFollow::new(value, options)),
    });
    spring.advance(window);
    spring
}

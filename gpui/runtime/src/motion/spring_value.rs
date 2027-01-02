use gpui::{App, Window};
use ndekoui_core::motion::{SpringOptions, SpringValue};

use crate::state::{CopyValue, Signal, use_hook};
use crate::time::now_ms;

/// A number that follows its target as a spring does.
#[track_caller]
pub fn use_spring_value(
    window: &mut Window,
    cx: &mut App,
    target: f64,
    options: SpringOptions,
    should_reduce_motion: bool,
) -> Signal<f64> {
    let (value, spring) = use_hook(window, cx, || {
        let spring = CopyValue::new(SpringValue::new(target, options));
        (Signal::new(target), spring)
    });
    let now = now_ms();
    let mut spring = spring.write();
    if should_reduce_motion {
        spring.jump(target);
    } else {
        spring.aim(target, now);
        spring.tick(now);
    }
    if spring.is_moving() {
        window.request_animation_frame();
    }
    let current = spring.current();
    let is_same = *value.peek() == current;
    if !is_same {
        value.set(current);
    }
    value
}

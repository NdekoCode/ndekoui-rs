//! A number that follows a signal on a spring, frame by frame, as motion's
//! `useSpring`.

use leptos::prelude::*;
use ndekoui_core::motion::{SpringOptions, SpringValue};

use crate::time::now_ms;

/// The number, its spring, and whether it has asked for a frame.
#[derive(Clone, Copy)]
struct Follower {
    value: RwSignal<f64>,
    spring: StoredValue<SpringValue>,
    has_frame: StoredValue<bool>,
}

impl Follower {
    fn aim(self, target: f64) {
        let now = now_ms();
        self.spring.update_value(|spring| spring.aim(target, now));
        let is_moving = self.spring.with_value(SpringValue::is_moving);
        let has_frame = self.has_frame.get_value();
        let needs_frame = is_moving && !has_frame;
        if needs_frame {
            self.ask_frame();
        }
    }

    fn jump(self, target: f64) {
        self.spring.update_value(|spring| spring.jump(target));
        self.value.set(target);
    }

    fn ask_frame(self) {
        self.has_frame.set_value(true);
        request_animation_frame(move || self.draw());
    }

    /// Draws one frame, and asks for the next while the spring moves. It
    /// stops there once the component has gone.
    fn draw(self) {
        let ticked = self.spring.try_update_value(|spring| {
            spring.tick(now_ms());
            spring.clone()
        });
        let Some(spring) = ticked else {
            return;
        };
        self.value.set(spring.current());
        if spring.is_moving() {
            self.ask_frame();
            return;
        }
        self.has_frame.set_value(false);
    }
}

/// The number that follows `target` on the spring of `options`. It starts
/// at the first target, on the server too, and jumps to each new one under
/// reduced motion.
pub fn use_spring_value(
    target: Signal<f64>,
    options: SpringOptions,
    should_reduce_motion: Signal<bool>,
) -> Signal<f64> {
    let first = target.get_untracked();
    let follower = Follower {
        value: RwSignal::new(first),
        spring: StoredValue::new(SpringValue::new(first, options)),
        has_frame: StoredValue::new(false),
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let next = target.get();
        if should_reduce_motion.get() {
            follower.jump(next);
            return;
        }
        follower.aim(next);
    });
    follower.value.into()
}

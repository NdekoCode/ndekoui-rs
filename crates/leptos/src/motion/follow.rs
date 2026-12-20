//! The spring value for Leptos, as motion's `useSpring` gives one: a number
//! that follows its latest target on a spring, one step per frame.
//!
//! ```ignore
//! let x = use_spring_follow(0.0, SpringOptions::physical(320.0, 32.0, 0.6));
//! view! {
//!     <div
//!         on:pointermove=move |event| x.aim(f64::from(event.client_x()))
//!         style:translate=move || format!("{}px", x.get())
//!     ></div>
//! }
//! ```

use leptos::prelude::*;
use ndekoui_core::motion::{SpringFollow, SpringOptions};

use super::timeline::now;

/// A number that follows its target on a spring.
#[derive(Clone, Copy)]
pub struct SpringValue {
    value: RwSignal<f64>,
    options: StoredValue<SpringOptions>,
    follow: StoredValue<SpringFollow>,
    /// Whether the page's frames move the value.
    is_running: StoredValue<bool>,
}

impl SpringValue {
    /// Where the value is, followed each frame.
    pub fn get(&self) -> f64 {
        self.value.get()
    }

    /// Heads for `target` from where the value is, with the speed it has.
    pub fn aim(&self, target: f64) {
        let time = now().unwrap_or_default();
        let _ = self
            .follow
            .try_update_value(|follow| follow.aim(target, time));
        let was_running = self.is_running.try_get_value();
        if was_running != Some(false) {
            return;
        }
        self.is_running.set_value(true);
        let spring = *self;
        request_animation_frame(move || spring.frame());
    }

    /// Puts the value at `value` at once, as motion's `jump`.
    pub fn jump(&self, value: f64) {
        let Some(options) = self.options.try_get_value() else {
            return;
        };
        let rested = SpringFollow::new(value, options);
        let _ = self.follow.try_update_value(|follow| *follow = rested);
        let _ = self.value.try_set(value);
    }

    /// One frame of the move. The frames stop once the value rests, or once
    /// its component has gone.
    fn frame(self) {
        let time = now().unwrap_or_default();
        let ticked = self.follow.try_update_value(|follow| {
            let value = follow.tick(time);
            (follow.is_moving(), value)
        });
        let Some((is_moving, value)) = ticked else {
            return;
        };
        let _ = self.value.try_set(value);
        if !is_moving {
            let _ = self.is_running.try_update_value(|running| *running = false);
            return;
        }
        request_animation_frame(move || self.frame());
    }
}

/// Starts a number at `value` that follows the targets it is given on the
/// spring `options` describe.
pub fn use_spring_value(value: f64, options: SpringOptions) -> SpringValue {
    let follow = SpringFollow::new(value, options);
    SpringValue {
        value: RwSignal::new(value),
        options: StoredValue::new(options),
        follow: StoredValue::new(follow),
        is_running: StoredValue::new(false),
    }
}

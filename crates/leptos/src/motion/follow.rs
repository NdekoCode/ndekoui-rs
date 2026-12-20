use leptos::prelude::*;
use ndekoui_core::motion::{SpringFollow, SpringOptions};

use super::timeline::now;

#[derive(Clone, Copy)]
pub struct SpringValue {
    value: RwSignal<f64>,
    options: StoredValue<SpringOptions>,
    follow: StoredValue<SpringFollow>,
    is_running: StoredValue<bool>,
}

impl SpringValue {
    pub fn get(&self) -> f64 {
        self.value.get()
    }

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

    pub fn jump(&self, value: f64) {
        let Some(options) = self.options.try_get_value() else {
            return;
        };
        let rested = SpringFollow::new(value, options);
        let _ = self.follow.try_update_value(|follow| *follow = rested);
        let _ = self.value.try_set(value);
    }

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

pub fn use_spring_value(value: f64, options: SpringOptions) -> SpringValue {
    let follow = SpringFollow::new(value, options);
    SpringValue {
        value: RwSignal::new(value),
        options: StoredValue::new(options),
        follow: StoredValue::new(follow),
        is_running: StoredValue::new(false),
    }
}

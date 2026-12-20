use dioxus::prelude::*;
use ndekoui_core::motion::{SpringFollow, SpringOptions};

use crate::time::{Frames, now_ms};

#[derive(Clone, Copy, PartialEq)]
pub struct SpringValue {
    value: Signal<f64>,
    options: CopyValue<SpringOptions>,
    follow: CopyValue<SpringFollow>,
    is_running: CopyValue<bool>,
}

impl SpringValue {
    pub fn get(&self) -> f64 {
        let value = self.value;
        value()
    }

    pub fn aim(&self, target: f64) {
        let mut follow = self.follow;
        follow.write().aim(target, now_ms());
        let mut is_running = self.is_running;
        let was_running = *is_running.peek();
        if was_running {
            return;
        }
        is_running.set(true);
        spawn(run(*self));
    }

    pub fn jump(&self, value: f64) {
        let options = *self.options.peek();
        let rested = SpringFollow::new(value, options);
        let mut follow = self.follow;
        follow.set(rested);
        let mut shown = self.value;
        shown.set(value);
    }
}

async fn run(spring: SpringValue) {
    let mut follow = spring.follow;
    let mut value = spring.value;
    let mut is_running = spring.is_running;
    let mut frames = Frames::start();
    while frames.next().await.is_some() {
        let moved = follow.write().tick(now_ms());
        value.set(moved);
        let is_moving = follow.peek().is_moving();
        if !is_moving {
            break;
        }
    }
    is_running.set(false);
}

pub fn use_spring_value(value: f64, options: SpringOptions) -> SpringValue {
    let shown = use_signal(|| value);
    let kept_options = use_hook(|| CopyValue::new(options));
    let follow = use_hook(|| {
        let follow = SpringFollow::new(value, options);
        CopyValue::new(follow)
    });
    let is_running = use_hook(|| CopyValue::new(false));
    SpringValue {
        value: shown,
        options: kept_options,
        follow,
        is_running,
    }
}

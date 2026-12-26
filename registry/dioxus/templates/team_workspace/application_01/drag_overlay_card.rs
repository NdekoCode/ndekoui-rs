use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Spring, SpringOptions, ValueVelocity};
use ndekoui_dioxus::time::{Frames, now_ms};
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::board_model::BoardCard;
use super::card_parts::TaskCardBody;

const VELOCITY_LIMIT: f64 = 1400.0;

const TILT_LIMIT: f64 = 5.0;

const TILT_SPRING: SpringOptions = SpringOptions::physical(380.0, 26.0, 0.6);

const LIFT: SpringOptions = SpringOptions::timed(0.25, 0.0);

const LIFT_SCALE: f64 = 1.02;

const AT_REST: &str = "none";

fn tilt_target_of(velocity: f64) -> f64 {
    let share = velocity / VELOCITY_LIMIT;
    let tilt = share * TILT_LIMIT;
    tilt.clamp(-TILT_LIMIT, TILT_LIMIT)
}

fn transform_of(scale: f64, rotate: f64) -> String {
    let mut parts = Vec::new();
    if scale != 1.0 {
        parts.push(format!("scale({scale})"));
    }
    if rotate != 0.0 {
        parts.push(format!("rotate({rotate}deg)"));
    }
    if parts.is_empty() {
        return AT_REST.to_string();
    }
    parts.join(" ")
}

#[derive(Clone, Copy)]
struct Lean {
    target: f64,
    tilt: Spring,
    tilt_from: f64,
    lift: Spring,
    lift_from: f64,
}

impl Lean {
    fn new(now: f64) -> Self {
        Self {
            target: 0.0,
            tilt: Spring::new(&TILT_SPRING, 0.0, 0.0, 0.0),
            tilt_from: now,
            lift: Spring::new(&LIFT, 1.0, LIFT_SCALE, 0.0),
            lift_from: now,
        }
    }

    fn step(&mut self, velocity: f64, now: f64) -> String {
        let target = tilt_target_of(velocity);
        let has_new_target = target != self.target;
        if has_new_target {
            let elapsed = now - self.tilt_from;
            let from = self.tilt.sample(elapsed);
            let speed = self.tilt.velocity(elapsed);
            self.tilt = Spring::new(&TILT_SPRING, from.value, target, speed);
            self.tilt_from = now;
            self.target = target;
        }
        let tilt = self.tilt.sample(now - self.tilt_from);
        let lift = self.lift.sample(now - self.lift_from);
        transform_of(lift.value, tilt.value)
    }
}

async fn lean_loop(drag_x: CopyValue<ValueVelocity>, mut transform: Signal<String>) {
    let mut lean = Lean::new(now_ms());
    let mut frames = Frames::start();
    while frames.next().await.is_some() {
        let now = now_ms();
        let velocity = drag_x.peek().velocity(now);
        let look = lean.step(velocity, now);
        transform.set(look);
    }
}

#[component]
pub fn OverlayCard(task: BoardCard, drag_x: CopyValue<ValueVelocity>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transform = use_signal(|| AT_REST.to_string());
    use_effect(move || {
        let reduces_motion = *should_reduce_motion.peek();
        if reduces_motion {
            return;
        }
        spawn(lean_loop(drag_x, transform));
    });
    let style = format!("transform:{}", transform());
    rsx! {
        div { style, class: "surface-raised cursor-grabbing rounded-lg",
            TaskCardBody { task }
        }
    }
}

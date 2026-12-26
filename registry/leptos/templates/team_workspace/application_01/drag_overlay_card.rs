use leptos::prelude::*;
use ndekoui_leptos::motion::{Spring, SpringOptions, ValueVelocity};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn lean_frame(
    drag_x: StoredValue<ValueVelocity>,
    lean: StoredValue<Lean>,
    transform: RwSignal<String>,
) {
    request_animation_frame(move || {
        let now = now_ms();
        let velocity = drag_x.try_with_value(|drag_x| drag_x.velocity(now));
        let Some(velocity) = velocity else {
            return;
        };
        let look = lean.try_update_value(|lean| lean.step(velocity, now));
        let Some(look) = look else {
            return;
        };
        transform.set(look);
        lean_frame(drag_x, lean, transform);
    });
}

#[component]
pub fn OverlayCard(task: BoardCard, drag_x: StoredValue<ValueVelocity>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transform = RwSignal::new(AT_REST.to_string());
    let lean = StoredValue::new(Lean::new(now_ms()));
    Effect::new(move |_| {
        let reduces_motion = should_reduce_motion.get_untracked();
        if reduces_motion {
            return;
        }
        lean_frame(drag_x, lean, transform);
    });
    let style = move || format!("transform:{}", transform.get());
    view! {
        <div style=style class="surface-raised cursor-grabbing rounded-lg">
            <TaskCardBody task=task />
        </div>
    }
}

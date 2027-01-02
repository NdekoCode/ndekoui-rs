use ndekoui_gpui::motion::{Spring, SpringOptions, ValueVelocity};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{Frames, now_ms};

use super::board_model::BoardCard;
use super::card_parts::TaskCardBody;

const VELOCITY_LIMIT: f64 = 1400.0;

const TILT_LIMIT: f64 = 5.0;

const TILT_SPRING: SpringOptions = SpringOptions::physical(380.0, 26.0, 0.6);

const LIFT: SpringOptions = SpringOptions::timed(0.25, 0.0);

const LIFT_SCALE: f64 = 1.02;

fn tilt_target_of(velocity: f64) -> f64 {
    let share = velocity / VELOCITY_LIMIT;
    let tilt = share * TILT_LIMIT;
    tilt.clamp(-TILT_LIMIT, TILT_LIMIT)
}

/// How much the card in the air is grown and turned.
#[derive(Clone, Copy, PartialEq)]
struct Pose {
    scale: f64,
    degrees: f64,
}

const AT_REST: Pose = Pose {
    scale: 1.0,
    degrees: 0.0,
};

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

    fn step(&mut self, velocity: f64, now: f64) -> Pose {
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
        Pose {
            scale: lift.value,
            degrees: tilt.value,
        }
    }
}

async fn lean_loop(drag_x: CopyValue<ValueVelocity>, pose: Signal<Pose>) {
    let mut lean = Lean::new(now_ms());
    let mut frames = Frames::start();
    while frames.next().await.is_some() {
        let now = now_ms();
        let velocity = drag_x.peek().velocity(now);
        let next = lean.step(velocity, now);
        pose.set(next);
    }
}

pub struct OverlayCard {
    key: Key,
    task: BoardCard,
    drag_x: CopyValue<ValueVelocity>,
}

component!(OverlayCard);

#[allow(dead_code)]
impl OverlayCard {
    #[track_caller]
    pub fn new(task: BoardCard, drag_x: CopyValue<ValueVelocity>) -> Self {
        Self {
            key: Key::here(),
            task,
            drag_x,
        }
    }
}

impl RenderOnce for OverlayCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { task, drag_x, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let pose = use_signal(window, cx, || AT_REST);
        use_effect(window, cx, {
            let pose = pose.clone();
            move || {
                let reduces_motion = *should_reduce_motion.peek();
                if reduces_motion {
                    return;
                }
                spawn(lean_loop(drag_x, pose));
            }
        });
        let current = pose();
        let style = Look::new()
            .scale(current.scale as f32)
            .rotate(current.degrees as f32);
        div()
            .look(cn([
                style,
                Look::new()
                    .surface_raised()
                    .cursor_grabbing()
                    .rounded(theme().radius_lg),
            ]))
            .child(TaskCardBody::new(task))
    }
}

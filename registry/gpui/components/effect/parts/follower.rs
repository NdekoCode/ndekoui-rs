use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

const LONGEST_STEP_S: f64 = 0.05;

const STEP_S: f64 = 1.0 / 120.0;

/// Numbers that follow their goals as if springs pulled them, without passing them.
#[derive(Clone, Copy, Debug)]
struct Springs<const N: usize> {
    values: [f64; N],
    speeds: [f64; N],
    goals: [f64; N],
    stiffness: f64,
    /// Closer than this, a number has arrived.
    precision: f64,
    last_at: Option<f64>,
}

impl<const N: usize> Springs<N> {
    fn has_arrived(&self) -> bool {
        let settled_speed = self.precision * self.stiffness.sqrt() * 2.0;
        for index in 0..N {
            let gap = (self.goals[index] - self.values[index]).abs();
            let speed = self.speeds[index].abs();
            let is_moving = gap > self.precision || speed > settled_speed;
            if is_moving {
                return false;
            }
        }
        true
    }

    fn land(&mut self) {
        self.values = self.goals;
        self.speeds = [0.0; N];
        self.last_at = None;
    }

    fn advance(&mut self, seconds: f64) {
        let damping = 2.0 * self.stiffness.sqrt();
        for index in 0..N {
            let gap = self.goals[index] - self.values[index];
            let force = self.stiffness * gap - damping * self.speeds[index];
            self.speeds[index] += force * seconds;
            self.values[index] += self.speeds[index] * seconds;
        }
    }

    fn step(&mut self, now: f64) {
        let Some(last_at) = self.last_at else {
            return;
        };
        self.last_at = Some(now);
        let elapsed = (now - last_at) / 1000.0;
        let mut left = elapsed.clamp(0.0, LONGEST_STEP_S);
        while left > 0.0 {
            let step = left.min(STEP_S);
            self.advance(step);
            left -= step;
        }
        if self.has_arrived() {
            self.land();
        }
    }
}

#[derive(Clone, Copy)]
pub struct Follower<const N: usize> {
    springs: CopyValue<Springs<N>>,
    told: Signal<u32>,
}

impl<const N: usize> Follower<N> {
    pub fn follow(&self, goals: [f64; N], stiffness: f64) {
        self.springs.with_mut(|springs| {
            springs.goals = goals;
            springs.stiffness = stiffness;
            springs.last_at = springs.last_at.or(Some(now_ms()));
        });
        self.redraw();
    }

    /// Puts the numbers there at once.
    pub fn place(&self, goals: [f64; N]) {
        self.springs.with_mut(|springs| {
            springs.goals = goals;
            springs.land();
        });
        self.redraw();
    }

    fn redraw(&self) {
        self.told.with_mut(|told| *told = told.wrapping_add(1));
    }

    /// Where the numbers are in this draw. Another draw is asked for while they move.
    pub fn values(&self, window: &mut Window) -> [f64; N] {
        self.springs.with_mut(|springs| springs.step(now_ms()));
        let springs = self.springs.get();
        if springs.last_at.is_some() {
            window.request_animation_frame();
        }
        springs.values
    }
}

#[track_caller]
pub fn use_follower<const N: usize>(
    window: &mut Window,
    cx: &mut App,
    stiffness: f64,
    precision: f64,
) -> Follower<N> {
    let springs = use_hook(window, cx, || {
        CopyValue::new(Springs {
            values: [0.0; N],
            speeds: [0.0; N],
            goals: [0.0; N],
            stiffness,
            precision,
            last_at: None,
        })
    });
    let told = use_signal(window, cx, || 0);
    Follower { springs, told }
}

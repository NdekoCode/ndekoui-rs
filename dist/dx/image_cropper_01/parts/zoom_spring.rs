use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Spring, SpringOptions};
use ndekoui_dioxus::time::{Frames, now_ms};

/// The zoom's spring, over `useSpring`'s own rest thresholds.
const ZOOM_SPRING: SpringOptions = SpringOptions {
    rest_speed: Some(0.01),
    rest_delta: Some(0.001),
    ..SpringOptions::physical(400.0, 40.0, 1.0)
};

/// The zoom as motion's `useSpring` moves it, followed as
/// `useMotionValueEvent(spring, 'change', setZoom)` follows it: `set`
/// springs there from where it is, at its speed, and `jump` puts it there
/// at once.
#[derive(Clone, Copy)]
pub struct ZoomSpring {
    value: Signal<f64>,
    /// The spring under way, with the time it began.
    glide: CopyValue<Option<(Spring, f64)>>,
    settling: Signal<Option<Task>>,
}

impl ZoomSpring {
    /// The zoom, followed as it moves.
    pub fn value(&self) -> f64 {
        let value = self.value;
        value()
    }

    pub fn jump(&self, next: f64) {
        self.stop();
        let mut value = self.value;
        value.set(next);
    }

    pub fn set(&self, target: f64) {
        let velocity = self.velocity();
        self.stop();
        let from = *self.value.peek();
        let spring = Spring::new(&ZOOM_SPRING, from, target, velocity);
        let started_at = now_ms();
        let mut glide = self.glide;
        glide.set(Some((spring, started_at)));
        let task = spawn(settle(*self, spring));
        let mut settling = self.settling;
        settling.set(Some(task));
    }

    /// The speed of the spring under way, in zoom per second.
    fn velocity(&self) -> f64 {
        let glide = *self.glide.peek();
        let Some((spring, started_at)) = glide else {
            return 0.0;
        };
        let elapsed = now_ms() - started_at;
        spring.velocity(elapsed)
    }

    fn stop(&self) {
        let mut settling = self.settling;
        let running = settling.take();
        if let Some(running) = running {
            running.cancel();
        }
        let mut glide = self.glide;
        glide.set(None);
    }
}

/// Moves the zoom along the spring, a frame at a time, until it is done.
async fn settle(zoom: ZoomSpring, spring: Spring) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let time = elapsed.max(0.0);
        let sample = spring.sample(time);
        let mut value = zoom.value;
        value.set(sample.value);
        if sample.is_done {
            let mut glide = zoom.glide;
            glide.set(None);
            return;
        }
    }
}

/// `useSpring(initial)` with the zoom's spring.
pub fn use_zoom_spring(initial: f64) -> ZoomSpring {
    let value = use_signal(|| initial);
    let glide = use_hook(|| CopyValue::new(None));
    let settling = use_signal(|| None);
    ZoomSpring {
        value,
        glide,
        settling,
    }
}

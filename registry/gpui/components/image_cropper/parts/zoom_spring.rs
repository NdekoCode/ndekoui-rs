use ndekoui_gpui::motion::{Spring, SpringOptions};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{Frames, now_ms};

const ZOOM_SPRING: SpringOptions = SpringOptions {
    rest_speed: Some(0.01),
    rest_delta: Some(0.001),
    ..SpringOptions::physical(400.0, 40.0, 1.0)
};

#[derive(Clone, Copy)]
pub struct ZoomSpring {
    value: Signal<f64>,
    glide: CopyValue<Option<(Spring, f64)>>,
    settling: Signal<Option<Task>>,
}

impl ZoomSpring {
    pub fn value(&self) -> f64 {
        let value = self.value;
        value()
    }

    pub fn jump(&self, next: f64) {
        self.stop();
        let value = self.value;
        value.set(next);
    }

    pub fn set(&self, target: f64) {
        let velocity = self.velocity();
        self.stop();
        let from = *self.value.peek();
        let spring = Spring::new(&ZOOM_SPRING, from, target, velocity);
        let started_at = now_ms();
        let glide = self.glide;
        glide.set(Some((spring, started_at)));
        let task = spawn(settle(*self, spring));
        let settling = self.settling;
        settling.set(Some(task));
    }

    fn velocity(&self) -> f64 {
        let glide = *self.glide.peek();
        let Some((spring, started_at)) = glide else {
            return 0.0;
        };
        let elapsed = now_ms() - started_at;
        spring.velocity(elapsed)
    }

    fn stop(&self) {
        let settling = self.settling;
        let running = std::mem::take(&mut *settling.write());
        if let Some(running) = running {
            running.cancel();
        }
        let glide = self.glide;
        glide.set(None);
    }
}

async fn settle(zoom: ZoomSpring, spring: Spring) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let time = elapsed.max(0.0);
        let sample = spring.sample(time);
        let value = zoom.value;
        value.set(sample.value);
        if sample.is_done {
            let glide = zoom.glide;
            glide.set(None);
            return;
        }
    }
}

#[track_caller]
pub fn use_zoom_spring(window: &mut Window, cx: &mut App, initial: f64) -> ZoomSpring {
    let value = use_signal(window, cx, || initial);
    let glide = use_hook(window, cx, || CopyValue::new(None));
    let settling = use_signal(window, cx, || None);
    ZoomSpring {
        value,
        glide,
        settling,
    }
}

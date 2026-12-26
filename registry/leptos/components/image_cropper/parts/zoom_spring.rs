use leptos::prelude::*;
use ndekoui_leptos::motion::{Spring, SpringOptions};
use ndekoui_leptos::time::now_ms;

const ZOOM_SPRING: SpringOptions = SpringOptions {
    rest_speed: Some(0.01),
    rest_delta: Some(0.001),
    ..SpringOptions::physical(400.0, 40.0, 1.0)
};

#[derive(Clone, Copy)]
pub struct ZoomSpring {
    value: RwSignal<f64>,
    glide: StoredValue<Option<(Spring, f64)>>,
    run: StoredValue<u64>,
}

impl ZoomSpring {
    pub fn value(&self) -> Signal<f64> {
        self.value.into()
    }

    pub fn jump(&self, next: f64) {
        self.stop();
        self.value.set(next);
    }

    pub fn set(&self, target: f64) {
        let velocity = self.velocity();
        self.stop();
        let from = self.value.get_untracked();
        let spring = Spring::new(&ZOOM_SPRING, from, target, velocity);
        let started_at = now_ms();
        self.glide.set_value(Some((spring, started_at)));
        let run = self.run.get_value();
        play_frame(*self, spring, run, started_at);
    }

    fn velocity(&self) -> f64 {
        let glide = self.glide.get_value();
        let Some((spring, started_at)) = glide else {
            return 0.0;
        };
        let elapsed = now_ms() - started_at;
        spring.velocity(elapsed)
    }

    fn stop(&self) {
        self.run.update_value(|run| *run += 1);
        self.glide.set_value(None);
    }
}

fn play_frame(zoom: ZoomSpring, spring: Spring, run: u64, started_at: f64) {
    request_animation_frame(move || {
        let current_run = zoom.run.try_get_value();
        let is_current = current_run == Some(run);
        if !is_current {
            return;
        }
        let elapsed = now_ms() - started_at;
        let sample = spring.sample(elapsed);
        let _ = zoom.value.try_set(sample.value);
        if sample.is_done {
            let _ = zoom.glide.try_set_value(None);
            return;
        }
        play_frame(zoom, spring, run, started_at);
    });
}

pub fn use_zoom_spring(initial: f64) -> ZoomSpring {
    ZoomSpring {
        value: RwSignal::new(initial),
        glide: StoredValue::new(None),
        run: StoredValue::new(0),
    }
}

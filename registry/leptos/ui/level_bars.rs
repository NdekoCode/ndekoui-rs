use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::speech_envelope::speech_level_at;

const SAMPLE_EVERY_MS: f64 = 70.0;

const FLOOR: f64 = 0.16;

const INTENSITY_EASING: f64 = 0.12;

const LEVEL_BARS: &str = "flex h-5 items-center gap-[3px]";

const LEVEL_BAR: &str =
    "bg-primary h-full w-[3px] shrink-0 rounded-full transition-transform duration-75 ease-linear";

fn resting_scale_of(index: u32, seed: f64) -> f64 {
    let sample_time = f64::from(index) * 140.0;
    let level = speech_level_at(sample_time, seed + 1.3);
    level.max(FLOOR)
}

fn resting_scales_of(count: u32, seed: f64) -> VecDeque<f64> {
    (0..count)
        .map(|index| resting_scale_of(index, seed))
        .collect()
}

fn scale_of(painted: &[f64], index: u32, seed: f64) -> f64 {
    let position = index as usize;
    let sample = painted.get(position).copied();
    sample.unwrap_or_else(|| resting_scale_of(index, seed))
}

fn page_time_ms() -> f64 {
    let performance = window().performance();
    performance.map_or(0.0, |clock| clock.now())
}

fn transform_of(scale: f64) -> String {
    format!("scaleY({scale})")
}

struct Voice {
    samples: VecDeque<f64>,
    seed: f64,
    current_intensity: f64,
    last_sample_at: f64,
}

impl Voice {
    fn new(count: u32, seed: f64, intensity: f64) -> Self {
        Self {
            samples: resting_scales_of(count, seed),
            seed,
            current_intensity: intensity,
            last_sample_at: f64::NEG_INFINITY,
        }
    }

    fn play_frame(
        &mut self,
        elapsed: f64,
        intensity: f64,
        level: Option<Callback<(), f64>>,
    ) -> Option<Vec<f64>> {
        let gap = intensity - self.current_intensity;
        self.current_intensity += gap * INTENSITY_EASING;
        let since_sample = elapsed - self.last_sample_at;
        let is_due = since_sample >= SAMPLE_EVERY_MS;
        if !is_due {
            return None;
        }
        self.last_sample_at = elapsed;
        let sample = self.sample_at(elapsed, level);
        self.samples.pop_front();
        self.samples.push_back(sample.max(FLOOR));
        let painted = self.samples.iter().copied().collect();
        Some(painted)
    }

    fn sample_at(&self, elapsed: f64, level: Option<Callback<(), f64>>) -> f64 {
        if let Some(level) = level {
            return level.run(());
        }
        let simulated = speech_level_at(elapsed, self.seed);
        simulated * self.current_intensity
    }
}

#[derive(Clone)]
struct Playing {
    voice: Rc<RefCell<Voice>>,
    started_at: f64,
    painted: RwSignal<Vec<f64>>,
    intensity: Signal<f64>,
    level: Option<Callback<(), f64>>,
    frame: StoredValue<Option<AnimationFrameRequestHandle>>,
}

impl Playing {
    fn request_frame(self) {
        let frame = self.frame;
        let requested = request_animation_frame_with_handle(move || self.draw());
        frame.try_set_value(requested.ok());
    }

    fn draw(self) {
        let elapsed = page_time_ms() - self.started_at;
        let intensity = self.intensity.get_untracked();
        let mut voice = self.voice.borrow_mut();
        let moved = voice.play_frame(elapsed, intensity, self.level);
        drop(voice);
        if let Some(samples) = moved {
            self.painted.try_set(samples);
        }
        self.request_frame();
    }
}

fn cancel_frame(frame: StoredValue<Option<AnimationFrameRequestHandle>>) {
    let requested = frame.try_update_value(Option::take).flatten();
    let Some(handle) = requested else {
        return;
    };
    handle.cancel();
}

#[component]
pub fn LevelBars(
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into, default = Signal::stored(1.0))] intensity: Signal<f64>,
    #[prop(optional, into)] level: Option<Callback<(), f64>>,
    #[prop(default = 16)] count: u32,
    #[prop(default = 0.0)] seed: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] bar_class: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let resting = resting_scales_of(count, seed);
    let painted = RwSignal::new(Vec::from(resting));
    let frame = StoredValue::new(None::<AnimationFrameRequestHandle>);
    Effect::new(move |_| {
        let is_running = is_active.get();
        let should_reduce = should_reduce_motion.get();
        let should_animate = is_running && !should_reduce;
        if !should_animate {
            return;
        }
        let voice = Voice::new(count, seed, intensity.get_untracked());
        let playing = Playing {
            voice: Rc::new(RefCell::new(voice)),
            started_at: page_time_ms(),
            painted,
            intensity,
            level,
            frame,
        };
        playing.request_frame();
        on_cleanup(move || cancel_frame(frame));
    });
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[LEVEL_BARS, &caller_classes])
    };
    let bar_classes = Signal::derive(move || {
        let caller_class = bar_class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[LEVEL_BAR, &caller_classes])
    });
    let bars = (0..count)
        .map(|index| {
            let transform = move || {
                let scale = painted.with(|samples| scale_of(samples, index, seed));
                transform_of(scale)
            };
            view! { <span style:transform=transform class=bar_classes></span> }
        })
        .collect_view();

    view! {
        <span aria-hidden="true" class=classes>
            {bars}
        </span>
    }
}

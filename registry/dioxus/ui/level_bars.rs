use std::cell::Cell;
use std::collections::VecDeque;
use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::use_prefers_reduced_motion;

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
            return level.call(());
        }
        let simulated = speech_level_at(elapsed, self.seed);
        simulated * self.current_intensity
    }
}

struct Latest {
    intensity: Cell<f64>,
    level: Cell<Option<Callback<(), f64>>>,
}

async fn play(mut voice: Voice, mut painted: Signal<Vec<f64>>, latest: Rc<Latest>) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let intensity = latest.intensity.get();
        let level = latest.level.get();
        let moved = voice.play_frame(elapsed, intensity, level);
        let Some(samples) = moved else {
            continue;
        };
        painted.set(samples);
    }
}

#[component]
pub fn LevelBars(
    is_active: bool,
    #[props(default = 1.0)] intensity: f64,
    level: Option<Callback<(), f64>>,
    #[props(default = 16)] count: u32,
    #[props(default = 0.0)] seed: f64,
    #[props(into)] class: Option<String>,
    #[props(into)] bar_class: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut painted = use_signal(|| Vec::from(resting_scales_of(count, seed)));
    let latest = use_hook(|| {
        Rc::new(Latest {
            intensity: Cell::new(intensity),
            level: Cell::new(level),
        })
    });
    latest.intensity.set(intensity);
    latest.level.set(level);
    let playing = use_hook(|| Rc::new(Cell::new(None::<Task>)));
    let painted_seed = use_hook(|| Rc::new(Cell::new(seed)));
    let should_reduce = should_reduce_motion();
    use_effect(use_reactive!(|is_active, should_reduce, seed| {
        if let Some(task) = playing.take() {
            task.cancel();
        }
        let has_seed_changed = painted_seed.get() != seed;
        if has_seed_changed {
            painted_seed.set(seed);
            let resting = resting_scales_of(count, seed);
            painted.set(Vec::from(resting));
        }
        let should_animate = is_active && !should_reduce;
        if !should_animate {
            return;
        }
        let voice = Voice::new(count, seed, latest.intensity.get());
        let task = spawn(play(voice, painted, latest.clone()));
        playing.set(Some(task));
    }));
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[LEVEL_BARS, &caller_classes]);
    let caller_bar_classes = bar_class.unwrap_or_default();
    let bar_classes = cn(&[LEVEL_BAR, &caller_bar_classes]);
    let samples = painted.read();
    let styles = (0..count).map(|index| {
        let scale = scale_of(&samples, index, seed);
        let transform = transform_of(scale);
        format!("transform: {transform}")
    });

    rsx! {
        span { "aria-hidden": "true", class: classes,
            for (index, style) in styles.enumerate() {
                span { key: "{index}", style, class: bar_classes.clone() }
            }
        }
    }
}

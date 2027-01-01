use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use ndekoui_gpui::motion::use_prefers_reduced_motion;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;

use crate::components::lib::speech_envelope::speech_level_at;

const SAMPLE_EVERY_MS: f64 = 70.0;

const FLOOR: f64 = 0.16;

const INTENSITY_EASING: f64 = 0.12;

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
        level: Option<&Callback<(), f64>>,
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

    fn sample_at(&self, elapsed: f64, level: Option<&Callback<(), f64>>) -> f64 {
        if let Some(level) = level {
            return level.call(());
        }
        let simulated = speech_level_at(elapsed, self.seed);
        simulated * self.current_intensity
    }
}

struct Latest {
    intensity: Cell<f64>,
    level: RefCell<Option<Callback<(), f64>>>,
}

async fn play(mut voice: Voice, painted: Signal<Vec<f64>>, latest: Rc<Latest>) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let intensity = latest.intensity.get();
        let level = latest.level.borrow().clone();
        let moved = voice.play_frame(elapsed, intensity, level.as_ref());
        let Some(samples) = moved else {
            continue;
        };
        painted.set(samples);
    }
}

fn level_bars() -> Look {
    Look::new().flex().h_5().items_center().gap(px(3.0))
}

fn level_bar() -> Look {
    Look::new()
        .bg(theme().primary)
        .w(px(3.0))
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::SIZE, 75, Curve::Linear)
}

pub struct LevelBars {
    key: Key,
    is_active: bool,
    intensity: f64,
    level: Option<Callback<(), f64>>,
    count: u32,
    seed: f64,
    bar_look: Look,
    look: Look,
}

component!(LevelBars);
ndekoui_gpui::default_new!(LevelBars);

impl LevelBars {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_active: false,
            intensity: 1.0,
            level: None,
            count: 16,
            seed: 0.0,
            bar_look: Look::new(),
            look: Look::new(),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn intensity(mut self, intensity: f64) -> Self {
        self.intensity = intensity;
        self
    }

    pub fn level(mut self, level: impl Into<Callback<(), f64>>) -> Self {
        self.level = Some(level.into());
        self
    }

    pub fn count(mut self, count: u32) -> Self {
        self.count = count;
        self
    }

    pub fn seed(mut self, seed: f64) -> Self {
        self.seed = seed;
        self
    }

    pub fn bar_look(mut self, bar_look: Look) -> Self {
        self.bar_look = bar_look;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for LevelBars {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_active,
            intensity,
            count,
            seed,
            ..
        } = self;
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let painted = use_signal(window, cx, || Vec::from(resting_scales_of(count, seed)));
        let latest = use_hook(window, cx, || {
            Rc::new(Latest {
                intensity: Cell::new(intensity),
                level: RefCell::new(None),
            })
        });
        latest.intensity.set(intensity);
        latest.level.replace(self.level);
        let playing = use_hook(window, cx, || Rc::new(Cell::new(None::<Task>)));
        let painted_seed = use_hook(window, cx, || Rc::new(Cell::new(seed)));
        let deps = (is_active, should_reduce_motion, seed);
        use_reactive_effect(window, cx, deps, move |(is_active, should_reduce, seed)| {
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
        });
        let samples = painted.read();
        let bars = (0..count).map(|index| {
            let scale = scale_of(&samples, index, seed);
            let height = Look::new().h(relative(scale as f32));
            let look = cn([level_bar(), self.bar_look.clone(), height]);
            div().id(("bar", index)).look(look)
        });
        let bars: Vec<_> = bars.collect();
        div().look(cn([level_bars(), self.look])).children(bars)
    }
}

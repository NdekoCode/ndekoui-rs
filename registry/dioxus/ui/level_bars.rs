//! Bars that rise and fall with a voice: a live level, such as a
//! microphone's, or a simulated voice when none is given. Every few frames
//! they take a new sample and slide the older ones along.

use std::cell::Cell;
use std::collections::VecDeque;
use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::speech_envelope::speech_level_at;

/// How long the bars wait between two samples, in milliseconds.
const SAMPLE_EVERY_MS: f64 = 70.0;

/// The lowest a bar sinks, as a share of its height.
const FLOOR: f64 = 0.16;

/// How much of the gap to the target intensity is closed on each frame, so
/// silence settles instead of snapping.
const INTENSITY_EASING: f64 = 0.12;

const LEVEL_BARS: &str = "flex h-5 items-center gap-[3px]";

const LEVEL_BAR: &str =
    "bg-primary h-full w-[3px] shrink-0 rounded-full transition-transform duration-75 ease-linear";

/// The height bar `index` rests at before it plays, as a share of its own.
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

/// The height bar `index` shows: what was last painted on it, or where it
/// rests when nothing was.
fn scale_of(painted: &[f64], index: u32, seed: f64) -> f64 {
    let position = index as usize;
    let sample = painted.get(position).copied();
    sample.unwrap_or_else(|| resting_scale_of(index, seed))
}

fn transform_of(scale: f64) -> String {
    format!("scaleY({scale})")
}

/// The voice the bars follow while they play: the samples they show, how
/// loud the simulated voice is as it eases toward its target, and when they
/// last took a sample.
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

    /// The frame `elapsed` milliseconds after the bars started playing: the
    /// simulated voice eases toward `intensity`, and once a sample is due
    /// the bars move along by one, which `level` gives when there is one.
    /// It returns the samples to paint when they moved.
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

/// What the bars read as they play, as their latest props give it.
struct Latest {
    intensity: Cell<f64>,
    level: Cell<Option<Callback<(), f64>>>,
}

/// Plays `voice` on the page's frames, painting each new sample.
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

/// Bars that follow a voice while `is_active`: a live `level` drives them,
/// such as a microphone's, or a simulated voice `intensity` loud when there
/// is none. With reduced motion they hold still. They draw again only when
/// a new sample comes, a few times a second.
#[component]
pub fn LevelBars(
    is_active: bool,
    /// Scales the simulated voice: 1 while someone speaks, near 0 in silence.
    #[props(default = 1.0)]
    intensity: f64,
    /// A live level between 0 and 1, such as a microphone analyser. Left
    /// out, a simulated voice drives the bars.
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
    // Effects run after mount, and never on the server.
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

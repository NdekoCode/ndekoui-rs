//! Bars that rise and fall with a voice: a live level, such as a
//! microphone's, or a simulated voice when none is given. Every few frames
//! they take a new sample and slide the older ones along.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::use_prefers_reduced_motion;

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

/// The page's steady clock, `performance.now()`, in milliseconds: unlike
/// the date, it never jumps when the system's clock is set.
fn page_time_ms() -> f64 {
    let performance = window().performance();
    performance.map_or(0.0, |clock| clock.now())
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
            return level.run(());
        }
        let simulated = speech_level_at(elapsed, self.seed);
        simulated * self.current_intensity
    }
}

/// The bars while they play: the voice they follow, when it started, the
/// samples they show, and the frame they wait for.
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
    /// Draws on the page's next frame.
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

/// Stops waiting for the frame the bars asked for.
fn cancel_frame(frame: StoredValue<Option<AnimationFrameRequestHandle>>) {
    let requested = frame.try_update_value(Option::take).flatten();
    let Some(handle) = requested else {
        return;
    };
    handle.cancel();
}

/// Bars that follow a voice while `is_active`: a live `level` drives them,
/// such as a microphone's, or a simulated voice `intensity` loud when there
/// is none. With reduced motion they hold still. Only each bar's transform
/// changes as they play; nothing else draws again.
#[component]
pub fn LevelBars(
    #[prop(into)] is_active: Signal<bool>,
    /// Scales the simulated voice: 1 while someone speaks, near 0 in silence.
    #[prop(into, default = Signal::stored(1.0))]
    intensity: Signal<f64>,
    /// A live level between 0 and 1, such as a microphone analyser. Left
    /// out, a simulated voice drives the bars.
    #[prop(optional, into)]
    level: Option<Callback<(), f64>>,
    #[prop(default = 16)] count: u32,
    #[prop(default = 0.0)] seed: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] bar_class: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let resting = resting_scales_of(count, seed);
    let painted = RwSignal::new(Vec::from(resting));
    let frame = StoredValue::new(None::<AnimationFrameRequestHandle>);
    // Effects run after mount, and never on the server.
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

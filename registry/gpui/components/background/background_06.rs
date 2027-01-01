use gpui::{Size, point, size};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};
use ndekoui_gpui::time::now_ms;

use super::parts::demo_band::DemoBand;
use super::parts::hue::{default_hue, hue_look};
use super::parts::math::{clamp, towards};
use super::parts::soft_field::soft_field_of;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, pressed_quiet_of, use_press};
use crate::components::ui::button::{Button, ButtonVariant};

const EASE_IN_OUT: Curve = Curve::Bezier(0.42, 0.0, 0.58, 1.0);

const MS_PER_SECOND: f64 = 1000.0;

/// There and back, again and again.
struct Swing {
    from: f64,
    to: f64,
    period_ms: f64,
}

impl Swing {
    fn at(&self, elapsed_ms: f64) -> f64 {
        let turns = elapsed_ms / self.period_ms;
        let is_coming_back = turns.floor() % 2.0 == 1.0;
        let mut along = turns.fract();
        if is_coming_back {
            along = 1.0 - along;
        }
        let share = EASE_IN_OUT.ease(along as f32);
        towards(self.from, self.to, f64::from(share))
    }
}

/// A dome of light on the floor, in shares of the room. It drifts by shares of its own width.
struct Layer {
    left: f64,
    width: f64,
    height: f64,
    strength: f32,
    drift: Swing,
    breath: Swing,
}

const LAYERS: [Layer; 2] = [
    Layer {
        left: -0.1,
        width: 1.2,
        height: 0.72,
        strength: 0.26,
        drift: Swing {
            from: -0.03,
            to: 0.03,
            period_ms: 23000.0,
        },
        breath: Swing {
            from: 1.0,
            to: 1.14,
            period_ms: 9000.0,
        },
    },
    Layer {
        left: 0.22,
        width: 0.56,
        height: 0.92,
        strength: 0.18,
        drift: Swing {
            from: 0.08,
            to: -0.08,
            period_ms: 31000.0,
        },
        breath: Swing {
            from: 0.94,
            to: 1.08,
            period_ms: 13000.0,
        },
    },
];

const WAVE_WIDTH: f64 = 1.4;

const WAVE_ALPHA: f32 = 0.3;

const WAVE_MS: f64 = 1600.0;

const WAVE_START: f64 = 0.06;

const WAVE_PEAK: f64 = 0.18;

const STILL_WAVE_MS: f64 = 900.0;

const STILL_WAVE_SCALE: f64 = 0.7;

const STILL_WAVE_PEAK: f64 = 0.3;

const MAX_WAVES: usize = 4;

/// A wave fades by steps, so that its light is drawn a few times only.
const FADE_STEPS: f64 = 24.0;

#[derive(Clone, Copy)]
struct Wave {
    across: f64,
    sent_at: f64,
}

struct LightFloor {
    room: Size<f64>,
    is_still: bool,
    elapsed_ms: f64,
    waves: Vec<Wave>,
    pulse_count: usize,
}

/// Up to the peak, then down.
fn fade_at(progress: f64, peak: f64) -> f64 {
    let is_rising = progress < peak;
    if is_rising {
        return progress / peak;
    }
    (1.0 - progress) / (1.0 - peak)
}

/// The light that starts from the middle of the floor and fills its box.
fn on_the_floor(light: RadialGradient) -> RadialGradient {
    light.at(0.5, 1.0).radius(0.5, 1.0)
}

impl LightFloor {
    fn new() -> Self {
        Self {
            room: Size::default(),
            is_still: false,
            elapsed_ms: 0.0,
            waves: Vec::new(),
            pulse_count: 0,
        }
    }

    /// Sends a wave when the pulse is a new one.
    fn hear(&mut self, pulse: Pulse) {
        let is_heard = self.pulse_count == pulse.count;
        if is_heard {
            return;
        }
        self.pulse_count = pulse.count;
        let is_full = self.waves.len() >= MAX_WAVES;
        if is_full {
            self.waves.remove(0);
        }
        self.waves.push(Wave {
            across: clamp(pulse.across, 0.0, 1.0),
            sent_at: now_ms(),
        });
    }

    fn wave_ms(&self) -> f64 {
        if self.is_still {
            return STILL_WAVE_MS;
        }
        WAVE_MS
    }

    /// The size and the strength of a wave.
    fn wave_at(&self, wave: Wave, now: f64) -> (f64, f64) {
        let along = clamp((now - wave.sent_at) / self.wave_ms(), 0.0, 1.0);
        let progress = Curve::OutStrong.ease(along as f32);
        let progress = f64::from(progress);
        if self.is_still {
            return (STILL_WAVE_SCALE, fade_at(progress, STILL_WAVE_PEAK));
        }
        let scale = towards(WAVE_START, 1.0, progress);
        (scale, fade_at(progress, WAVE_PEAK))
    }

    fn paint_layer(&self, pen: &mut Pen<'_>, layer: &Layer) {
        let light = on_the_floor(soft_field_of(pen.ink, layer.strength));
        let width = self.room.width * layer.width;
        let drift = layer.drift.at(self.elapsed_ms);
        let breath = layer.breath.at(self.elapsed_ms);
        let mut left = self.room.width * layer.left;
        let mut height = self.room.height * layer.height;
        if !self.is_still {
            left += width * drift;
            height *= breath;
        }
        let top = self.room.height - height;
        pen.light(&light, point(left, top), size(width, height), 0.0);
    }

    fn paint_wave(&self, pen: &mut Pen<'_>, wave: Wave) {
        let (scale, strength) = self.wave_at(wave, now_ms());
        let strength = (strength * FADE_STEPS).round() / FADE_STEPS;
        let crest = pen.ink.opacity(WAVE_ALPHA * strength as f32);
        let clear = pen.ink.opacity(0.0);
        let light = RadialGradient::new(vec![(clear, 0.58), (crest, 0.8), (clear, 1.0)]);
        let light = on_the_floor(light);
        let width = self.room.width * WAVE_WIDTH * scale;
        let height = self.room.height * scale;
        let left = self.room.width * wave.across - width / 2.0;
        let top = self.room.height - height;
        pen.light(&light, point(left, top), size(width, height), 0.0);
    }
}

impl Scene for LightFloor {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.room = room;
        self.is_still = is_still;
    }

    fn step(&mut self, seconds: f64, now: f64) -> Pace {
        self.elapsed_ms += seconds * MS_PER_SECOND;
        let lasts = self.wave_ms();
        self.waves.retain(|wave| now - wave.sent_at < lasts);
        let has_waves = !self.waves.is_empty();
        if has_waves {
            return Pace::Smooth;
        }
        if self.is_still {
            return Pace::Rest;
        }
        Pace::Frame
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        for layer in &LAYERS {
            self.paint_layer(pen, layer);
        }
        for wave in &self.waves {
            self.paint_wave(pen, *wave);
        }
    }
}

/// The last press: how many there were, and where on the floor.
#[derive(Clone, Copy, Default)]
struct Pulse {
    count: usize,
    across: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Left,
    Centre,
    Right,
}

struct Spot {
    side: Side,
    label: &'static str,
    across: f64,
}

const SPOTS: [Spot; 3] = [
    Spot {
        side: Side::Left,
        label: "Pulse left",
        across: 0.2,
    },
    Spot {
        side: Side::Centre,
        label: "Pulse centre",
        across: 0.5,
    },
    Spot {
        side: Side::Right,
        label: "Pulse right",
        across: 0.8,
    },
];

const BETWEEN_PULSES_MS: f64 = 1700.0;

pub struct Background06 {
    key: Key,
}

component!(Background06);
ndekoui_gpui::default_new!(Background06);

impl Background06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pulse = use_signal(window, cx, Pulse::default);
        let send_pulse = move |across: f64| {
            pulse.with_mut(|pulse| {
                pulse.count += 1;
                pulse.across = across;
            });
        };
        let (pressed, press) = use_press::<Side>(window, cx);
        let lead = PRESS_LEAD_MS as f64;
        let mut steps = Vec::new();
        for spot in &SPOTS {
            let press = press.clone();
            let hold = move || press.call(spot.side);
            steps.push(AutoplayStep::new(BETWEEN_PULSES_MS, hold));
            steps.push(AutoplayStep::new(lead, move || send_pulse(spot.across)));
        }
        let options = AutoplayOptions::new().loop_after(0.0);
        let autoplay = use_autoplay(window, cx, steps, options);
        let scene = use_hook(window, cx, || CopyValue::new(LightFloor::new()));
        let latest = pulse.get();
        scene.with_mut(|scene| scene.hear(latest));
        let held = pressed.get();
        DemoBand::new()
            .title("A floor of light that answers a press")
            .background(Stage::new(scene).look(hue_look(default_hue())))
            .probe(autoplay.probe())
            .children(SPOTS.iter().map(|spot| {
                let is_pressed = held == Some(spot.side);
                Button::new()
                    .key(spot.label)
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| send_pulse(spot.across))
                    .look(pressed_quiet_of(is_pressed))
                    .child(spot.label)
            }))
    }
}

#![allow(dead_code, reason = "a player uses only some of the parts")]

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::prelude::*;

use crate::components::lib::speech_envelope::noise_at;
use crate::components::ui::media_scrubber::{
    seek_target_of, share_of, spoken_position_of, use_scrub,
};

const FLOOR: f64 = 0.12;

const PHRASE_BARS: f64 = 7.0;

const PLAYED_BAR: f32 = 1.0;

const HOVERED_BAR: f32 = 0.5;

const WAITING_BAR: f32 = 0.25;

pub fn sketched_samples(count: usize, seed: f64) -> Vec<f64> {
    (0..count).map(|index| sample_at(index, seed)).collect()
}

fn sample_at(index: usize, seed: f64) -> f64 {
    let position = index as f64;
    let phrase_index = (position / PHRASE_BARS).floor();
    let phrase = noise_at(phrase_index, seed + 1.0);
    let grain = noise_at(position, seed);
    let shape = 0.35 + phrase * 0.65;
    let level = (0.3 + grain * 0.7) * shape;
    level.max(FLOOR)
}

fn bars_until(share: f64, count: usize) -> usize {
    let reached = share * count as f64;
    reached.round() as usize
}

fn bar_strength_of(index: usize, played: usize, hovered: usize) -> f32 {
    if index < played {
        return PLAYED_BAR;
    }
    if index < hovered {
        return HOVERED_BAR;
    }
    WAITING_BAR
}

fn wave() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .h_10()
        .w_full()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap(px(1.0))
        .rounded(theme.radius_md)
        .text_color(theme.primary)
        .select_none()
        .focus_visible(move |look| look.ring(px(3.0), theme.ring.opacity(0.25)))
        .sm(|look| look.gap_0p5())
}

fn bar(sample: f64, strength: f32) -> Look {
    let level = sample.clamp(FLOOR, 1.0);
    Look::new()
        .h(relative(level as f32))
        .max_w_1()
        .min_w(px(1.0))
        .flex_1()
        .rounded_full()
        .using(|look, vars| look.bg(vars.current()))
        .opacity(strength)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .motion_reduce(|look| look.no_transition())
}

pub struct Waveform {
    key: Key,
    samples: Vec<f64>,
    position: f64,
    duration: f64,
    on_seek: Option<EventHandler<f64>>,
    label: SharedString,
    look: Look,
}

component!(Waveform);
ndekoui_gpui::default_new!(Waveform);

impl Waveform {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            samples: Vec::new(),
            position: 0.0,
            duration: 0.0,
            on_seek: None,
            label: SharedString::new_static("Seek"),
            look: Look::new(),
        }
    }

    pub fn samples(mut self, samples: Vec<f64>) -> Self {
        self.samples = samples;
        self
    }

    pub fn position(mut self, position: f64) -> Self {
        self.position = position;
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn on_seek(mut self, on_seek: impl Fn(f64) + 'static) -> Self {
        self.on_seek = Some(EventHandler::new(on_seek));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Waveform {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let position = self.position;
        let duration = self.duration;
        let on_seek = self.on_seek;
        let seek = use_callback(window, cx, move |target: f64| {
            if let Some(handler) = &on_seek {
                handler.call(target);
            }
        });
        let share_seek = seek.clone();
        let seek_to_share = use_callback(window, cx, move |share: f64| {
            share_seek.call(share * duration);
        });
        let scrub = use_scrub(window, cx, seek_to_share);
        let press_key = move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
            let key = web_key(&event.keystroke);
            let Some(target) = seek_target_of(&key, position, duration) else {
                return;
            };
            cx.stop_propagation();
            seek.call(target);
        };
        let count = self.samples.len();
        let played = bars_until(share_of(position, duration), count);
        let hovered_share = scrub.hovered_share().unwrap_or_default();
        let hovered = bars_until(hovered_share, count);
        let bars = self.samples.into_iter().enumerate();
        let bars = bars.map(|(index, sample)| {
            let strength = bar_strength_of(index, played, hovered);
            div().id(("bar", index)).look(bar(sample, strength))
        });
        div()
            .id("waveform")
            .role(Role::Slider)
            .aria_label(self.label)
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(duration.round())
            .aria_numeric_value(position.round())
            .aria_value(spoken_position_of(position, duration))
            .focusable()
            .tab_index(0)
            .on_key_down(press_key)
            .look(cn([wave(), self.look]))
            .data("dragging", scrub.is_dragging())
            .children(bars)
            .child(scrub.layer())
    }
}

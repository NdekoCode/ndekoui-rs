#![allow(dead_code, reason = "a player uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::speech_envelope::noise_at;
use crate::components::ui::media_scrubber::{
    presence_mark_of, seek_target_of, share_of, spoken_position_of, use_scrub,
};

const FLOOR: f64 = 0.12;

const PHRASE_BARS: f64 = 7.0;

const WAVE: &str = "group/waveform text-primary focus-visible:ring-ring/25 flex h-10 w-full cursor-pointer touch-none items-center justify-between gap-px rounded-md outline-none select-none focus-visible:ring-[3px] sm:gap-0.5";

const BAR: &str = "max-w-1 min-w-px flex-1 rounded-full bg-current transition-opacity duration-150 motion-reduce:transition-none";

const PLAYED_BAR: &str = "opacity-100";

const HOVERED_BAR: &str = "opacity-50";

const WAITING_BAR: &str = "opacity-25";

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

fn bar_style_of(sample: f64) -> String {
    let level = sample.clamp(FLOOR, 1.0);
    let percent = level * 100.0;
    format!("height:{percent}%")
}

fn bars_until(share: f64, count: usize) -> usize {
    let reached = share * count as f64;
    reached.round() as usize
}

fn bar_tone_of(index: usize, played: usize, hovered: usize) -> &'static str {
    if index < played {
        return PLAYED_BAR;
    }
    if index < hovered {
        return HOVERED_BAR;
    }
    WAITING_BAR
}

#[component]
pub fn Waveform(
    samples: Vec<f64>,
    position: f64,
    duration: f64,
    on_seek: EventHandler<f64>,
    #[props(into, default = "Seek".to_string())] label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let seek_to_share = use_callback(move |share: f64| on_seek.call(share * duration));
    let scrub = use_scrub(seek_to_share);
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let Some(target) = seek_target_of(&key, position, duration) else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        on_seek.call(target);
    };
    let count = samples.len();
    let played = bars_until(share_of(position, duration), count);
    let hovered_share = scrub.hovered_share().unwrap_or_default();
    let hovered = bars_until(hovered_share, count);
    let extra = class.unwrap_or_default();
    let classes = cn(&[WAVE, &extra]);
    let is_dragging = scrub.is_dragging();
    rsx! {
        div {
            "data-slot": "waveform",
            "data-dragging": presence_mark_of(is_dragging),
            role: "slider",
            tabindex: "0",
            "aria-label": label,
            "aria-valuemin": "0",
            "aria-valuemax": "{duration.round()}",
            "aria-valuenow": "{position.round()}",
            "aria-valuetext": spoken_position_of(position, duration),
            class: classes,
            onmounted: move |event| scrub.mount(event),
            onpointerenter: move |event| scrub.enter(event),
            onpointerdown: move |event| scrub.press(event),
            onpointermove: move |event| scrub.follow(event),
            onpointerup: move |event| scrub.release(event),
            onpointercancel: move |event| scrub.release(event),
            onpointerleave: move |event| scrub.leave(event),
            onkeydown: press_key,
            for (index , sample) in samples.into_iter().enumerate() {
                span {
                    key: "{index}",
                    class: cn(&[BAR, bar_tone_of(index, played, hovered)]),
                    style: bar_style_of(sample),
                }
            }
        }
    }
}

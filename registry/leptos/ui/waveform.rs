#![allow(dead_code, reason = "a player uses only some of the parts")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    #[prop(into)] samples: Signal<Vec<f64>>,
    #[prop(into)] position: Signal<f64>,
    #[prop(into)] duration: Signal<f64>,
    #[prop(into)] on_seek: Callback<f64>,
    #[prop(into, default = "Seek".into())] label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let seek_to_share = Callback::new(move |share: f64| {
        let target = share * duration.get_untracked();
        on_seek.run(target);
    });
    let scrub = use_scrub(seek_to_share);
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let target = seek_target_of(&key, position.get_untracked(), duration.get_untracked());
        let Some(target) = target else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        on_seek.run(target);
    };
    let count = Memo::new(move |_| samples.with(Vec::len));
    let played = Memo::new(move |_| {
        let share = share_of(position.get(), duration.get());
        bars_until(share, count.get())
    });
    let hovered = Memo::new(move |_| {
        let share = scrub.hovered_share().unwrap_or_default();
        bars_until(share, count.get())
    });
    let classes = move || {
        let extra = class.get().unwrap_or_default();
        cn(&[WAVE, &extra])
    };
    let bar = move |(index, sample): (usize, f64)| {
        let bar_class = move || {
            let tone = bar_tone_of(index, played.get(), hovered.get());
            cn(&[BAR, tone])
        };
        view! { <span class=bar_class style=bar_style_of(sample)></span> }
    };
    let bars = move || {
        let samples = samples.get();
        samples.into_iter().enumerate().map(bar).collect_view()
    };
    view! {
        <div
            data-slot="waveform"
            data-dragging=move || presence_mark_of(scrub.is_dragging())
            role="slider"
            tabindex="0"
            aria-label=move || label.get()
            aria-valuemin="0"
            aria-valuemax=move || duration.get().round().to_string()
            aria-valuenow=move || position.get().round().to_string()
            aria-valuetext=move || spoken_position_of(position.get(), duration.get())
            class=classes
            on:pointerdown=move |event| scrub.press(&event)
            on:pointermove=move |event| scrub.follow(&event)
            on:pointerup=move |event| scrub.release(&event)
            on:pointercancel=move |event| scrub.release(&event)
            on:pointerleave=move |event| scrub.leave(&event)
            on:keydown=press_key
        >
            {bars}
        </div>
    }
}

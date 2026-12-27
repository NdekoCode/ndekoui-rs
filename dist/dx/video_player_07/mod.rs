use self::parts::control_row::CARD;
use self::parts::scene::{Scene, SceneKind};
use crate::components::media_clock::{format_clock, spoken_clock_of};
use crate::components::audio_player::{MediaOptions, PlayButton, use_media_player};
use crate::components::button::{Button, ButtonVariant};
use crate::components::media_scrubber::share_of;
use crate::components::slider::Slider;
use crate::components::video_player::{VideoPlayer, VideoStage};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleCheckIcon, RotateCcwIcon, ScissorsIcon};

const DURATION: f64 = 48_000.0;

const STEP: f64 = 500.0;

const LARGE_STEP: f64 = 5_000.0;

const SHORTEST: f64 = 4.0;

const FRAME_COUNT: usize = 8;

const WHOLE: (f64, f64) = (0.0, DURATION);

const FIRST_CUT: (f64, f64) = (8_000.0, 30_000.0);

const ROOT: &str = "w-full max-w-2xl p-3";

const STRIP: &str = "relative mx-2 mt-3 h-14";

const FRAMES: &str =
    "hairline-ring ring-foreground/10 absolute inset-0 flex overflow-hidden rounded-md";

const SHADE: &str = "bg-background/75 absolute inset-y-0";

const KEPT: &str = "ring-primary pointer-events-none absolute inset-y-0 rounded-md ring-2";

const PLAYHEAD: &str =
    "bg-foreground pointer-events-none absolute -inset-y-1 w-0.5 -translate-x-1/2 rounded-full";

const HANDLES: &str = "absolute inset-0 flex items-center";

const BARE_SLIDER: &str = "[&>div>div]:bg-transparent [&>div>div>div:first-child]:bg-transparent";

const HANDLE: &str = "h-14 w-2.5 cursor-ew-resize rounded-sm";

fn frame_time_of(index: usize) -> f64 {
    let share = index as f64 / FRAME_COUNT as f64;
    share * DURATION
}

fn percent_of(time: f64) -> f64 {
    share_of(time, DURATION) * 100.0
}

fn span_style_of(start: f64, end: f64) -> String {
    let left = percent_of(start);
    let right = 100.0 - percent_of(end);
    format!("left:{left}%;right:{right}%")
}

fn point_style_of(time: f64) -> String {
    let left = percent_of(time);
    format!("left:{left}%")
}

fn cut_of(values: &[f64]) -> Option<(f64, f64)> {
    let start = values.first().copied()?;
    let end = values.last().copied()?;
    Some((start, end))
}

fn cut_words_of(cut: (f64, f64)) -> String {
    let (start, end) = cut;
    let length = format_clock(end - start);
    let from = format_clock(start);
    let to = format_clock(end);
    format!("{length} kept, {from} to {to}")
}

fn changed_edge_of(before: (f64, f64), after: (f64, f64)) -> f64 {
    let has_moved_start = before.0 != after.0;
    if has_moved_start {
        return after.0;
    }
    after.1
}

#[component]
pub fn VideoPlayer07() -> Element {
    let options = MediaOptions::simulated(DURATION).starting_at(FIRST_CUT.0);
    let player = use_media_player(options);
    let mut cut = use_signal(|| FIRST_CUT);
    let mut is_saved = use_signal(|| false);
    let (start, end) = cut();
    use_effect(move || {
        let position = player.position();
        let is_playing = player.is_playing();
        let (start, end) = cut();
        let is_before = position < start;
        let is_past = position >= end;
        let is_outside = is_before || is_past;
        if is_playing && is_outside {
            player.seek(start);
        }
    });
    let change_cut = move |values: Vec<f64>| {
        let Some(next) = cut_of(&values) else {
            return;
        };
        let edge = changed_edge_of(cut(), next);
        cut.set(next);
        is_saved.set(false);
        player.pause();
        player.seek(edge);
    };
    let reset = move |_| {
        cut.set(WHOLE);
        is_saved.set(false);
        player.seek(0.0);
    };
    let save = move |_| {
        player.pause();
        is_saved.set(true);
    };
    let speak_edge =
        use_callback(move |(_, value, _): (String, f64, usize)| spoken_clock_of(value));
    rsx! {
        div { class: cn(&[CARD, ROOT]),
            VideoPlayer { player, label: "Clip to trim", class: "rounded-lg",
                VideoStage { player,
                    Scene { kind: SceneKind::City, time: player.position() }
                }
            }
            div { class: STRIP,
                div { class: FRAMES, "aria-hidden": "true",
                    for index in 0..FRAME_COUNT {
                        span { key: "{index}", class: "min-w-0 flex-1",
                            Scene { kind: SceneKind::City, time: frame_time_of(index) }
                        }
                    }
                    span { class: SHADE, style: span_style_of(0.0, start) }
                    span { class: SHADE, style: span_style_of(end, DURATION) }
                }
                span { class: KEPT, style: span_style_of(start, end) }
                span { class: PLAYHEAD, style: point_style_of(player.position()) }
                div { class: HANDLES,
                    Slider {
                        class: BARE_SLIDER,
                        max: DURATION,
                        step: STEP,
                        large_step: LARGE_STEP,
                        min_steps_between_values: SHORTEST,
                        value: vec![start, end],
                        on_value_change: change_cut,
                        thumb_labels: vec!["Start of the clip".to_string(), "End of the clip".to_string()],
                        thumb_class: HANDLE,
                        get_aria_value_text: speak_edge,
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2 pt-3",
                PlayButton { player, variant: ButtonVariant::Ghost }
                p { class: "min-w-40 flex-1 text-[13px] tabular-nums", {cut_words_of(cut())} }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    disabled: cut() == WHOLE,
                    onclick: reset,
                    RotateCcwIcon {}
                    "Keep everything"
                }
                Button {
                    r#type: "button",
                    disabled: is_saved(),
                    onclick: save,
                    ScissorsIcon {}
                    "Trim clip"
                }
            }
            div { role: "status",
                if is_saved() {
                    p { class: "text-success-foreground bg-success/10 mt-3 flex items-center gap-2 rounded-md px-3 py-2 text-[13px] transition-opacity duration-200 starting:opacity-0",
                        CircleCheckIcon { class: "size-4" }
                        "Clip trimmed. Move a handle to change it"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

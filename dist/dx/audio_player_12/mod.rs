use self::parts::cover_art::CoverArt;
use self::parts::equaliser::use_equaliser;
use self::parts::tracks::{CARD, TRACKS, Track, TrackLabel, options_of};
use crate::components::audio_player::{
    AudioPlayer, MediaControls, PlayButton, use_media_player,
};
use crate::components::level_bars::LevelBars;
use crate::components::segments::{Segment, Segments};
use crate::components::slider::Slider;
use crate::components::switch::Switch;
use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::use_id;

const TRACK: Track = TRACKS[5];

const ROOT: &str = "flex w-full max-w-md flex-col gap-4 p-4";

const RANGE: f64 = 12.0;

const BAND_COUNT: usize = 6;

type Gains = [f64; BAND_COUNT];

const BANDS: [(&str, &str); BAND_COUNT] = [
    ("60", "60 hertz"),
    ("250", "250 hertz"),
    ("1k", "1 kilohertz"),
    ("4k", "4 kilohertz"),
    ("8k", "8 kilohertz"),
    ("16k", "16 kilohertz"),
];

const FREQUENCIES: [f64; BAND_COUNT] = [60.0, 250.0, 1_000.0, 4_000.0, 8_000.0, 16_000.0];

const PRESETS: [(&str, Gains); 4] = [
    ("Flat", [0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("Warm", [5.0, 4.0, 1.0, -1.0, -2.0, -3.0]),
    ("Voice", [-5.0, -1.0, 4.0, 5.0, 1.0, -2.0]),
    ("Bright", [-1.0, -1.0, 0.0, 3.0, 5.0, 6.0]),
];

const BOARD: &str = "bg-foreground/[0.04] grid grid-cols-6 gap-1 rounded-lg px-2 py-3 transition-opacity duration-200";

fn segments() -> Vec<Segment> {
    PRESETS
        .into_iter()
        .map(|(name, _)| Segment::new(name, name))
        .collect()
}

fn preset_name_of(gains: Gains) -> &'static str {
    let preset = PRESETS.into_iter().find(|(_, preset)| *preset == gains);
    preset.map(|(name, _)| name).unwrap_or_default()
}

fn gains_of(name: &str) -> Gains {
    let preset = PRESETS.into_iter().find(|(preset, _)| *preset == name);
    preset.map(|(_, gains)| gains).unwrap_or_default()
}

fn gain_text_of(gain: f64) -> String {
    if gain > 0.0 {
        return format!("+{gain}");
    }
    format!("{gain}")
}

fn status_of(is_on: bool, gains: Gains) -> &'static str {
    if !is_on {
        return "Off, the track plays as it was mixed";
    }
    let name = preset_name_of(gains);
    if name.is_empty() {
        return "Your own setting";
    }
    "Preset"
}

fn heard_gains_of(is_on: bool, gains: Gains) -> Vec<f64> {
    if is_on {
        return gains.to_vec();
    }
    vec![0.0; BAND_COUNT]
}

fn board_tone_of(is_on: bool) -> &'static str {
    if is_on {
        return "opacity-100";
    }
    "opacity-60"
}

fn with_gain(mut gains: Gains, index: usize, values: &[f64]) -> Gains {
    let next = values.first().copied();
    let slot = gains.get_mut(index);
    if let (Some(slot), Some(next)) = (slot, next) {
        *slot = next;
    }
    gains
}

#[component]
pub fn AudioPlayer12() -> Element {
    let player = use_media_player(options_of(TRACK));
    let switch_id = use_id();
    let mut gains = use_signal(|| gains_of("Warm"));
    let mut is_on = use_signal(|| true);
    let heard_gains = use_memo(move || heard_gains_of(is_on(), gains()));
    let mark = use_equaliser(player, &FREQUENCIES, heard_gains);
    rsx! {
        div { class: cn(&[CARD, ROOT]), "data-equaliser": mark,
            AudioPlayer { player, label: "Orchard in March by Ines Okafor", class: "rounded-lg",
                MediaControls { class: "flex items-center gap-3",
                    CoverArt { cover: TRACK.cover, class: "size-12" }
                    TrackLabel { track: TRACK, class: "flex-1" }
                    LevelBars { is_active: player.is_playing(), count: 5 }
                    PlayButton { player }
                }
            }
            div { class: "flex items-center gap-3",
                label { r#for: switch_id.clone(), class: "min-w-0 flex-1",
                    span { class: "block text-[13px] font-medium", "Equaliser" }
                    span { class: "text-muted-foreground block text-xs",
                        {status_of(is_on(), gains())}
                    }
                }
                Switch {
                    id: switch_id.clone(),
                    checked: is_on(),
                    on_checked_change: move |next| is_on.set(next),
                }
            }
            Segments {
                value: preset_name_of(gains()),
                segments: segments(),
                on_value_change: move |name: String| {
                    gains.set(gains_of(&name));
                    is_on.set(true);
                },
                label: "Preset",
            }
            div { class: cn(&[BOARD, board_tone_of(is_on())]),
                for (index , (short , spoken)) in BANDS.into_iter().enumerate() {
                    div { key: "{short}", class: "flex flex-col items-center gap-1.5",
                        span { class: "text-xs font-medium tabular-nums",
                            {gain_text_of(gains()[index])}
                        }
                        div { class: "flex h-40 justify-center",
                            Slider {
                                orientation: Orientation::Vertical,
                                min: -RANGE,
                                max: RANGE,
                                large_step: 3.0,
                                value: vec![gains()[index]],
                                disabled: !is_on(),
                                thumb_labels: vec![format!("Gain at {spoken}")],
                                on_value_change: move |values: Vec<f64>| {
                                    gains.set(with_gain(gains(), index, &values));
                                },
                            }
                        }
                        span { class: "text-muted-foreground text-xs tabular-nums", "{short}" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

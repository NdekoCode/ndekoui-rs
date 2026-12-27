use self::parts::tracks::{CARD, TRACKS, Track, TrackLabel, options_of};
use crate::components::audio_player::{
    AudioPlayer, MediaClock, MediaControls, PlayButton, SpeedButton, VolumeControl,
    use_media_player,
};
use crate::components::toggle::{Toggle, ToggleSize};
use crate::components::waveform::{Waveform, sketched_samples};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::RepeatIcon;

const TRACK: Track = TRACKS[2];

const ROOT: &str = "@container w-full max-w-2xl p-4";

const BAR_COUNT: usize = 96;

const SEED: f64 = 4.0;

#[component]
pub fn AudioPlayer02() -> Element {
    let player = use_media_player(options_of(TRACK));
    let samples = use_hook(|| sketched_samples(BAR_COUNT, SEED));
    let is_looping = *player.is_looping.read();
    rsx! {
        AudioPlayer { player, label: "Salt road by The Quiet Sums", class: cn(&[CARD, ROOT]),
            MediaControls { class: "flex flex-col gap-3",
                div { class: "flex items-center gap-3",
                    PlayButton { player }
                    TrackLabel { track: TRACK, class: "flex-1" }
                    MediaClock { player }
                }
                Waveform {
                    samples,
                    position: player.position(),
                    duration: player.duration(),
                    on_seek: move |target| player.seek(target),
                    label: "Seek in Salt road",
                    class: "h-16",
                }
                div { class: "flex items-center gap-1",
                    Toggle {
                        size: ToggleSize::Sm,
                        pressed: is_looping,
                        on_pressed_change: move |next| player.set_looping(next),
                        "aria-label": "Repeat this track",
                        title: "Repeat this track",
                        RepeatIcon {}
                    }
                    SpeedButton { player }
                    VolumeControl { player, class: "ms-auto" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

use self::parts::control_row::ControlRow;
use self::parts::scene::{Scene, SceneKind};
use crate::components::audio_player::{
    MediaFailure, MediaOptions, MediaSeekBar, SkipButton, SpeedButton, use_media_player,
};
use crate::components::video_player::{
    CaptionCue, CaptionsButton, VideoCaptions, VideoControls, VideoPlayer, VideoStage,
};
use dioxus::prelude::*;

const DURATION: f64 = 96_000.0;

const BACK: f64 = -10_000.0;

const CUES: [(f64, f64, &str); 6] = [
    (0.0, 5_000.0, "The bay is quiet before the first ferry"),
    (6_000.0, 11_500.0, "Only one boat goes out at this hour"),
    (13_000.0, 19_000.0, "It follows the light, not the clock"),
    (24_000.0, 31_000.0, "By seven the wind has turned"),
    (40_000.0, 48_000.0, "And everyone on the pier knows it"),
    (62_000.0, 70_000.0, "The way back is always shorter"),
];

fn cues() -> Vec<CaptionCue> {
    CUES.into_iter()
        .map(|(start, end, text)| CaptionCue::new(start, end, text))
        .collect()
}

#[component]
pub fn VideoPlayer01() -> Element {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let mut has_captions = use_signal(|| true);
    rsx! {
        div { class: "flex w-full max-w-3xl flex-col gap-3",
            VideoPlayer { player, label: "Before the first ferry",
                VideoStage { player,
                    Scene { kind: SceneKind::Coast, time: player.position() }
                }
                VideoCaptions { player, cues: cues(), is_shown: has_captions() }
                VideoControls { player,
                    MediaSeekBar { player, label: "Seek in the video" }
                    ControlRow { player,
                        SkipButton { player, distance: BACK, class: "@max-md:hidden" }
                        SkipButton { player, class: "@max-md:hidden" }
                        SpeedButton { player }
                        CaptionsButton {
                            is_shown: has_captions(),
                            on_shown_change: move |next| has_captions.set(next),
                        }
                    }
                }
            }
            MediaFailure { player }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

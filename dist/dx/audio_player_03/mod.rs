use self::parts::cover_art::{Cover, CoverArt};
use self::parts::playlist::{Transport, use_playlist};
use self::parts::track_row::TrackRow;
use self::parts::tracks::{CARD, TRACKS, Track};
use crate::components::media_clock::format_clock;
use crate::components::audio_player::{
    AudioPlayer, ClockReading, MediaClock, MediaControls, MediaSeekBar, VolumeControl,
};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const ROOT: &str = "@container w-full max-w-2xl p-4";

const LAYOUT: &str = "grid gap-4 @lg:grid-cols-[14rem_minmax(0,1fr)]";

fn album_length_of(tracks: &[Track]) -> String {
    let durations = tracks.iter().map(|track| track.duration);
    let total: f64 = durations.sum();
    let count = tracks.len();
    let clock = format_clock(total);
    format!("{count} tracks, {clock}")
}

#[component]
pub fn AudioPlayer03() -> Element {
    let playlist = use_playlist(&TRACKS, TRACKS[0]);
    let player = playlist.player;
    let track = playlist.track();
    rsx! {
        AudioPlayer { player, label: "Rooms by the water", class: cn(&[CARD, ROOT]),
            MediaControls { class: LAYOUT,
                div { class: "flex flex-col gap-3",
                    CoverArt { cover: Cover::Harbour, class: "w-full max-w-56 rounded-lg" }
                    div {
                        h3 { class: "text-sm font-medium", "Rooms by the water" }
                        p { class: "text-muted-foreground text-xs", {album_length_of(&TRACKS)} }
                    }
                }
                div { class: "flex min-w-0 flex-col gap-3",
                    ol { class: "flex flex-col gap-0.5",
                        for (index , track) in TRACKS.into_iter().enumerate() {
                            li { key: "{track.id}",
                                TrackRow { playlist, track, number: index + 1 }
                            }
                        }
                    }
                    div { class: "flex flex-col gap-1 px-2",
                        MediaSeekBar { player, label: "Seek in {track.title}" }
                        div { class: "flex justify-between",
                            MediaClock { player, reading: ClockReading::Elapsed }
                            MediaClock { player, reading: ClockReading::Duration }
                        }
                        div { class: "flex flex-wrap items-center justify-between gap-2",
                            Transport { playlist }
                            VolumeControl { player }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

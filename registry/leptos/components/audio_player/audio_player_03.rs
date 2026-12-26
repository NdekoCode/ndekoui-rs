use super::parts::cover_art::{Cover, CoverArt};
use super::parts::playlist::{Transport, use_playlist};
use super::parts::track_row::TrackRow;
use super::parts::tracks::{CARD, TRACKS, Track};
use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    AudioPlayer, ClockReading, MediaClock, MediaControls, MediaSeekBar, VolumeControl,
};
use leptos::prelude::*;
use ndekoui_leptos::cn;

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
pub fn AudioPlayer03() -> impl IntoView {
    let playlist = use_playlist(&TRACKS, TRACKS[0]);
    let player = playlist.player;
    let seek_label = Signal::derive(move || {
        let track = playlist.track();
        format!("Seek in {}", track.title)
    });
    let row = move |(index, track): (usize, Track)| {
        view! {
            <li>
                <TrackRow playlist=playlist track=track number=index + 1 />
            </li>
        }
    };
    let rows = TRACKS.into_iter().enumerate().map(row).collect_view();
    view! {
        <AudioPlayer player=player label="Rooms by the water" class=cn(&[CARD, ROOT])>
            <MediaControls class=LAYOUT>
                <div class="flex flex-col gap-3">
                    <CoverArt cover=Cover::Harbour class="w-full max-w-56 rounded-lg" />
                    <div>
                        <h3 class="text-sm font-medium">"Rooms by the water"</h3>
                        <p class="text-muted-foreground text-xs">{album_length_of(&TRACKS)}</p>
                    </div>
                </div>
                <div class="flex min-w-0 flex-col gap-3">
                    <ol class="flex flex-col gap-0.5">{rows}</ol>
                    <div class="flex flex-col gap-1 px-2">
                        <MediaSeekBar player=player label=seek_label />
                        <div class="flex justify-between">
                            <MediaClock player=player reading=ClockReading::Elapsed />
                            <MediaClock player=player reading=ClockReading::Duration />
                        </div>
                        <div class="flex flex-wrap items-center justify-between gap-2">
                            <Transport playlist=playlist />
                            <VolumeControl player=player />
                        </div>
                    </div>
                </div>
            </MediaControls>
        </AudioPlayer>
    }
}

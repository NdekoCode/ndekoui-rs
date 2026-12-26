use super::parts::cover_art::CoverArt;
use super::parts::tracks::{CARD, TRACKS, Track, TrackLabel, options_of};
use crate::components::ui::audio_player::{
    AudioPlayer, ClockReading, MediaClock, MediaControls, MediaFailure, MediaSeekBar, MuteButton,
    PlayButton, SkipButton, use_media_player,
};
use leptos::prelude::*;
use ndekoui_leptos::cn;

const TRACK: Track = TRACKS[0];

const ROOT: &str = "flex w-full max-w-sm flex-col gap-2 p-3";

const BACK: f64 = -10_000.0;

#[component]
pub fn AudioPlayer01() -> impl IntoView {
    let player = use_media_player(options_of(TRACK));
    view! {
        <AudioPlayer player=player label="Low tide by Marlow Quay" class=cn(&[CARD, ROOT])>
            <MediaControls class="flex flex-col gap-2">
                <div class="flex items-center gap-3">
                    <CoverArt cover=TRACK.cover class="size-14" />
                    <TrackLabel track=TRACK class="flex-1" />
                    <PlayButton player=player />
                </div>
                <MediaSeekBar player=player label="Seek in Low tide" />
                <div class="flex items-center gap-1">
                    <MediaClock player=player reading=ClockReading::Elapsed class="w-10" />
                    <div class="mx-auto flex items-center gap-1">
                        <SkipButton player=player distance=BACK />
                        <MuteButton player=player />
                        <SkipButton player=player />
                    </div>
                    <MediaClock
                        player=player
                        reading=ClockReading::Remaining
                        class="w-10 text-end"
                    />
                </div>
            </MediaControls>
            <MediaFailure player=player />
        </AudioPlayer>
    }
}

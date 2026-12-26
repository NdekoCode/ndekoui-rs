use super::parts::tracks::{CARD, TRACKS, Track, TrackLabel, options_of};
use crate::components::ui::audio_player::{
    AudioPlayer, MediaClock, MediaControls, PlayButton, SpeedButton, VolumeControl,
    use_media_player,
};
use crate::components::ui::toggle::{Toggle, ToggleSize};
use crate::components::ui::waveform::{Waveform, sketched_samples};
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::RepeatIcon;

const TRACK: Track = TRACKS[2];

const ROOT: &str = "@container w-full max-w-2xl p-4";

const BAR_COUNT: usize = 96;

const SEED: f64 = 4.0;

#[component]
pub fn AudioPlayer02() -> impl IntoView {
    let player = use_media_player(options_of(TRACK));
    let samples = sketched_samples(BAR_COUNT, SEED);
    view! {
        <AudioPlayer player=player label="Salt road by The Quiet Sums" class=cn(&[CARD, ROOT])>
            <MediaControls class="flex flex-col gap-3">
                <div class="flex items-center gap-3">
                    <PlayButton player=player />
                    <TrackLabel track=TRACK class="flex-1" />
                    <MediaClock player=player />
                </div>
                <Waveform
                    samples=samples
                    position=player.position
                    duration=player.duration
                    on_seek=move |target: f64| player.seek(target)
                    label="Seek in Salt road"
                    class="h-16"
                />
                <div class="flex items-center gap-1">
                    <Toggle
                        size=ToggleSize::Sm
                        pressed=player.is_looping
                        on_pressed_change=move |next: bool| player.set_looping(next)
                        attr:aria-label="Repeat this track"
                        attr:title="Repeat this track"
                    >
                        <RepeatIcon />
                    </Toggle>
                    <SpeedButton player=player />
                    <VolumeControl player=player class="ms-auto" />
                </div>
            </MediaControls>
        </AudioPlayer>
    }
}

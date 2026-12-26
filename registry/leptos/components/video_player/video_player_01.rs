use super::parts::control_row::ControlRow;
use super::parts::scene::{Scene, SceneKind};
use crate::components::ui::audio_player::{
    MediaFailure, MediaOptions, MediaSeekBar, SkipButton, SpeedButton, use_media_player,
};
use crate::components::ui::video_player::{
    CaptionCue, CaptionsButton, VideoCaptions, VideoControls, VideoPlayer, VideoStage,
};
use leptos::prelude::*;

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
pub fn VideoPlayer01() -> impl IntoView {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let has_captions = RwSignal::new(true);
    view! {
        <div class="flex w-full max-w-3xl flex-col gap-3">
            <VideoPlayer player=player label="Before the first ferry">
                <VideoStage player=player>
                    <Scene kind=SceneKind::Coast time=player.position />
                </VideoStage>
                <VideoCaptions player=player cues=cues() is_shown=has_captions />
                <VideoControls player=player>
                    <MediaSeekBar player=player label="Seek in the video" />
                    <ControlRow player=player>
                        <SkipButton player=player distance=BACK class="@max-md:hidden" />
                        <SkipButton player=player class="@max-md:hidden" />
                        <SpeedButton player=player />
                        <CaptionsButton
                            is_shown=has_captions
                            on_shown_change=move |next: bool| has_captions.set(next)
                        />
                    </ControlRow>
                </VideoControls>
            </VideoPlayer>
            <MediaFailure player=player />
        </div>
    }
}

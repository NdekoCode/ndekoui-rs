use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{
    MediaFailure, MediaOptions, MediaSeekBar, SkipButton, SpeedButton, use_media_player,
};
use crate::components::ui::video_player::{
    CaptionCue, CaptionsButton, VideoCaptions, VideoControls, VideoPlayer, VideoStage,
};

use super::parts::control_row::ControlRow;
use super::parts::scene::{Scene, SceneKind};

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

pub struct VideoPlayer01 {
    key: Key,
}

component!(VideoPlayer01);
ndekoui_gpui::default_new!(VideoPlayer01);

#[allow(dead_code)]
impl VideoPlayer01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VideoPlayer01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, MediaOptions::simulated(DURATION));
        let has_captions = use_signal(window, cx, || true);
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(48.0))
                    .flex_col()
                    .gap_3(),
            )
            .child(
                VideoPlayer::new()
                    .player(player)
                    .label("Before the first ferry")
                    .child(
                        VideoStage::new()
                            .player(player)
                            .child(Scene::new(SceneKind::Coast).time(player.position())),
                    )
                    .child(
                        VideoCaptions::new()
                            .player(player)
                            .cues(cues())
                            .is_shown(has_captions()),
                    )
                    .child(
                        VideoControls::new()
                            .player(player)
                            .child(
                                MediaSeekBar::new()
                                    .player(player)
                                    .label("Seek in the video"),
                            )
                            .child(
                                ControlRow::new(player)
                                    .child(
                                        SkipButton::new()
                                            .look(
                                                Look::new().below_container(px(448.0), |look| {
                                                    look.hidden()
                                                }),
                                            )
                                            .player(player)
                                            .distance(BACK),
                                    )
                                    .child(
                                        SkipButton::new()
                                            .look(
                                                Look::new().below_container(px(448.0), |look| {
                                                    look.hidden()
                                                }),
                                            )
                                            .player(player),
                                    )
                                    .child(SpeedButton::new().player(player))
                                    .child(
                                        CaptionsButton::new()
                                            .is_shown(has_captions())
                                            .on_shown_change(move |next| has_captions.set(next)),
                                    ),
                            ),
                    ),
            )
            .child(MediaFailure::new().player(player))
    }
}
